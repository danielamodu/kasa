use crate::models::{
    AgentId, AssetSymbol, CorridorCode, GraphChannelDto, GraphNodeDto, GraphNodeRole,
    NetworkGraphSnapshot,
};
use crate::state_machine::{
    FiberGateway, FiberNodeRole, GatewayError, InvoiceGatewayStatus, InvoiceInfo, IssuedInvoice,
    LockResult, NewInvoiceParams, ParsedInvoice, PaymentGatewayStatus, PaymentInfo, SettleResult,
};
use async_trait::async_trait;
use fiber_client::rusd::{hex_to_u128, is_rusd_script, rusd_udt_type_script, u128_to_hex};
use fiber_client::{
    ChannelInfo, ChannelStateName, FiberClient, FiberError, GraphChannelsParams, GraphNodesParams,
    HoldInvoiceLockParams, InvoiceStatus, ListChannelsParams, NewInvoiceParams as RpcNewInvoiceParams,
    PaymentStatus, SendPaymentParams,
};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct NodePool {
    pub customer: FiberClient,
    pub agent_jakarta: FiberClient,
    pub agent_lagos: FiberClient,
}

impl NodePool {
    pub fn from_env() -> Self {
        let customer_url = std::env::var("FNN_CUSTOMER_RPC")
            .unwrap_or_else(|_| "http://127.0.0.1:8227/".to_string());
        let jakarta_url = std::env::var("FNN_JAKARTA_RPC")
            .unwrap_or_else(|_| "http://127.0.0.1:8237/".to_string());
        let lagos_url = std::env::var("FNN_LAGOS_RPC")
            .unwrap_or_else(|_| "http://127.0.0.1:8247/".to_string());

        Self {
            customer: FiberClient::new(customer_url).expect("valid customer fnn rpc url"),
            agent_jakarta: FiberClient::new(jakarta_url).expect("valid jakarta fnn rpc url"),
            agent_lagos: FiberClient::new(lagos_url).expect("valid lagos fnn rpc url"),
        }
    }

    pub fn client(&self, role: FiberNodeRole) -> &FiberClient {
        match role {
            FiberNodeRole::Customer => &self.customer,
            FiberNodeRole::Agent(AgentId::Jakarta) => &self.agent_jakarta,
            FiberNodeRole::Agent(AgentId::Lagos) => &self.agent_lagos,
        }
    }

    pub async fn agent_channel_summary(
        &self,
        agent: AgentId,
    ) -> Result<(String, u128, u128, Vec<String>), GatewayError> {
        let client = self.client(FiberNodeRole::Agent(agent));
        let info = client.node_info().await.map_err(map_fiber_err)?;
        let channels = client
            .list_channels(ListChannelsParams::default())
            .await
            .map_err(map_fiber_err)?;

        let mut inbound: u128 = 0;
        let mut outbound: u128 = 0;
        let mut outpoints = Vec::new();
        for ch in channels.channels {
            if ch.state.state_name == ChannelStateName::ChannelReady && ch.enabled {
                inbound = inbound.saturating_add(hex_to_u128(&ch.remote_balance).unwrap_or(0));
                outbound = outbound.saturating_add(hex_to_u128(&ch.local_balance).unwrap_or(0));
                if let Some(op) = ch.channel_outpoint {
                    outpoints.push(op);
                }
            }
        }
        Ok((info.pubkey, inbound, outbound, outpoints))
    }

    pub async fn circular_rebalance(
        &self,
        role: FiberNodeRole,
        amount_units: u128,
    ) -> Result<(String, String), GatewayError> {
        let client = self.client(role);
        let info = client.node_info().await.map_err(map_fiber_err)?;
        let resp = client
            .send_payment(SendPaymentParams {
                target_pubkey: Some(info.pubkey),
                amount: Some(u128_to_hex(amount_units)),
                keysend: Some(true),
                allow_self_payment: Some(true),
                ..Default::default()
            })
            .await
            .map_err(map_fiber_err)?;
        Ok((resp.payment_hash, resp.fee))
    }

