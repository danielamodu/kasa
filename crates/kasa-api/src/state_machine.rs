use crate::db::{DbError, TradeStore};
use crate::models::{
    AcceptTradeRequest, AgentId, AssetSymbol, CancelTradeRequest, CreateTradeRequest,
    FiatSentRequest, ReleaseTradeRequest, TradeDirection, TradeEvent, TradeRecord, TradeStatus,
};
use crate::preimage::{self, PreimageError};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;
use tokio::sync::{broadcast, Mutex};
use uuid::Uuid;

pub const DEFAULT_TRADE_TTL_MS: i64 = 15 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FiberNodeRole {
    Customer,
    Agent(AgentId),
}

#[derive(Debug, Clone)]
pub struct NewInvoiceParams {
    pub payment_hash: String,
    pub amount_units: String,
    pub asset: AssetSymbol,
    pub description: String,
    pub expiry_secs: u64,
    pub allow_mpp: bool,
    pub allow_trampoline: bool,
}

#[derive(Debug, Clone)]
pub struct IssuedInvoice {
    pub invoice_address: String,
    pub payment_hash: String,
}

#[derive(Debug, Clone)]
pub struct ParsedInvoice {
    pub payment_hash: String,
    pub amount_units: String,
    pub asset: AssetSymbol,
    pub payee_pubkey: String,
}

