use crate::errors::FiberError;
use crate::rusd::hex_to_u128;
use crate::types::{
    CancelInvoiceResponse, ConnectPeerParams, GetInvoiceResponse, GetPaymentResponse,
    GraphChannelsParams, GraphChannelsResponse, GraphNodesParams, GraphNodesResponse,
    HoldInvoiceLockParams, HoldInvoiceLockResult, InvoiceStatus, ListChannelsParams, ListChannelsResponse,
    ListPeersResponse, NewInvoiceParams, NewInvoiceResponse, NodeInfo, OpenChannelParams,
    OpenChannelResponse, ParseInvoiceResponse, PaymentStatus, Script, SendPaymentParams,
    SendPaymentResponse, ShutdownChannelParams, DEFAULT_HASH_ALGORITHM, DEFAULT_TESTNET_CURRENCY,
    MIN_FINAL_EXPIRY_DELTA_MS,
};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const HOLD_POLL_INTERVAL: Duration = Duration::from_millis(25);

#[derive(Debug, Serialize)]
struct JsonRpcRequest<P> {
    id: u64,
    jsonrpc: &'static str,
    method: &'static str,
    params: P,
}

#[derive(Debug, Deserialize)]
struct JsonRpcError {
    code: i64,
    message: String,
}

#[derive(Debug, Deserialize)]
struct JsonRpcResponse {
    result: Option<Value>,
    error: Option<JsonRpcError>,
}

/// Typed JSON-RPC 2.0 client for Nervos Fiber Network (`fnn v0.10.1`).
pub struct FiberClient {
    http: reqwest::Client,
    rpc_url: String,
    currency: String,
    next_id: AtomicU64,
}

impl FiberClient {
    /// Creates a new `FiberClient` targeting `rpc_url` with default testnet currency `"Fibt"`.
    pub fn new(rpc_url: impl Into<String>) -> Result<Self, FiberError> {
        Self::with_currency(rpc_url, DEFAULT_TESTNET_CURRENCY)
    }

    /// Creates a new `FiberClient` with an explicit invoice currency (e.g. `"Fibt"` or `"Fibb"`).
    pub fn with_currency(
        rpc_url: impl Into<String>,
        currency: impl Into<String>,
    ) -> Result<Self, FiberError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .map_err(|e| FiberError::NodeUnreachable(format!("failed to build http client: {e}")))?;