    pub async fn network_graph(&self) -> Result<NetworkGraphSnapshot, GatewayError> {
        let cust_info = self.customer.node_info().await.map_err(map_fiber_err)?;
        let jkt_info = self.agent_jakarta.node_info().await.map_err(map_fiber_err)?;
        let lag_info = self.agent_lagos.node_info().await.map_err(map_fiber_err)?;

        let mut role_map = HashMap::new();
        role_map.insert(
            cust_info.pubkey.clone(),
            ("customer-fnn".to_string(), GraphNodeRole::Customer),
        );
        role_map.insert(
            jkt_info.pubkey.clone(),
            ("agent-jakarta".to_string(), GraphNodeRole::Agent),
        );
        role_map.insert(
            lag_info.pubkey.clone(),
            ("agent-lagos".to_string(), GraphNodeRole::Agent),
        );

        let mut nodes = vec![
            GraphNodeDto {
                pubkey: cust_info.pubkey.clone(),
                alias: "customer-fnn".to_string(),
                role: GraphNodeRole::Customer,
            },
            GraphNodeDto {
                pubkey: jkt_info.pubkey.clone(),
                alias: "agent-jakarta".to_string(),
                role: GraphNodeRole::Agent,
            },
            GraphNodeDto {
                pubkey: lag_info.pubkey.clone(),
                alias: "agent-lagos".to_string(),
                role: GraphNodeRole::Agent,
            },
        ];

        let graph_nodes = self
            .customer
            .graph_nodes(GraphNodesParams {
                limit: Some("0x32".to_string()),
                after: None,
            })
            .await
            .map(|r| r.nodes)
            .unwrap_or_default();

        for gn in graph_nodes {
            if !role_map.contains_key(&gn.pubkey) {
                let alias = gn
                    .node_name
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("relay-{}", &gn.pubkey[..8.min(gn.pubkey.len())]));
                role_map.insert(gn.pubkey.clone(), (alias.clone(), GraphNodeRole::Relay));
                nodes.push(GraphNodeDto {
                    pubkey: gn.pubkey,
                    alias,
                    role: GraphNodeRole::Relay,
                });
            }
        }

        let mut channels_by_outpoint: HashMap<String, GraphChannelDto> = HashMap::new();

        for (owner_pub, client) in [
            (&cust_info.pubkey, &self.customer),
            (&jkt_info.pubkey, &self.agent_jakarta),
            (&lag_info.pubkey, &self.agent_lagos),
        ] {
            if let Ok(list) = client.list_channels(ListChannelsParams::default()).await {
                for ch in list.channels {
                    let Some(outpoint) = ch.channel_outpoint else {
                        continue;
                    };
                    channels_by_outpoint
                        .entry(outpoint.clone())
                        .or_insert_with(|| GraphChannelDto {
                            channel_outpoint: outpoint,
                            node1: owner_pub.clone(),
                            node2: ch.pubkey,
                            capacity_units: sum_hex(&ch.local_balance, &ch.remote_balance),
                            local_balance: Some(hex_to_dec_string(&ch.local_balance)),
                            remote_balance: Some(hex_to_dec_string(&ch.remote_balance)),
                        });
                }
            }
        }

        let graph_chans = self
            .customer
            .graph_channels(GraphChannelsParams {
                limit: Some("0x32".to_string()),
                after: None,
            })
            .await
            .map(|r| r.channels)
            .unwrap_or_default();

        for gc in graph_chans {
            channels_by_outpoint
                .entry(gc.channel_outpoint.clone())
                .or_insert_with(|| GraphChannelDto {
                    channel_outpoint: gc.channel_outpoint,
                    node1: gc.node1,
                    node2: gc.node2,
                    capacity_units: hex_to_dec_string(&gc.capacity),
                    local_balance: None,
                    remote_balance: None,
                });
        }

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;

        Ok(NetworkGraphSnapshot {
            nodes,
            channels: channels_by_outpoint.into_values().collect(),
            updated_at: now,
        })
    }

    pub async fn probe_unauthorized_settle(
        &self,
        receiver: FiberNodeRole,
        payment_hash: &str,
        wrong_preimage: &str,
    ) -> Result<(), GatewayError> {
        self.client(receiver)
            .settle_invoice(payment_hash, wrong_preimage)
            .await
            .map_err(map_fiber_err)
    }

    pub fn supported_corridors(agent: AgentId) -> Vec<CorridorCode> {
        match agent {
            AgentId::Jakarta => vec![CorridorCode::IDR, CorridorCode::PHP, CorridorCode::NGN],
            AgentId::Lagos => vec![CorridorCode::NGN, CorridorCode::IDR, CorridorCode::PHP],
        }
    }
}