#[derive(Debug, Clone)]
pub struct LockResult {
    pub lock_latency_ms: i64,
    pub route_hops: Option<i64>,
    pub channel_outpoint: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SettleResult {
    pub settle_latency_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvoiceGatewayStatus {
    Open,
    Received,
    Paid,
    Cancelled,
    Expired,
}

#[derive(Debug, Clone)]
pub struct InvoiceInfo {
    pub status: InvoiceGatewayStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentGatewayStatus {
    Created,
    Inflight,
    Success,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct PaymentInfo {
    pub status: PaymentGatewayStatus,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GatewayError {
    #[error("insufficient liquidity: {0}")]
    InsufficientLiquidity(String),
    #[error("invoice tampered: {0}")]
    InvoiceTampered(String),
    #[error("invoice expired: {0}")]
    InvoiceExpired(String),
    #[error("preimage mismatch: {0}")]
    PreimageMismatch(String),
    #[error("channel unavailable: {0}")]
    ChannelUnavailable(String),
    #[error("node unreachable: {0}")]
    NodeUnreachable(String),
    #[error("rpc error: {0}")]
    Rpc(String),
}

#[async_trait]
pub trait FiberGateway: Send + Sync {
    async fn node_pubkey(&self, role: FiberNodeRole) -> Result<String, GatewayError>;

    async fn new_invoice(
        &self,
        receiver: FiberNodeRole,
        params: NewInvoiceParams,
    ) -> Result<IssuedInvoice, GatewayError>;

    async fn parse_invoice(
        &self,
        payer: FiberNodeRole,
        invoice_address: &str,
    ) -> Result<ParsedInvoice, GatewayError>;

    async fn lock_hold_invoice(
        &self,
        payer: FiberNodeRole,
        receiver: FiberNodeRole,
        invoice_address: &str,
        payment_hash: &str,
    ) -> Result<LockResult, GatewayError>;

    async fn settle_invoice(
        &self,
        receiver: FiberNodeRole,
        payment_hash: &str,
        preimage: &str,
    ) -> Result<SettleResult, GatewayError>;

    async fn cancel_invoice(
        &self,
        receiver: FiberNodeRole,
        payment_hash: &str,
    ) -> Result<(), GatewayError>;

    async fn get_invoice(
        &self,
        receiver: FiberNodeRole,
        payment_hash: &str,
    ) -> Result<InvoiceInfo, GatewayError>;

    async fn get_payment(
        &self,
        payer: FiberNodeRole,
        payment_hash: &str,
    ) -> Result<Option<PaymentInfo>, GatewayError>;
}

#[derive(Debug, Error)]
pub enum StateMachineError {
    #[error("trade not found: {0}")]
    NotFound(String),
    #[error("preimage must never be sent on trade creation")]
    PrematurePreimage,
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("preimage error: {0}")]
    Preimage(#[from] PreimageError),
    #[error("invalid state transition from {from:?} during {action}")]
    InvalidTransition { from: TradeStatus, action: String },
    #[error("trade expired")]
    TradeExpired,
    #[error("invoice tampered: {0}")]
    InvoiceTampered(String),
    #[error("gateway error: {0}")]
    Gateway(#[from] GatewayError),
    #[error("database error: {0}")]
    Db(#[from] DbError),
}

pub struct TradeEngine<G: FiberGateway> {
    store: TradeStore,
    gateway: Arc<G>,
    locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    events_tx: broadcast::Sender<TradeEvent>,
    trade_ttl_ms: i64,
}

impl<G: FiberGateway> TradeEngine<G> {
    pub fn new(store: TradeStore, gateway: Arc<G>) -> Self {
        let (events_tx, _) = broadcast::channel(256);
        Self {
            store,
            gateway,
            locks: Mutex::new(HashMap::new()),
            events_tx,
            trade_ttl_ms: DEFAULT_TRADE_TTL_MS,
        }
    }

    pub fn with_ttl_ms(mut self, ttl_ms: i64) -> Self {
        self.trade_ttl_ms = ttl_ms;
        self
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TradeEvent> {
        self.events_tx.subscribe()
    }

    pub fn store(&self) -> &TradeStore {
        &self.store
    }

    pub fn gateway(&self) -> &Arc<G> {
        &self.gateway
    }

    async fn trade_lock(&self, trade_id: &str) -> Arc<Mutex<()>> {
        let mut map = self.locks.lock().await;
        map.entry(trade_id.to_string())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }

    fn emit(&self, event_type: &str, trade: &TradeRecord) {
        let _ = self.events_tx.send(TradeEvent {
            event_type: event_type.to_string(),
            trade: trade.clone(),
            timestamp: now_ms(),
        });
    }

    /// Returns `(payer_node, receiver_node)` for the crypto leg of a trade.
    pub fn trade_nodes(
        direction: TradeDirection,
        agent_id: AgentId,
    ) -> (FiberNodeRole, FiberNodeRole) {
        match direction {
            TradeDirection::CashOut => (FiberNodeRole::Customer, FiberNodeRole::Agent(agent_id)),
            TradeDirection::CashIn => (FiberNodeRole::Agent(agent_id), FiberNodeRole::Customer),
        }
    }

    pub async fn create_trade(
        &self,
        req: CreateTradeRequest,
    ) -> Result<TradeRecord, StateMachineError> {
        if req.preimage.is_some() {
            return Err(StateMachineError::PrematurePreimage);
        }

        let amount: u128 = req
            .amount_units
            .parse()
            .map_err(|_| StateMachineError::InvalidInput("amount_units must be an integer".into()))?;
        if amount == 0 {
            return Err(StateMachineError::InvalidInput(
                "amount_units must be greater than zero".into(),
            ));
        }

        let now = now_ms();
        let id = Uuid::new_v4().to_string();
        let (_payer, receiver) = Self::trade_nodes(req.direction, req.agent_id);

        let (payment_hash, invoice_address, status) = match req.direction {
            TradeDirection::CashOut => {
                let raw_hash = req.payment_hash.as_deref().ok_or_else(|| {
                    StateMachineError::InvalidInput(
                        "payment_hash is required for CASH_OUT trades".into(),
                    )
                })?;
                let normalized_hash = preimage::normalize_hex32(raw_hash)?;
                let issued = self
                    .gateway
                    .new_invoice(
                        receiver,
                        NewInvoiceParams {
                            payment_hash: normalized_hash.clone(),
                            amount_units: req.amount_units.clone(),
                            asset: req.asset,
                            description: format!("Kasa CASH_OUT {id}"),
                            expiry_secs: (self.trade_ttl_ms / 1000).max(60) as u64,
                            allow_mpp: req.allow_mpp,
                            allow_trampoline: req.allow_trampoline,
                        },
                    )
                    .await?;
                (
                    Some(normalized_hash),
                    Some(issued.invoice_address),
                    TradeStatus::InvoiceIssued,
                )
            }
            TradeDirection::CashIn => {
                if req.payment_hash.is_some() {
                    return Err(StateMachineError::InvalidInput(
                        "CASH_IN trades must not include payment_hash at creation".into(),
                    ));
                }
                (None, None, TradeStatus::Created)
            }
        };

        let trade = TradeRecord {
            id,
            direction: req.direction,
            corridor: req.corridor,
            asset: req.asset,
            amount_units: req.amount_units,
            display_amount: req.display_amount,
            fiat_amount: req.fiat_amount,
            agent_id: req.agent_id,
            payment_hash,
            invoice_address,
            allow_mpp: req.allow_mpp,
            allow_trampoline: req.allow_trampoline,
            status,
            fiat_reference: None,
            preimage: None,
            lock_latency_ms: None,
            settle_latency_ms: None,
            route_hops: None,
            channel_outpoint: None,
            error_message: None,
            expires_at: now + self.trade_ttl_ms,
            created_at: now,
            updated_at: now,
        };

        self.store.insert_trade(&trade).await?;
        self.emit("trade.created", &trade);
        Ok(trade)
    }

    pub async fn accept_trade(
        &self,
        trade_id: &str,
        req: AcceptTradeRequest,
    ) -> Result<TradeRecord, StateMachineError> {
        let lock = self.trade_lock(trade_id).await;
        let _guard = lock.lock().await;

        let mut trade = self
            .store
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| StateMachineError::NotFound(trade_id.to_string()))?;

        if trade.direction != TradeDirection::CashIn {
            return Err(StateMachineError::InvalidInput(
                "accept_trade is only valid for CASH_IN trades".into(),
            ));
        }

        if trade.status != TradeStatus::Created {
            return Err(StateMachineError::InvalidTransition {
                from: trade.status,
                action: "accept_trade".into(),
            });
        }

        let now = now_ms();
        if now >= trade.expires_at {
            trade.status = TradeStatus::Expired;
            trade.updated_at = now;
            self.store.update_trade(&trade).await?;
            self.emit("trade.expired", &trade);
            return Err(StateMachineError::TradeExpired);
        }

        let normalized_hash = preimage::normalize_hex32(&req.payment_hash)?;
        let (_payer, receiver) = Self::trade_nodes(trade.direction, trade.agent_id);
        let remaining_secs = ((trade.expires_at - now) / 1000).max(60) as u64;

        let issued = self
            .gateway
            .new_invoice(
                receiver,
                NewInvoiceParams {
                    payment_hash: normalized_hash.clone(),
                    amount_units: trade.amount_units.clone(),
                    asset: trade.asset,
                    description: format!("Kasa CASH_IN {}", trade.id),
                    expiry_secs: remaining_secs,
                    allow_mpp: trade.allow_mpp,
                    allow_trampoline: trade.allow_trampoline,
                },
            )
            .await?;

        trade.payment_hash = Some(normalized_hash);
        trade.invoice_address = Some(issued.invoice_address);
        trade.status = TradeStatus::InvoiceIssued;
        trade.updated_at = now_ms();

        self.store.update_trade(&trade).await?;
        self.emit("trade.invoice_issued", &trade);
        Ok(trade)
    }

    pub async fn lock_trade(&self, trade_id: &str) -> Result<TradeRecord, StateMachineError> {
        let lock = self.trade_lock(trade_id).await;
        let _guard = lock.lock().await;

        let mut trade = self
            .store
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| StateMachineError::NotFound(trade_id.to_string()))?;

        if trade.status != TradeStatus::InvoiceIssued {
            return Err(StateMachineError::InvalidTransition {
                from: trade.status,
                action: "lock_trade".into(),
            });
        }

        let now = now_ms();
        if now >= trade.expires_at {
            trade.status = TradeStatus::Expired;
            trade.updated_at = now;
            self.store.update_trade(&trade).await?;
            self.emit("trade.expired", &trade);
            return Err(StateMachineError::TradeExpired);
        }

        let invoice_address = trade.invoice_address.as_deref().ok_or_else(|| {
            StateMachineError::InvalidInput("missing invoice_address on INVOICE_ISSUED trade".into())
        })?;
        let payment_hash = trade.payment_hash.as_deref().ok_or_else(|| {
            StateMachineError::InvalidInput("missing payment_hash on INVOICE_ISSUED trade".into())
        })?;

        let (payer, receiver) = Self::trade_nodes(trade.direction, trade.agent_id);

        // Cryptographic parse_invoice anti-tamper guard before sending any HTLC.
        let parsed = self.gateway.parse_invoice(payer, invoice_address).await?;
        let expected_receiver_pubkey = self.gateway.node_pubkey(receiver).await?;
        verify_parsed_invoice(&trade, &parsed, &expected_receiver_pubkey)?;

        match self
            .gateway
            .lock_hold_invoice(payer, receiver, invoice_address, payment_hash)
            .await
        {
            Ok(lock_res) => {
                trade.status = TradeStatus::LockedInFlight;
                trade.lock_latency_ms = Some(lock_res.lock_latency_ms);
                trade.route_hops = lock_res.route_hops;
                trade.channel_outpoint = lock_res.channel_outpoint;
                trade.error_message = None;
                trade.updated_at = now_ms();
                self.store.update_trade(&trade).await?;
                self.emit("trade.locked", &trade);
                Ok(trade)
            }
            Err(err) => {
                trade.status = TradeStatus::Failed;
                trade.error_message = Some(err.to_string());
                trade.updated_at = now_ms();
                self.store.update_trade(&trade).await?;
                self.emit("trade.failed", &trade);
                Err(StateMachineError::Gateway(err))
            }
        }
    }

    pub async fn mark_fiat_sent(
        &self,
        trade_id: &str,
        req: FiatSentRequest,
    ) -> Result<TradeRecord, StateMachineError> {
        let lock = self.trade_lock(trade_id).await;
        let _guard = lock.lock().await;

        let mut trade = self
            .store
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| StateMachineError::NotFound(trade_id.to_string()))?;

        if trade.status != TradeStatus::LockedInFlight {
            return Err(StateMachineError::InvalidTransition {
                from: trade.status,
                action: "mark_fiat_sent".into(),
            });
        }

        let reference = req.fiat_reference.trim();
        if reference.is_empty() {
            return Err(StateMachineError::InvalidInput(
                "fiat_reference must not be empty".into(),
            ));
        }

        trade.fiat_reference = Some(reference.to_string());
        trade.status = TradeStatus::FiatMarkedSent;
        trade.updated_at = now_ms();

        self.store.update_trade(&trade).await?;
        self.emit("trade.fiat_sent", &trade);
        Ok(trade)
    }

    pub async fn release_trade(
        &self,
        trade_id: &str,
        req: ReleaseTradeRequest,
    ) -> Result<TradeRecord, StateMachineError> {
        let lock = self.trade_lock(trade_id).await;
        let _guard = lock.lock().await;

        let mut trade = self
            .store
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| StateMachineError::NotFound(trade_id.to_string()))?;

        if trade.status != TradeStatus::FiatMarkedSent {
            return Err(StateMachineError::InvalidTransition {
                from: trade.status,
                action: "release_trade".into(),
            });
        }

        let payment_hash = trade.payment_hash.as_deref().ok_or_else(|| {
            StateMachineError::InvalidInput("missing payment_hash on trade".into())
        })?;

        let normalized_preimage = preimage::normalize_hex32(&req.preimage)?;
        preimage::verify_preimage(&normalized_preimage, payment_hash)?;

        let (_payer, receiver) = Self::trade_nodes(trade.direction, trade.agent_id);
        let settle_res = self
            .gateway
            .settle_invoice(receiver, payment_hash, &normalized_preimage)
            .await?;

        trade.preimage = Some(normalized_preimage);
        trade.settle_latency_ms = Some(settle_res.settle_latency_ms);
        trade.status = TradeStatus::Settled;
        trade.updated_at = now_ms();

        self.store.update_trade(&trade).await?;
        self.emit("trade.settled", &trade);
        Ok(trade)
    }

    pub async fn cancel_trade(
        &self,
        trade_id: &str,
        req: CancelTradeRequest,
    ) -> Result<TradeRecord, StateMachineError> {
        let lock = self.trade_lock(trade_id).await;
        let _guard = lock.lock().await;

        let mut trade = self
            .store
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| StateMachineError::NotFound(trade_id.to_string()))?;

        if !matches!(
            trade.status,
            TradeStatus::Created | TradeStatus::InvoiceIssued | TradeStatus::LockedInFlight
        ) {
            return Err(StateMachineError::InvalidTransition {
                from: trade.status,
                action: "cancel_trade".into(),
            });
        }

        if let Some(payment_hash) = trade.payment_hash.as_deref() {
            let (_payer, receiver) = Self::trade_nodes(trade.direction, trade.agent_id);
            self.gateway.cancel_invoice(receiver, payment_hash).await?;
        }

        trade.status = TradeStatus::Cancelled;
        trade.error_message = req.reason;
        trade.updated_at = now_ms();

        self.store.update_trade(&trade).await?;
        self.emit("trade.cancelled", &trade);
        Ok(trade)
    }

    pub async fn get_trade(&self, trade_id: &str) -> Result<TradeRecord, StateMachineError> {
        let mut trade = self
            .store
            .get_trade(trade_id)
            .await?
            .ok_or_else(|| StateMachineError::NotFound(trade_id.to_string()))?;

        if matches!(
            trade.status,
            TradeStatus::Created | TradeStatus::InvoiceIssued
        ) && now_ms() >= trade.expires_at
        {
            let lock = self.trade_lock(trade_id).await;
            let _guard = lock.lock().await;
            if let Some(mut fresh) = self.store.get_trade(trade_id).await? {
                if matches!(
                    fresh.status,
                    TradeStatus::Created | TradeStatus::InvoiceIssued
                ) && now_ms() >= fresh.expires_at
                {
                    if let Some(payment_hash) = fresh.payment_hash.as_deref() {
                        let (_payer, receiver) =
                            Self::trade_nodes(fresh.direction, fresh.agent_id);
                        let _ = self.gateway.cancel_invoice(receiver, payment_hash).await;
                    }
                    fresh.status = TradeStatus::Expired;
                    fresh.updated_at = now_ms();
                    self.store.update_trade(&fresh).await?;
                    self.emit("trade.expired", &fresh);
                }
                trade = fresh;
            }
        }

        Ok(trade)
    }

    pub async fn sweep_expired_trades(&self) -> Result<Vec<TradeRecord>, StateMachineError> {
        let now = now_ms();
        let candidates = self.store.list_expirable_trades(now).await?;
        let mut expired = Vec::new();

        for candidate in candidates {
            let lock = self.trade_lock(&candidate.id).await;
            let _guard = lock.lock().await;

            let Some(mut trade) = self.store.get_trade(&candidate.id).await? else {
                continue;
            };

            if !matches!(
                trade.status,
                TradeStatus::Created | TradeStatus::InvoiceIssued
            ) || now_ms() < trade.expires_at
            {
                continue;
            }

            if let Some(payment_hash) = trade.payment_hash.as_deref() {
                let (_payer, receiver) = Self::trade_nodes(trade.direction, trade.agent_id);
                let _ = self.gateway.cancel_invoice(receiver, payment_hash).await;
            }

            trade.status = TradeStatus::Expired;
            trade.updated_at = now_ms();
            self.store.update_trade(&trade).await?;
            self.emit("trade.expired", &trade);
            expired.push(trade);
        }

        Ok(expired)
    }

    pub async fn reconcile_active_trades(&self) -> Result<Vec<TradeRecord>, StateMachineError> {
        let active = self.store.list_active_trades().await?;
        let mut updated = Vec::new();

        for item in active {
            let lock = self.trade_lock(&item.id).await;
            let _guard = lock.lock().await;

            let Some(mut trade) = self.store.get_trade(&item.id).await? else {
                continue;
            };

            if trade.status.is_terminal() {
                continue;
            }

            let now = now_ms();
            if matches!(
                trade.status,
                TradeStatus::Created | TradeStatus::InvoiceIssued
            ) && now >= trade.expires_at
            {
                if let Some(payment_hash) = trade.payment_hash.as_deref() {
                    let (_payer, receiver) = Self::trade_nodes(trade.direction, trade.agent_id);
                    let _ = self.gateway.cancel_invoice(receiver, payment_hash).await;
                }
                trade.status = TradeStatus::Expired;
                trade.updated_at = now;
                self.store.update_trade(&trade).await?;
                self.emit("trade.expired", &trade);
                updated.push(trade);
                continue;
            }

            let Some(payment_hash) = trade.payment_hash.clone() else {
                continue;
            };

            let (payer, receiver) = Self::trade_nodes(trade.direction, trade.agent_id);
            let Ok(inv_info) = self.gateway.get_invoice(receiver, &payment_hash).await else {
                continue;
            };

            let next_status = match inv_info.status {
                InvoiceGatewayStatus::Paid => Some((TradeStatus::Settled, None)),
                InvoiceGatewayStatus::Cancelled => {
                    Some((TradeStatus::Cancelled, Some("invoice cancelled on node".into())))
                }
                InvoiceGatewayStatus::Expired => Some((TradeStatus::Expired, None)),
                InvoiceGatewayStatus::Received => {
                    if trade.status == TradeStatus::InvoiceIssued {
                        Some((TradeStatus::LockedInFlight, None))
                    } else {
                        None
                    }
                }
                InvoiceGatewayStatus::Open => {
                    if let Ok(Some(pay_info)) = self.gateway.get_payment(payer, &payment_hash).await
                    {
                        if let PaymentGatewayStatus::Failed(reason) = pay_info.status {
                            Some((TradeStatus::Failed, Some(reason)))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
            };

            if let Some((new_status, err_msg)) = next_status {
                if new_status != trade.status {
                    trade.status = new_status;
                    if err_msg.is_some() {
                        trade.error_message = err_msg;
                    }
                    trade.updated_at = now_ms();
                    self.store.update_trade(&trade).await?;
                    self.emit("trade.reconciled", &trade);
                    updated.push(trade);
                }
            }
        }

        Ok(updated)
    }
}

fn verify_parsed_invoice(
    trade: &TradeRecord,
    parsed: &ParsedInvoice,
    expected_receiver_pubkey: &str,
) -> Result<(), StateMachineError> {
    let expected_hash = trade.payment_hash.as_deref().unwrap_or_default();
    if !parsed.payment_hash.eq_ignore_ascii_case(expected_hash) {
        return Err(StateMachineError::InvoiceTampered(format!(
            "payment_hash mismatch: expected {expected_hash}, got {}",
            parsed.payment_hash
        )));
    }

    if parsed.amount_units != trade.amount_units {
        return Err(StateMachineError::InvoiceTampered(format!(
            "amount mismatch: expected {}, got {}",
            trade.amount_units, parsed.amount_units
        )));
    }

    if parsed.asset != trade.asset {
        return Err(StateMachineError::InvoiceTampered(format!(
            "asset mismatch: expected {:?}, got {:?}",
            trade.asset, parsed.asset
        )));
    }

    if !parsed
        .payee_pubkey
        .eq_ignore_ascii_case(expected_receiver_pubkey)
    {
        return Err(StateMachineError::InvoiceTampered(format!(
            "payee_pubkey mismatch: expected {expected_receiver_pubkey}, got {}",
            parsed.payee_pubkey
        )));
    }

    Ok(())
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CorridorCode;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tempfile::NamedTempFile;

    #[derive(Default)]
    struct MockState {
        invoices: HashMap<String, (FiberNodeRole, InvoiceGatewayStatus, ParsedInvoice)>,
        payments: HashMap<String, PaymentGatewayStatus>,
        tamper_amount_on_parse: Option<String>,
        tamper_payee_on_parse: Option<String>,
        tamper_asset_on_parse: Option<AssetSymbol>,
        settle_delay_ms: u64,
        cancel_delay_ms: u64,
    }

    struct MockFiberGateway {
        state: Mutex<MockState>,
        settle_calls: AtomicUsize,
        cancel_calls: AtomicUsize,
    }

    impl MockFiberGateway {
        fn new() -> Self {
            Self {
                state: Mutex::new(MockState::default()),
                settle_calls: AtomicUsize::new(0),
                cancel_calls: AtomicUsize::new(0),
            }
        }

        fn pubkey_for(role: FiberNodeRole) -> String {
            match role {
                FiberNodeRole::Customer => "02customerpubkey".to_string(),
                FiberNodeRole::Agent(AgentId::Jakarta) => "03jakartapubkey".to_string(),
                FiberNodeRole::Agent(AgentId::Lagos) => "03lagospubkey".to_string(),
            }
        }
    }

    #[async_trait]
    impl FiberGateway for MockFiberGateway {
        async fn node_pubkey(&self, role: FiberNodeRole) -> Result<String, GatewayError> {
            Ok(Self::pubkey_for(role))
        }

        async fn new_invoice(
            &self,
            receiver: FiberNodeRole,
            params: NewInvoiceParams,
        ) -> Result<IssuedInvoice, GatewayError> {
            let invoice_address = format!("fibt1mock_{}", &params.payment_hash[2..10]);
            let parsed = ParsedInvoice {
                payment_hash: params.payment_hash.clone(),
                amount_units: params.amount_units,
                asset: params.asset,
                payee_pubkey: Self::pubkey_for(receiver),
            };
            let mut st = self.state.lock().await;
            st.invoices.insert(
                params.payment_hash.clone(),
                (receiver, InvoiceGatewayStatus::Open, parsed),
            );
            Ok(IssuedInvoice {
                invoice_address,
                payment_hash: params.payment_hash,
            })
        }

        async fn parse_invoice(
            &self,
            _payer: FiberNodeRole,
            invoice_address: &str,
        ) -> Result<ParsedInvoice, GatewayError> {
            let st = self.state.lock().await;
            let prefix = invoice_address
                .strip_prefix("fibt1mock_")
                .ok_or_else(|| GatewayError::InvoiceTampered("unknown invoice".into()))?;
            let (_, _, mut parsed) = st
                .invoices
                .iter()
                .find(|(hash, _)| hash[2..10] == *prefix)
                .map(|(_, v)| v.clone())
                .ok_or_else(|| GatewayError::InvoiceTampered("invoice not found".into()))?;

            if let Some(amount) = &st.tamper_amount_on_parse {
                parsed.amount_units = amount.clone();
            }
            if let Some(payee) = &st.tamper_payee_on_parse {
                parsed.payee_pubkey = payee.clone();
            }
            if let Some(asset) = st.tamper_asset_on_parse {
                parsed.asset = asset;
            }
            Ok(parsed)
        }

        async fn lock_hold_invoice(
            &self,
            _payer: FiberNodeRole,
            _receiver: FiberNodeRole,
            _invoice_address: &str,
            payment_hash: &str,
        ) -> Result<LockResult, GatewayError> {
            let mut st = self.state.lock().await;
            if let Some(entry) = st.invoices.get_mut(payment_hash) {
                entry.1 = InvoiceGatewayStatus::Received;
            }
            st.payments
                .insert(payment_hash.to_string(), PaymentGatewayStatus::Inflight);
            Ok(LockResult {
                lock_latency_ms: 42,
                route_hops: Some(2),
                channel_outpoint: Some("0xchannel01".into()),
            })
        }

        async fn settle_invoice(
            &self,
            _receiver: FiberNodeRole,
            payment_hash: &str,
            _preimage: &str,
        ) -> Result<SettleResult, GatewayError> {
            self.settle_calls.fetch_add(1, Ordering::SeqCst);
            let delay = { self.state.lock().await.settle_delay_ms };
            if delay > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
            }
            let mut st = self.state.lock().await;
            if let Some(entry) = st.invoices.get_mut(payment_hash) {
                entry.1 = InvoiceGatewayStatus::Paid;
            }
            st.payments
                .insert(payment_hash.to_string(), PaymentGatewayStatus::Success);
            Ok(SettleResult {
                settle_latency_ms: 3,
            })
        }

        async fn cancel_invoice(
            &self,
            _receiver: FiberNodeRole,
            payment_hash: &str,
        ) -> Result<(), GatewayError> {
            self.cancel_calls.fetch_add(1, Ordering::SeqCst);
            let delay = { self.state.lock().await.cancel_delay_ms };
            if delay > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
            }
            let mut st = self.state.lock().await;
            if let Some(entry) = st.invoices.get_mut(payment_hash) {
                entry.1 = InvoiceGatewayStatus::Cancelled;
            }
            st.payments.insert(
                payment_hash.to_string(),
                PaymentGatewayStatus::Failed("InvoiceCancelled".into()),
            );
            Ok(())
        }

        async fn get_invoice(
            &self,
            _receiver: FiberNodeRole,
            payment_hash: &str,
        ) -> Result<InvoiceInfo, GatewayError> {
            let st = self.state.lock().await;
            let entry = st
                .invoices
                .get(payment_hash)
                .ok_or_else(|| GatewayError::Rpc("invoice not found".into()))?;
            Ok(InvoiceInfo {
                status: entry.1.clone(),
            })
        }

        async fn get_payment(
            &self,
            _payer: FiberNodeRole,
            payment_hash: &str,
        ) -> Result<Option<PaymentInfo>, GatewayError> {
            let st = self.state.lock().await;
            Ok(st
                .payments
                .get(payment_hash)
                .cloned()
                .map(|status| PaymentInfo { status }))
        }
    }

    async fn setup_engine() -> (NamedTempFile, TradeEngine<MockFiberGateway>, Arc<MockFiberGateway>) {
        let db_file = NamedTempFile::new().expect("temp db file");
        let url = format!("sqlite://{}", db_file.path().to_string_lossy());
        let store = TradeStore::connect(&url).await.expect("connect store");
        let gateway = Arc::new(MockFiberGateway::new());
        let engine = TradeEngine::new(store, gateway.clone());
        (db_file, engine, gateway)
    }

    fn sample_preimage_and_hash() -> (String, String) {
        let preimage =
            "0x1111111111111111111111111111111111111111111111111111111111111111".to_string();
        let hash = preimage::compute_payment_hash(&preimage).unwrap();
        (preimage, hash)
    }

    #[tokio::test]
    async fn cash_out_full_lifecycle_succeeds() {
        let (_db, engine, _gw) = setup_engine().await;
        let (preimage, payment_hash) = sample_preimage_and_hash();

        let created = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashOut,
                corridor: CorridorCode::IDR,
                asset: AssetSymbol::CKB,
                amount_units: "1000000000".into(),
                display_amount: "10".into(),
                fiat_amount: "160000".into(),
                agent_id: AgentId::Jakarta,
                payment_hash: Some(payment_hash.clone()),
                allow_mpp: true,
                allow_trampoline: false,
                preimage: None,
            })
            .await
            .expect("create CASH_OUT");

        assert_eq!(created.status, TradeStatus::InvoiceIssued);
        assert!(created.invoice_address.is_some());
        assert!(created.preimage.is_none());

        let locked = engine.lock_trade(&created.id).await.expect("lock");
        assert_eq!(locked.status, TradeStatus::LockedInFlight);
        assert_eq!(locked.lock_latency_ms, Some(42));
        assert_eq!(locked.route_hops, Some(2));

        let fiat = engine
            .mark_fiat_sent(
                &created.id,
                FiatSentRequest {
                    fiat_reference: "BCA-998811".into(),
                },
            )
            .await
            .expect("fiat sent");
        assert_eq!(fiat.status, TradeStatus::FiatMarkedSent);

        let settled = engine
            .release_trade(&created.id, ReleaseTradeRequest { preimage: preimage.clone() })
            .await
            .expect("release");
        assert_eq!(settled.status, TradeStatus::Settled);
        assert_eq!(settled.preimage.as_deref(), Some(preimage.as_str()));
        assert_eq!(settled.settle_latency_ms, Some(3));
    }

    #[tokio::test]
    async fn cash_in_full_lifecycle_succeeds() {
        let (_db, engine, _gw) = setup_engine().await;
        let (preimage, payment_hash) = sample_preimage_and_hash();

        let created = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashIn,
                corridor: CorridorCode::NGN,
                asset: AssetSymbol::CKB,
                amount_units: "500000000".into(),
                display_amount: "5".into(),
                fiat_amount: "8500".into(),
                agent_id: AgentId::Lagos,
                payment_hash: None,
                allow_mpp: false,
                allow_trampoline: false,
                preimage: None,
            })
            .await
            .expect("create CASH_IN");

        assert_eq!(created.status, TradeStatus::Created);
        assert!(created.payment_hash.is_none());
        assert!(created.invoice_address.is_none());

        let accepted = engine
            .accept_trade(&created.id, AcceptTradeRequest { payment_hash })
            .await
            .expect("accept CASH_IN");
        assert_eq!(accepted.status, TradeStatus::InvoiceIssued);
        assert!(accepted.invoice_address.is_some());

        let locked = engine.lock_trade(&created.id).await.expect("lock CASH_IN");
        assert_eq!(locked.status, TradeStatus::LockedInFlight);

        let fiat = engine
            .mark_fiat_sent(
                &created.id,
                FiatSentRequest {
                    fiat_reference: "OPAY-7712".into(),
                },
            )
            .await
            .expect("fiat sent");
        assert_eq!(fiat.status, TradeStatus::FiatMarkedSent);

        let settled = engine
            .release_trade(&created.id, ReleaseTradeRequest { preimage })
            .await
            .expect("release CASH_IN");
        assert_eq!(settled.status, TradeStatus::Settled);
    }