        Ok(Self {
            http,
            rpc_url: rpc_url.into(),
            currency: currency.into(),
            next_id: AtomicU64::new(1),
        })
    }

    pub fn rpc_url(&self) -> &str {
        &self.rpc_url
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    async fn call<P: Serialize, R: DeserializeOwned>(
        &self,
        method: &'static str,
        params: P,
    ) -> Result<R, FiberError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let req = JsonRpcRequest {
            id,
            jsonrpc: "2.0",
            method,
            params,
        };

        let resp = self
            .http
            .post(&self.rpc_url)
            .json(&req)
            .send()
            .await
            .map_err(|e| FiberError::NodeUnreachable(format!("{method} on {}: {e}", self.rpc_url)))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(FiberError::NodeUnreachable(format!(
                "{method} on {} returned HTTP {status}: {body}",
                self.rpc_url
            )));
        }

        let rpc_resp: JsonRpcResponse = resp.json().await.map_err(|e| {
            FiberError::RpcError {
                code: -32700,
                message: format!("failed to decode JSON-RPC response for {method}: {e}"),
            }
        })?;

        if let Some(err) = rpc_resp.error {
            return Err(FiberError::from_rpc_error(err.code, err.message));
        }

        let result_val = rpc_resp.result.unwrap_or(Value::Null);
        serde_json::from_value(result_val).map_err(|e| FiberError::RpcError {
            code: -32603,
            message: format!("failed to deserialize {method} result: {e}"),
        })
    }

    // --- Info & Peer ---

    pub async fn node_info(&self) -> Result<NodeInfo, FiberError> {
        self.call("node_info", json!([])).await
    }

    pub async fn connect_peer(&self, address: &str, save: Option<bool>) -> Result<(), FiberError> {
        let params = ConnectPeerParams {
            address: address.to_string(),
            save,
        };
        let _: Value = self.call("connect_peer", [params]).await?;
        Ok(())
    }

    pub async fn list_peers(&self) -> Result<ListPeersResponse, FiberError> {
        self.call("list_peers", json!([])).await
    }

    // --- Channel & Graph ---

    pub async fn open_channel(
        &self,
        params: OpenChannelParams,
    ) -> Result<OpenChannelResponse, FiberError> {
        self.call("open_channel", [params]).await
    }

    pub async fn list_channels(
        &self,
        params: ListChannelsParams,
    ) -> Result<ListChannelsResponse, FiberError> {
        self.call("list_channels", [params]).await
    }

    pub async fn shutdown_channel(&self, params: ShutdownChannelParams) -> Result<(), FiberError> {
        let _: Value = self.call("shutdown_channel", [params]).await?;
        Ok(())
    }

    pub async fn graph_nodes(
        &self,
        params: GraphNodesParams,
    ) -> Result<GraphNodesResponse, FiberError> {
        self.call("graph_nodes", [params]).await
    }

    pub async fn graph_channels(
        &self,
        params: GraphChannelsParams,
    ) -> Result<GraphChannelsResponse, FiberError> {
        self.call("graph_channels", [params]).await
    }

    // --- Invoice ---

    pub async fn new_invoice(
        &self,
        mut params: NewInvoiceParams,
    ) -> Result<NewInvoiceResponse, FiberError> {
        if params.currency.is_empty() {
            params.currency = self.currency.clone();
        }
        if params.hash_algorithm.is_empty() {
            params.hash_algorithm = DEFAULT_HASH_ALGORITHM.to_string();
        }
        let delta_ms = hex_to_u128(&params.final_expiry_delta)?;
        if delta_ms < MIN_FINAL_EXPIRY_DELTA_MS {
            return Err(FiberError::InvalidAmount(format!(
                "final_expiry_delta ({delta_ms} ms) must be >= {MIN_FINAL_EXPIRY_DELTA_MS} ms (0x927c00)"
            )));
        }
        self.call("new_invoice", [params]).await
    }

    pub async fn parse_invoice(&self, invoice: &str) -> Result<ParseInvoiceResponse, FiberError> {
        self.call("parse_invoice", json!([{ "invoice": invoice }]))
            .await
    }

    pub async fn get_invoice(&self, payment_hash: &str) -> Result<GetInvoiceResponse, FiberError> {
        self.call("get_invoice", json!([{ "payment_hash": payment_hash }]))
            .await
    }

    pub async fn cancel_invoice(
        &self,
        payment_hash: &str,
    ) -> Result<CancelInvoiceResponse, FiberError> {
        self.call("cancel_invoice", json!([{ "payment_hash": payment_hash }]))
            .await
    }

    /// Settles a held invoice with its preimage. `fnn v0.10.1` returns `null` or `{}` (`()`).
    pub async fn settle_invoice(
        &self,
        payment_hash: &str,
        payment_preimage: &str,
    ) -> Result<(), FiberError> {
        let _: Value = self
            .call(
                "settle_invoice",
                json!([{ "payment_hash": payment_hash, "payment_preimage": payment_preimage }]),
            )
            .await?;
        Ok(())
    }

    // --- Payment ---

    pub async fn send_payment(
        &self,
        params: SendPaymentParams,
    ) -> Result<SendPaymentResponse, FiberError> {
        self.call("send_payment", [params]).await
    }

    pub async fn get_payment(&self, payment_hash: &str) -> Result<GetPaymentResponse, FiberError> {
        self.call("get_payment", json!([{ "payment_hash": payment_hash }]))
            .await
    }

    // --- High-Level Hold Invoice Lock Primitive ---

    /// Verifies `invoice_address` via `parse_invoice` against expected trade parameters,
    /// dispatches `send_payment` from `self` (the payer), and polls `receiver.get_invoice`
    /// every 25ms until `InvoiceStatus::Received` (aborting immediately on payment failure).
    pub async fn lock_hold_invoice(
        &self,
        receiver: &FiberClient,
        params: HoldInvoiceLockParams<'_>,
    ) -> Result<HoldInvoiceLockResult, FiberError> {
        let parsed = self.parse_invoice(params.invoice_address).await?;
        let inv = &parsed.invoice;

        if !inv
            .data
            .payment_hash
            .eq_ignore_ascii_case(params.expected_payment_hash)
        {
            return Err(FiberError::InvoiceTampered(format!(
                "payment_hash mismatch: expected {}, got {}",
                params.expected_payment_hash, inv.data.payment_hash
            )));
        }

        let actual_amount = inv.amount_units().ok_or_else(|| {
            FiberError::InvoiceTampered("invoice missing or invalid amount".to_string())
        })?;
        if actual_amount != params.expected_amount_units {
            return Err(FiberError::InvoiceTampered(format!(
                "amount mismatch: expected {}, got {actual_amount}",
                params.expected_amount_units
            )));
        }

        if !scripts_match(
            inv.data.udt_type_script.as_ref(),
            params.expected_udt_type_script,
        ) {
            return Err(FiberError::InvoiceTampered(format!(
                "udt_type_script mismatch: expected {:?}, got {:?}",
                params.expected_udt_type_script, inv.data.udt_type_script
            )));
        }

        match inv.payee_pubkey() {
            Some(pk) if pk.eq_ignore_ascii_case(params.expected_payee_pubkey) => {}
            Some(pk) => {
                return Err(FiberError::InvoiceTampered(format!(
                    "payee_pubkey mismatch: expected {}, got {pk}",
                    params.expected_payee_pubkey
                )));
            }
            None => {
                return Err(FiberError::InvoiceTampered(
                    "invoice missing payee_public_key attribute".to_string(),
                ));
            }
        }

        let lock_start = Instant::now();
        let sent = self
            .send_payment(SendPaymentParams::for_invoice(params.invoice_address))
            .await?;
        if sent.status == PaymentStatus::Failed {
            let reason = sent
                .failed_error
                .unwrap_or_else(|| "payment failed immediately".to_string());
            return Err(FiberError::from_rpc_error(-32000, reason));
        }

        loop {
            let inv_state = receiver.get_invoice(params.expected_payment_hash).await?;
            match inv_state.status {
                InvoiceStatus::Received => {
                    return Ok(HoldInvoiceLockResult {
                        payment_hash: params.expected_payment_hash.to_string(),
                        invoice_status: InvoiceStatus::Received,
                        lock_latency_ms: lock_start.elapsed().as_millis() as u64,
                    });
                }
                InvoiceStatus::Expired => {
                    return Err(FiberError::InvoiceExpired(format!(
                        "invoice {} expired before HTLC arrival",
                        params.expected_payment_hash
                    )));
                }
                InvoiceStatus::Cancelled => {
                    return Err(FiberError::ConcurrentModification(format!(
                        "invoice {} was cancelled",
                        params.expected_payment_hash
                    )));
                }
                InvoiceStatus::Open | InvoiceStatus::Paid | InvoiceStatus::Unknown => {}
            }

            if let Ok(pay) = self.get_payment(params.expected_payment_hash).await {
                if pay.status == PaymentStatus::Failed {
                    let reason = pay
                        .failed_error
                        .unwrap_or_else(|| "payer payment failed".to_string());
                    return Err(FiberError::from_rpc_error(-32000, reason));
                }
            }

            if lock_start.elapsed() >= params.timeout {
                return Err(FiberError::InsufficientLiquidity(format!(
                    "timed out after {}ms waiting for invoice {} to reach Received",
                    params.timeout.as_millis(),
                    params.expected_payment_hash
                )));
            }

            tokio::time::sleep(HOLD_POLL_INTERVAL).await;
        }
    }
}

