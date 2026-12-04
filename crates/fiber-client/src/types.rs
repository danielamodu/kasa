use crate::rusd::hex_to_u128;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Minimum `final_expiry_delta` accepted by `fnn v0.10.1` (`0x927c00` = 9,600,000 ms).
pub const MIN_FINAL_EXPIRY_DELTA_MS: u128 = 0x927c00;
pub const DEFAULT_FINAL_EXPIRY_DELTA_HEX: &str = "0x927c00";
pub const DEFAULT_HASH_ALGORITHM: &str = "sha256";
pub const DEFAULT_TESTNET_CURRENCY: &str = "Fibt";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Script {
    pub code_hash: String,
    pub hash_type: String,
    pub args: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInfo {
    pub pubkey: String,
    #[serde(default)]
    pub node_name: Option<String>,
    #[serde(default)]
    pub addresses: Vec<String>,
    pub channel_count: String,
    pub pending_channel_count: String,
    pub peers_count: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub chain_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectPeerParams {
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerInfo {
    pub pubkey: String,
    pub address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPeersResponse {
    pub peers: Vec<PeerInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChannelStateName {
    NegotiatingFunding,
    CollaboratingFundingTx,
    SigningCommitment,
    AwaitingTxConfirmations,
    ChannelReady,
    ShuttingDown,
    Closed,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelState {
    pub state_name: ChannelStateName,
    #[serde(default)]
    pub state_flags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelInfo {
    pub channel_id: String,
    #[serde(default)]
    pub channel_outpoint: Option<String>,
    pub pubkey: String,
    #[serde(default)]
    pub funding_udt_type_script: Option<Script>,
    #[serde(default)]
    pub is_public: bool,
    pub state: ChannelState,
    pub local_balance: String,
    pub remote_balance: String,
    #[serde(default)]
    pub offered_tlc_balance: String,
    #[serde(default)]
    pub received_tlc_balance: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub pending_tlcs: Vec<Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListChannelsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pubkey: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_closed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListChannelsResponse {
    pub channels: Vec<ChannelInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenChannelParams {
    pub pubkey: String,
    pub funding_amount: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub funding_udt_type_script: Option<Script>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shutdown_script: Option<Script>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tlc_expiry_delta: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tlc_min_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tlc_fee_proportional_millionths: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenChannelResponse {
    pub temporary_channel_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShutdownChannelParams {
    pub channel_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub close_script: Option<Script>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_rate: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GraphNodesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNodeInfo {
    pub pubkey: String,
    #[serde(default)]
    pub node_name: Option<String>,
    #[serde(default)]
    pub addresses: Vec<String>,
    pub timestamp: String,
    pub chain_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNodesResponse {
    pub nodes: Vec<GraphNodeInfo>,
    #[serde(default)]
    pub last_cursor: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GraphChannelsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphChannelInfo {
    pub channel_outpoint: String,
    pub node1: String,
    pub node2: String,
    pub capacity: String,
    pub chain_hash: String,
    #[serde(default)]
    pub udt_type_script: Option<Script>,
    pub created_timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphChannelsResponse {
    pub channels: Vec<GraphChannelInfo>,
    #[serde(default)]
    pub last_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvoiceStatus {
    Open,
    Received,
    Paid,
    Cancelled,
    Expired,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewInvoiceParams {
    pub amount: String,
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_preimage: Option<String>,
    pub hash_algorithm: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiry: Option<String>,
    pub final_expiry_delta: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udt_type_script: Option<Script>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_mpp: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_trampoline_routing: Option<bool>,
}

impl NewInvoiceParams {
    /// Creates a Hold Invoice request configured with `fnn v0.10.1` required defaults
    /// (`hash_algorithm: "sha256"` and `final_expiry_delta: "0x927c00"`).
    pub fn hold_invoice(
        amount_hex: impl Into<String>,
        currency: impl Into<String>,
        payment_hash: impl Into<String>,
    ) -> Self {
        Self {
            amount: amount_hex.into(),
            currency: currency.into(),
            description: None,
            payment_hash: Some(payment_hash.into()),
            payment_preimage: None,
            hash_algorithm: DEFAULT_HASH_ALGORITHM.to_string(),
            expiry: Some("0x258".to_string()),
            final_expiry_delta: DEFAULT_FINAL_EXPIRY_DELTA_HEX.to_string(),
            udt_type_script: None,
            allow_mpp: None,
            allow_trampoline_routing: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceData {
    pub timestamp: String,
    pub payment_hash: String,
    #[serde(default)]
    pub attrs: Vec<Value>,
    #[serde(default)]
    pub udt_type_script: Option<Script>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CkbInvoice {
    pub currency: String,
    #[serde(default)]
    pub amount: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
    pub data: InvoiceData,
    #[serde(default)]
    pub status: Option<InvoiceStatus>,
}

impl CkbInvoice {
    /// Extracts `payee_public_key` from `data.attrs` if present.
    pub fn payee_pubkey(&self) -> Option<&str> {
        for attr in &self.data.attrs {
            if let Some(pk) = attr.get("payee_public_key").and_then(Value::as_str) {
                return Some(pk);
            }
            if let Some(pk) = attr.get("payee_pubkey").and_then(Value::as_str) {
                return Some(pk);
            }
        }
        None
    }

    /// Parses the hex `amount` field into `u128` base units.
    pub fn amount_units(&self) -> Option<u128> {
        self.amount.as_deref().and_then(|a| hex_to_u128(a).ok())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewInvoiceResponse {
    pub invoice_address: String,
    pub invoice: CkbInvoice,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseInvoiceResponse {
    pub invoice: CkbInvoice,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetInvoiceResponse {
    pub invoice_address: String,
    pub invoice: CkbInvoice,
    pub status: InvoiceStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelInvoiceResponse {
    pub invoice_address: String,
    pub invoice: CkbInvoice,
    pub status: InvoiceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaymentStatus {
    Created,
    Inflight,
    Success,
    Failed,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SendPaymentParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_pubkey: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keysend: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_self_payment: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udt_type_script: Option<Script>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_fee_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl SendPaymentParams {
    pub fn for_invoice(invoice: impl Into<String>) -> Self {
        Self {
            invoice: Some(invoice.into()),
            ..Default::default()
        }
    }

    pub fn circular_rebalance(target_pubkey: impl Into<String>, amount_hex: impl Into<String>) -> Self {
        Self {
            target_pubkey: Some(target_pubkey.into()),
            amount: Some(amount_hex.into()),
            keysend: Some(true),
            allow_self_payment: Some(true),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendPaymentResponse {
    pub payment_hash: String,
    pub status: PaymentStatus,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub last_updated_at: String,
    #[serde(default)]
    pub failed_error: Option<String>,
    #[serde(default)]
    pub fee: String,
    #[serde(default)]
    pub router: Vec<Value>,
}

pub type GetPaymentResponse = SendPaymentResponse;

#[derive(Debug, Clone)]
pub struct HoldInvoiceLockParams<'a> {
    pub invoice_address: &'a str,
    pub expected_payment_hash: &'a str,
    pub expected_amount_units: u128,
    pub expected_udt_type_script: Option<&'a Script>,
    pub expected_payee_pubkey: &'a str,
    pub timeout: std::time::Duration,
}

#[derive(Debug, Clone)]
pub struct HoldInvoiceLockResult {
    pub payment_hash: String,
    pub invoice_status: InvoiceStatus,
    pub lock_latency_ms: u64,
}