#[async_trait]
impl FiberGateway for NodePool {
    async fn node_pubkey(&self, role: FiberNodeRole) -> Result<String, GatewayError> {
        let info = self.client(role).node_info().await.map_err(map_fiber_err)?;
        Ok(info.pubkey)
    }

    async fn new_invoice(
        &self,
        receiver: FiberNodeRole,
        params: NewInvoiceParams,
    ) -> Result<IssuedInvoice, GatewayError> {
        let amount_u128 = params
            .amount_units
            .parse::<u128>()
            .map_err(|e| GatewayError::Rpc(format!("invalid amount_units: {e}")))?;

        let udt_type_script = match params.asset {
            AssetSymbol::RUSD => Some(rusd_udt_type_script()),
            AssetSymbol::CKB => None,
        };

        let mut req = RpcNewInvoiceParams::hold_invoice(
            u128_to_hex(amount_u128),
            "Fibt",
            params.payment_hash.clone(),
        );
        req.description = Some(params.description);
        req.expiry = Some(u128_to_hex(params.expiry_secs as u128));
        req.udt_type_script = udt_type_script;
        req.allow_mpp = Some(params.allow_mpp);
        req.allow_trampoline_routing = Some(params.allow_trampoline);

        let resp = self
            .client(receiver)
            .new_invoice(req)
            .await
            .map_err(map_fiber_err)?;

        Ok(IssuedInvoice {
            invoice_address: resp.invoice_address,
            payment_hash: resp.invoice.data.payment_hash,
        })
    }

    async fn parse_invoice(
        &self,
        payer: FiberNodeRole,
        invoice_address: &str,
    ) -> Result<ParsedInvoice, GatewayError> {
        let resp = self
            .client(payer)
            .parse_invoice(invoice_address)
            .await
            .map_err(map_fiber_err)?;

        let amount_hex = resp
            .invoice
            .amount
            .as_deref()
            .ok_or_else(|| GatewayError::InvoiceTampered("missing invoice amount".to_string()))?;
        let amount_units = hex_to_u128(amount_hex)
            .map_err(|e| GatewayError::InvoiceTampered(e.to_string()))?
            .to_string();

        let asset = match resp.invoice.data.udt_type_script.as_ref() {
            Some(script) if is_rusd_script(script) => AssetSymbol::RUSD,
            Some(_) => {
                return Err(GatewayError::InvoiceTampered(
                    "unexpected udt_type_script".to_string(),
                ))
            }
            None => AssetSymbol::CKB,
        };

        let payee_pubkey = resp
            .invoice
            .data
            .attrs
            .iter()
            .find_map(|attr| attr.get("payee_public_key").and_then(|v| v.as_str()))
            .unwrap_or_default()
            .to_string();

        Ok(ParsedInvoice {
            payment_hash: resp.invoice.data.payment_hash,
            amount_units,
            asset,
            payee_pubkey,
        })
    }

    async fn lock_hold_invoice(
        &self,
        payer: FiberNodeRole,
        receiver: FiberNodeRole,
        invoice_address: &str,
        payment_hash: &str,
    ) -> Result<LockResult, GatewayError> {
        let payer_client = self.client(payer);
        let receiver_client = self.client(receiver);

        let parsed = payer_client
            .parse_invoice(invoice_address)
            .await
            .map_err(map_fiber_err)?;
        let amount_hex = parsed
            .invoice
            .amount
            .as_deref()
            .ok_or_else(|| GatewayError::InvoiceTampered("missing invoice amount".to_string()))?;
        let amount_units = hex_to_u128(amount_hex)
            .map_err(|e| GatewayError::InvoiceTampered(e.to_string()))?;
        let receiver_info = receiver_client.node_info().await.map_err(map_fiber_err)?;

        let res = payer_client
            .lock_hold_invoice(
                receiver_client,
                HoldInvoiceLockParams {
                    invoice_address,
                    expected_payment_hash: payment_hash,
                    expected_amount_units: amount_units,
                    expected_udt_type_script: parsed.invoice.data.udt_type_script.as_ref(),
                    expected_payee_pubkey: &receiver_info.pubkey,
                    timeout: std::time::Duration::from_secs(15),
                },
            )
            .await
            .map_err(map_fiber_err)?;

        let channels: Vec<ChannelInfo> = payer_client
            .list_channels(ListChannelsParams {
                pubkey: Some(receiver_info.pubkey),
                include_closed: None,
            })
            .await
            .map(|r| r.channels)
            .unwrap_or_default();

        let (route_hops, channel_outpoint) = if let Some(direct) = channels.first() {
            (Some(1), direct.channel_outpoint.clone())
        } else {
            (Some(2), None)
        };

        Ok(LockResult {
            lock_latency_ms: res.lock_latency_ms as i64,
            route_hops,
            channel_outpoint,
        })
    }