fn scripts_match(actual: Option<&Script>, expected: Option<&Script>) -> bool {
    match (actual, expected) {
        (None, None) => true,
        (Some(a), Some(e)) => {
            a.code_hash.eq_ignore_ascii_case(&e.code_hash)
                && a.hash_type.eq_ignore_ascii_case(&e.hash_type)
                && a.args.eq_ignore_ascii_case(&e.args)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rusd::rusd_udt_type_script;
    use crate::types::ChannelStateName;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_mock_rpc<F>(handler: F) -> String
    where
        F: Fn(&str, &Value) -> Value + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handler = Arc::new(handler);

        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let handler = Arc::clone(&handler);
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 16384];
                    let n = stream.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    let req_str = String::from_utf8_lossy(&buf[..n]);
                    let body = req_str.split("\r\n\r\n").nth(1).unwrap_or("{}");
                    let req_json: Value = serde_json::from_str(body).unwrap_or(json!({}));
                    let method = req_json["method"].as_str().unwrap_or("");
                    let params = &req_json["params"];
                    let resp_body = handler(method, params).to_string();
                    let http_resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        resp_body.len(),
                        resp_body
                    );
                    let _ = stream.write_all(http_resp.as_bytes()).await;
                });
            }
        });

        format!("http://{addr}/")
    }

    #[tokio::test]
    async fn node_info_and_list_channels_match_fnn_v0101_schema() {
        let url = spawn_mock_rpc(|method, _| match method {
            "node_info" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "pubkey": "027683301234567890123456789012345678901234567890123456789012341e8c",
                    "node_name": "customer-fnn",
                    "addresses": ["/ip4/127.0.0.1/tcp/8228/p2p/QmTest"],
                    "channel_count": "0x2",
                    "pending_channel_count": "0x0",
                    "peers_count": "0x3"
                }
            }),
            "list_channels" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "channels": [{
                        "channel_id": "0xf45cb9080000",
                        "channel_outpoint": "0xf45cb90800000000",
                        "pubkey": "036df61600005b07",
                        "funding_udt_type_script": null,
                        "is_public": true,
                        "state": { "state_name": "ChannelReady", "state_flags": [] },
                        "local_balance": "0x12a05f2000",
                        "remote_balance": "0x2540be400",
                        "offered_tlc_balance": "0x0",
                        "received_tlc_balance": "0x0",
                        "enabled": true
                    }]
                }
            }),
            _ => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
        })
        .await;

        let client = FiberClient::new(url).unwrap();
        let info = client.node_info().await.unwrap();
        assert!(info.pubkey.starts_with("02768330"));
        assert_eq!(info.channel_count, "0x2");

        let chs = client.list_channels(ListChannelsParams::default()).await.unwrap();
        assert_eq!(chs.channels.len(), 1);
        assert_eq!(chs.channels[0].state.state_name, ChannelStateName::ChannelReady);
        assert!(chs.channels[0].enabled);
    }

    #[tokio::test]
    async fn new_invoice_enforces_min_final_expiry_delta_and_settle_returns_unit() {
        let url = spawn_mock_rpc(|method, params| match method {
            "new_invoice" => {
                assert_eq!(params[0]["hash_algorithm"], "sha256");
                assert_eq!(params[0]["currency"], "Fibt");
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": {
                        "invoice_address": "fibt1000...",
                        "invoice": {
                            "currency": "Fibt",
                            "amount": "0x3b9aca00",
                            "data": {
                                "timestamp": "0x1",
                                "payment_hash": "0xaaaa",
                                "attrs": []
                            }
                        }
                    }
                })
            }
            "settle_invoice" => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
            _ => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
        })
        .await;

        let client = FiberClient::new(url).unwrap();
        let mut bad_params = NewInvoiceParams::hold_invoice("0x3b9aca00", "Fibt", "0xaaaa");
        bad_params.final_expiry_delta = "0x100".to_string();
        assert!(matches!(
            client.new_invoice(bad_params).await,
            Err(FiberError::InvalidAmount(_))
        ));

        let ok_params = NewInvoiceParams::hold_invoice("0x3b9aca00", "Fibt", "0xaaaa");
        let inv = client.new_invoice(ok_params).await.unwrap();
        assert_eq!(inv.invoice_address, "fibt1000...");

        client.settle_invoice("0xaaaa", "0xbbbb").await.unwrap();
    }

    #[tokio::test]
    async fn lock_hold_invoice_rejects_tampered_invoice_fields() {
        let rusd = rusd_udt_type_script();
        let url = spawn_mock_rpc(move |method, _| match method {
            "parse_invoice" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "invoice": {
                        "currency": "Fibt",
                        "amount": "0x3b9aca00",
                        "data": {
                            "timestamp": "0x1",
                            "payment_hash": "0x1111",
                            "attrs": [{ "payee_public_key": "03payee" }],
                            "udt_type_script": {
                                "code_hash": RUSD_CODE_HASH,
                                "hash_type": RUSD_HASH_TYPE,
                                "args": RUSD_ARGS
                            }
                        }
                    }
                }
            }),
            _ => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
        })
        .await;

        use crate::rusd::{RUSD_ARGS, RUSD_CODE_HASH, RUSD_HASH_TYPE};
        let payer = FiberClient::new(url.clone()).unwrap();
        let receiver = FiberClient::new(url).unwrap();

        // Wrong payment_hash
        let err = payer
            .lock_hold_invoice(
                &receiver,
                HoldInvoiceLockParams {
                    invoice_address: "fibt1...",
                    expected_payment_hash: "0x2222",
                    expected_amount_units: 1_000_000_000,
                    expected_udt_type_script: Some(&rusd),
                    expected_payee_pubkey: "03payee",
                    timeout: Duration::from_secs(1),
                },
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FiberError::InvoiceTampered(_)));

        // Wrong amount
        let err = payer
            .lock_hold_invoice(
                &receiver,
                HoldInvoiceLockParams {
                    invoice_address: "fibt1...",
                    expected_payment_hash: "0x1111",
                    expected_amount_units: 2_000_000_000,
                    expected_udt_type_script: Some(&rusd),
                    expected_payee_pubkey: "03payee",
                    timeout: Duration::from_secs(1),
                },
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FiberError::InvoiceTampered(_)));

        // Wrong UDT script (CKB None instead of RUSD)
        let err = payer
            .lock_hold_invoice(
                &receiver,
                HoldInvoiceLockParams {
                    invoice_address: "fibt1...",
                    expected_payment_hash: "0x1111",
                    expected_amount_units: 1_000_000_000,
                    expected_udt_type_script: None,
                    expected_payee_pubkey: "03payee",
                    timeout: Duration::from_secs(1),
                },
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FiberError::InvoiceTampered(_)));

        // Wrong payee_pubkey
        let err = payer
            .lock_hold_invoice(
                &receiver,
                HoldInvoiceLockParams {
                    invoice_address: "fibt1...",
                    expected_payment_hash: "0x1111",
                    expected_amount_units: 1_000_000_000,
                    expected_udt_type_script: Some(&rusd),
                    expected_payee_pubkey: "03attacker",
                    timeout: Duration::from_secs(1),
                },
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FiberError::InvoiceTampered(_)));
    }

    #[tokio::test]
    async fn lock_hold_invoice_polls_until_received_and_aborts_on_payment_failure() {
        let poll_count = Arc::new(Mutex::new(0u32));
        let poll_count_clone = Arc::clone(&poll_count);

        let receiver_url = spawn_mock_rpc(move |method, _| match method {
            "get_invoice" => {
                let mut count = poll_count_clone.lock().unwrap();
                *count += 1;
                let status = if *count >= 3 { "Received" } else { "Open" };
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": {
                        "invoice_address": "fibt1...",
                        "status": status,
                        "invoice": {
                            "currency": "Fibt",
                            "amount": "0x3b9aca00",
                            "data": { "timestamp": "0x1", "payment_hash": "0x1111", "attrs": [] }
                        }
                    }
                })
            }
            _ => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
        })
        .await;

        let payer_url = spawn_mock_rpc(|method, _| match method {
            "parse_invoice" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "invoice": {
                        "currency": "Fibt",
                        "amount": "0x3b9aca00",
                        "data": {
                            "timestamp": "0x1",
                            "payment_hash": "0x1111",
                            "attrs": [{ "payee_public_key": "03payee" }]
                        }
                    }
                }
            }),
            "send_payment" | "get_payment" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "payment_hash": "0x1111",
                    "status": "Inflight"
                }
            }),
            _ => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
        })
        .await;

        let payer = FiberClient::new(payer_url).unwrap();
        let receiver = FiberClient::new(receiver_url).unwrap();
        let res = payer
            .lock_hold_invoice(
                &receiver,
                HoldInvoiceLockParams {
                    invoice_address: "fibt1...",
                    expected_payment_hash: "0x1111",
                    expected_amount_units: 1_000_000_000,
                    expected_udt_type_script: None,
                    expected_payee_pubkey: "03payee",
                    timeout: Duration::from_secs(2),
                },
            )
            .await
            .unwrap();
        assert_eq!(res.invoice_status, InvoiceStatus::Received);
        assert!(*poll_count.lock().unwrap() >= 3);

        // Now test immediate abort when payer.get_payment returns Failed
        let fail_receiver_url = spawn_mock_rpc(|method, _| match method {
            "get_invoice" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "invoice_address": "fibt1...",
                    "status": "Open",
                    "invoice": {
                        "currency": "Fibt",
                        "amount": "0x3b9aca00",
                        "data": { "timestamp": "0x1", "payment_hash": "0x1111", "attrs": [] }
                    }
                }
            }),
            _ => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
        })
        .await;

        let fail_payer_url = spawn_mock_rpc(|method, _| match method {
            "parse_invoice" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "invoice": {
                        "currency": "Fibt",
                        "amount": "0x3b9aca00",
                        "data": {
                            "timestamp": "0x1",
                            "payment_hash": "0x1111",
                            "attrs": [{ "payee_public_key": "03payee" }]
                        }
                    }
                }
            }),
            "send_payment" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": { "payment_hash": "0x1111", "status": "Created" }
            }),
            "get_payment" => json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "payment_hash": "0x1111",
                    "status": "Failed",
                    "failed_error": "Failed to build route: no path found"
                }
            }),
            _ => json!({ "jsonrpc": "2.0", "id": 1, "result": null }),
        })
        .await;

        let fail_payer = FiberClient::new(fail_payer_url).unwrap();
        let fail_receiver = FiberClient::new(fail_receiver_url).unwrap();
        let err = fail_payer
            .lock_hold_invoice(
                &fail_receiver,
                HoldInvoiceLockParams {
                    invoice_address: "fibt1...",
                    expected_payment_hash: "0x1111",
                    expected_amount_units: 1_000_000_000,
                    expected_udt_type_script: None,
                    expected_payee_pubkey: "03payee",
                    timeout: Duration::from_secs(10),
                },
            )
            .await
            .unwrap_err();
        assert!(matches!(err, FiberError::InsufficientLiquidity(_)));
    }
}