    #[tokio::test]
    async fn rejects_premature_preimage_on_create() {
        let (_db, engine, _gw) = setup_engine().await;
        let (preimage, payment_hash) = sample_preimage_and_hash();

        let err = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashOut,
                corridor: CorridorCode::PHP,
                asset: AssetSymbol::CKB,
                amount_units: "100000000".into(),
                display_amount: "1".into(),
                fiat_amount: "58".into(),
                agent_id: AgentId::Jakarta,
                payment_hash: Some(payment_hash),
                allow_mpp: false,
                allow_trampoline: false,
                preimage: Some(preimage),
            })
            .await
            .expect_err("must reject premature preimage");

        assert!(matches!(err, StateMachineError::PrematurePreimage));
    }

    #[tokio::test]
    async fn rejects_wrong_preimage_hash_mismatch_without_settling() {
        let (_db, engine, gw) = setup_engine().await;
        let (_preimage, payment_hash) = sample_preimage_and_hash();

        let created = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashOut,
                corridor: CorridorCode::IDR,
                asset: AssetSymbol::CKB,
                amount_units: "100000000".into(),
                display_amount: "1".into(),
                fiat_amount: "16000".into(),
                agent_id: AgentId::Jakarta,
                payment_hash: Some(payment_hash),
                allow_mpp: false,
                allow_trampoline: false,
                preimage: None,
            })
            .await
            .unwrap();
        engine.lock_trade(&created.id).await.unwrap();
        engine
            .mark_fiat_sent(
                &created.id,
                FiatSentRequest {
                    fiat_reference: "REF-1".into(),
                },
            )
            .await
            .unwrap();

        let wrong_preimage =
            "0x9999999999999999999999999999999999999999999999999999999999999999".to_string();
        let err = engine
            .release_trade(&created.id, ReleaseTradeRequest { preimage: wrong_preimage })
            .await
            .expect_err("must reject wrong preimage");

        assert!(matches!(
            err,
            StateMachineError::Preimage(PreimageError::HashMismatch)
        ));
        assert_eq!(gw.settle_calls.load(Ordering::SeqCst), 0);
        let persisted = engine.store().get_trade(&created.id).await.unwrap().unwrap();
        assert_eq!(persisted.status, TradeStatus::FiatMarkedSent);
    }

    #[tokio::test]
    async fn rejects_tampered_invoice_on_lock() {
        let (_db, engine, gw) = setup_engine().await;
        let (_preimage, payment_hash) = sample_preimage_and_hash();

        let created = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashOut,
                corridor: CorridorCode::IDR,
                asset: AssetSymbol::CKB,
                amount_units: "100000000".into(),
                display_amount: "1".into(),
                fiat_amount: "16000".into(),
                agent_id: AgentId::Jakarta,
                payment_hash: Some(payment_hash),
                allow_mpp: false,
                allow_trampoline: false,
                preimage: None,
            })
            .await
            .unwrap();

        {
            let mut st = gw.state.lock().await;
            st.tamper_amount_on_parse = Some("9999999999".into());
        }
        let err = engine
            .lock_trade(&created.id)
            .await
            .expect_err("must reject tampered amount");
        assert!(matches!(err, StateMachineError::InvoiceTampered(_)));

        {
            let mut st = gw.state.lock().await;
            st.tamper_amount_on_parse = None;
            st.tamper_payee_on_parse = Some("02evilattacker".into());
        }
        let err = engine
            .lock_trade(&created.id)
            .await
            .expect_err("must reject tampered payee");
        assert!(matches!(err, StateMachineError::InvoiceTampered(_)));

        {
            let mut st = gw.state.lock().await;
            st.tamper_payee_on_parse = None;
            st.tamper_asset_on_parse = Some(AssetSymbol::RUSD);
        }
        let err = engine
            .lock_trade(&created.id)
            .await
            .expect_err("must reject tampered asset");
        assert!(matches!(err, StateMachineError::InvoiceTampered(_)));
    }

    #[tokio::test]
    async fn sweep_expired_trades_transitions_past_ttl() {
        let db_file = NamedTempFile::new().unwrap();
        let url = format!("sqlite://{}", db_file.path().to_string_lossy());
        let store = TradeStore::connect(&url).await.unwrap();
        let gw = Arc::new(MockFiberGateway::new());
        let engine = TradeEngine::new(store, gw.clone()).with_ttl_ms(-1000);

        let (_preimage, payment_hash) = sample_preimage_and_hash();
        let _created = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashOut,
                corridor: CorridorCode::IDR,
                asset: AssetSymbol::CKB,
                amount_units: "100000000".into(),
                display_amount: "1".into(),
                fiat_amount: "16000".into(),
                agent_id: AgentId::Jakarta,
                payment_hash: Some(payment_hash),
                allow_mpp: false,
                allow_trampoline: false,
                preimage: None,
            })
            .await
            .unwrap();

        let expired = engine.sweep_expired_trades().await.unwrap();
        assert_eq!(expired.len(), 1);
        assert_eq!(expired[0].status, TradeStatus::Expired);
        assert_eq!(gw.cancel_calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn reconcile_active_trades_syncs_node_state() {
        let (_db, engine, gw) = setup_engine().await;
        let (_preimage, payment_hash) = sample_preimage_and_hash();

        let _created = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashOut,
                corridor: CorridorCode::IDR,
                asset: AssetSymbol::CKB,
                amount_units: "100000000".into(),
                display_amount: "1".into(),
                fiat_amount: "16000".into(),
                agent_id: AgentId::Jakarta,
                payment_hash: Some(payment_hash.clone()),
                allow_mpp: false,
                allow_trampoline: false,
                preimage: None,
            })
            .await
            .unwrap();

        // Simulate node having already received the HTLC before crash/restart.
        {
            let mut st = gw.state.lock().await;
            st.invoices.get_mut(&payment_hash).unwrap().1 = InvoiceGatewayStatus::Received;
        }
        let reconciled = engine.reconcile_active_trades().await.unwrap();
        assert_eq!(reconciled.len(), 1);
        assert_eq!(reconciled[0].status, TradeStatus::LockedInFlight);

        // Simulate node having settled the invoice.
        {
            let mut st = gw.state.lock().await;
            st.invoices.get_mut(&payment_hash).unwrap().1 = InvoiceGatewayStatus::Paid;
        }
        let reconciled = engine.reconcile_active_trades().await.unwrap();
        assert_eq!(reconciled.len(), 1);
        assert_eq!(reconciled[0].status, TradeStatus::Settled);
    }

    #[tokio::test]
    async fn concurrent_release_and_cancel_are_serialized() {
        let (_db, engine, gw) = setup_engine().await;
        let engine = Arc::new(engine);
        let (preimage, payment_hash) = sample_preimage_and_hash();

        let created = engine
            .create_trade(CreateTradeRequest {
                direction: TradeDirection::CashOut,
                corridor: CorridorCode::IDR,
                asset: AssetSymbol::CKB,
                amount_units: "100000000".into(),
                display_amount: "1".into(),
                fiat_amount: "16000".into(),
                agent_id: AgentId::Jakarta,
                payment_hash: Some(payment_hash),
                allow_mpp: false,
                allow_trampoline: false,
                preimage: None,
            })
            .await
            .unwrap();
        engine.lock_trade(&created.id).await.unwrap();
        engine
            .mark_fiat_sent(
                &created.id,
                FiatSentRequest {
                    fiat_reference: "REF-RACE".into(),
                },
            )
            .await
            .unwrap();

        {
            let mut st = gw.state.lock().await;
            st.settle_delay_ms = 40;
            st.cancel_delay_ms = 40;
        }

        let e1 = engine.clone();
        let e2 = engine.clone();
        let id1 = created.id.clone();
        let id2 = created.id.clone();

        let (res_release, res_cancel) = tokio::join!(
            e1.release_trade(&id1, ReleaseTradeRequest { preimage }),
            e2.cancel_trade(&id2, CancelTradeRequest { reason: Some("race".into()) })
        );

        // release_trade succeeds from FiatMarkedSent; cancel_trade is rejected from both FiatMarkedSent & Settled.
        assert!(res_release.is_ok());
        assert!(matches!(
            res_cancel,
            Err(StateMachineError::InvalidTransition { .. })
        ));
        assert_eq!(gw.settle_calls.load(Ordering::SeqCst), 1);
        assert_eq!(gw.cancel_calls.load(Ordering::SeqCst), 0);

        let final_trade = engine.store().get_trade(&created.id).await.unwrap().unwrap();
        assert_eq!(final_trade.status, TradeStatus::Settled);
    }
}