    async fn settle_invoice(
        &self,
        receiver: FiberNodeRole,
        payment_hash: &str,
        preimage: &str,
    ) -> Result<SettleResult, GatewayError> {
        let start = std::time::Instant::now();
        self.client(receiver)
            .settle_invoice(payment_hash, preimage)
            .await
            .map_err(map_fiber_err)?;
        Ok(SettleResult {
            settle_latency_ms: start.elapsed().as_millis() as i64,
        })
    }

    async fn cancel_invoice(
        &self,
        receiver: FiberNodeRole,
        payment_hash: &str,
    ) -> Result<(), GatewayError> {
        self.client(receiver)
            .cancel_invoice(payment_hash)
            .await
            .map_err(map_fiber_err)?;
        Ok(())
    }

    async fn get_invoice(
        &self,
        receiver: FiberNodeRole,
        payment_hash: &str,
    ) -> Result<InvoiceInfo, GatewayError> {
        let resp = self
            .client(receiver)
            .get_invoice(payment_hash)
            .await
            .map_err(map_fiber_err)?;
        let status = match resp.status {
            InvoiceStatus::Open => InvoiceGatewayStatus::Open,
            InvoiceStatus::Received => InvoiceGatewayStatus::Received,
            InvoiceStatus::Paid => InvoiceGatewayStatus::Paid,
            InvoiceStatus::Cancelled => InvoiceGatewayStatus::Cancelled,
            InvoiceStatus::Expired | InvoiceStatus::Unknown => InvoiceGatewayStatus::Expired,
        };
        Ok(InvoiceInfo { status })
    }

    async fn get_payment(
        &self,
        payer: FiberNodeRole,
        payment_hash: &str,
    ) -> Result<Option<PaymentInfo>, GatewayError> {
        match self.client(payer).get_payment(payment_hash).await {
            Ok(resp) => {
                let status = match resp.status {
                    PaymentStatus::Created => PaymentGatewayStatus::Created,
                    PaymentStatus::Inflight => PaymentGatewayStatus::Inflight,
                    PaymentStatus::Success => PaymentGatewayStatus::Success,
                    PaymentStatus::Failed => PaymentGatewayStatus::Failed(
                        resp.failed_error
                            .unwrap_or_else(|| "payment failed".to_string()),
                    ),
                    PaymentStatus::Unknown => PaymentGatewayStatus::Inflight,
                };
                Ok(Some(PaymentInfo { status }))
            }
            Err(FiberError::RpcError { code: -32000, .. }) => Ok(None),
            Err(e) => Err(map_fiber_err(e)),
        }
    }
}

fn map_fiber_err(err: FiberError) -> GatewayError {
    match err {
        FiberError::InsufficientLiquidity(m) => GatewayError::InsufficientLiquidity(m),
        FiberError::InvoiceTampered(m) => GatewayError::InvoiceTampered(m),
        FiberError::InvoiceExpired(m) => GatewayError::InvoiceExpired(m),
        FiberError::PreimageMismatch(m) => GatewayError::PreimageMismatch(m),
        FiberError::ChannelUnavailable(m) => GatewayError::ChannelUnavailable(m),
        FiberError::NodeUnreachable(m) => GatewayError::NodeUnreachable(m),
        other => GatewayError::Rpc(other.to_string()),
    }
}

fn hex_to_dec_string(hex: &str) -> String {
    hex_to_u128(hex).unwrap_or(0).to_string()
}

fn sum_hex(a: &str, b: &str) -> String {
    let va = hex_to_u128(a).unwrap_or(0);
    let vb = hex_to_u128(b).unwrap_or(0);
    va.saturating_add(vb).to_string()
}
