use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
pub enum AssetSymbol {
    RUSD,
    CKB,
}

impl AssetSymbol {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::RUSD => "RUSD",
            Self::CKB => "CKB",
        }
    }

    pub fn from_db(s: &str) -> Result<Self, String> {
        match s {
            "RUSD" => Ok(Self::RUSD),
            "CKB" => Ok(Self::CKB),
            other => Err(format!("unknown AssetSymbol: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
pub enum CorridorCode {
    IDR,
    NGN,
    PHP,
}

impl CorridorCode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::IDR => "IDR",
            Self::NGN => "NGN",
            Self::PHP => "PHP",
        }
    }

    pub fn from_db(s: &str) -> Result<Self, String> {
        match s {
            "IDR" => Ok(Self::IDR),
            "NGN" => Ok(Self::NGN),
            "PHP" => Ok(Self::PHP),
            other => Err(format!("unknown CorridorCode: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TradeDirection {
    CashOut,
    CashIn,
}

impl TradeDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CashOut => "CASH_OUT",
            Self::CashIn => "CASH_IN",
        }
    }

    pub fn from_db(s: &str) -> Result<Self, String> {
        match s {
            "CASH_OUT" => Ok(Self::CashOut),
            "CASH_IN" => Ok(Self::CashIn),
            other => Err(format!("unknown TradeDirection: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TradeStatus {
    Created,
    InvoiceIssued,
    LockedInFlight,
    FiatMarkedSent,
    Settled,
    Cancelled,
    Expired,
    Failed,
}

impl TradeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "CREATED",
            Self::InvoiceIssued => "INVOICE_ISSUED",
            Self::LockedInFlight => "LOCKED_IN_FLIGHT",
            Self::FiatMarkedSent => "FIAT_MARKED_SENT",
            Self::Settled => "SETTLED",
            Self::Cancelled => "CANCELLED",
            Self::Expired => "EXPIRED",
            Self::Failed => "FAILED",
        }
    }

    pub fn from_db(s: &str) -> Result<Self, String> {
        match s {
            "CREATED" => Ok(Self::Created),
            "INVOICE_ISSUED" => Ok(Self::InvoiceIssued),
            "LOCKED_IN_FLIGHT" => Ok(Self::LockedInFlight),
            "FIAT_MARKED_SENT" => Ok(Self::FiatMarkedSent),
            "SETTLED" => Ok(Self::Settled),
            "CANCELLED" => Ok(Self::Cancelled),
            "EXPIRED" => Ok(Self::Expired),
            "FAILED" => Ok(Self::Failed),
            other => Err(format!("unknown TradeStatus: {other}")),
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Settled | Self::Cancelled | Self::Expired | Self::Failed
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
pub enum AgentId {
    #[serde(rename = "agent-jakarta")]
    Jakarta,
    #[serde(rename = "agent-lagos")]
    Lagos,
}

impl AgentId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Jakarta => "agent-jakarta",
            Self::Lagos => "agent-lagos",
        }
    }

    pub fn from_db(s: &str) -> Result<Self, String> {
        match s {
            "agent-jakarta" => Ok(Self::Jakarta),
            "agent-lagos" => Ok(Self::Lagos),
            other => Err(format!("unknown AgentId: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct AgentListing {
    pub id: AgentId,
    pub display_name: String,
    pub supported_corridors: Vec<CorridorCode>,
    pub fx_rates: HashMap<CorridorCode, f64>,
    pub fee_bps: u32,
    pub node_pubkey: String,
    pub available_inbound: String,
    pub available_outbound: String,
    pub route_hops: u32,
    pub channel_outpoints: Vec<String>,
    pub online: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "lowercase")]
pub enum GraphNodeRole {
    Customer,
    Agent,
    Relay,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct GraphNodeDto {
    pub pubkey: String,
    pub alias: String,
    pub role: GraphNodeRole,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct GraphChannelDto {
    pub channel_outpoint: String,
    pub node1: String,
    pub node2: String,
    pub capacity_units: String,
    #[ts(optional)]
    pub local_balance: Option<String>,
    #[ts(optional)]
    pub remote_balance: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct NetworkGraphSnapshot {
    pub nodes: Vec<GraphNodeDto>,
    pub channels: Vec<GraphChannelDto>,
    #[ts(type = "number")]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct TradeRecord {
    pub id: String,
    pub direction: TradeDirection,
    pub corridor: CorridorCode,
    pub asset: AssetSymbol,
    pub amount_units: String,
    pub display_amount: String,
    pub fiat_amount: String,
    pub agent_id: AgentId,
    pub payment_hash: Option<String>,
    pub invoice_address: Option<String>,
    pub allow_mpp: bool,
    pub allow_trampoline: bool,
    pub status: TradeStatus,
    pub fiat_reference: Option<String>,
    pub preimage: Option<String>,
    #[ts(type = "number | null")]
    pub lock_latency_ms: Option<i64>,
    #[ts(type = "number | null")]
    pub settle_latency_ms: Option<i64>,
    #[ts(type = "number | null")]
    pub route_hops: Option<i64>,
    pub channel_outpoint: Option<String>,
    pub error_message: Option<String>,
    #[ts(type = "number")]
    pub expires_at: i64,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number")]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProofMetrics {
    pub source: String,
    pub total_cycles: u32,
    pub successful_cycles: u32,
    pub avg_lock_latency_ms: f64,
    pub p95_lock_latency_ms: f64,
    pub avg_settle_latency_ms: f64,
    pub p95_settle_latency_ms: f64,
    pub adversarial_passed: u32,
    pub adversarial_total: u32,
    #[ts(type = "number")]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct CreateTradeRequest {
    pub direction: TradeDirection,
    pub corridor: CorridorCode,
    pub asset: AssetSymbol,
    pub amount_units: String,
    pub display_amount: String,
    pub fiat_amount: String,
    pub agent_id: AgentId,
    #[serde(default)]
    pub payment_hash: Option<String>,
    #[serde(default)]
    pub allow_mpp: bool,
    #[serde(default)]
    pub allow_trampoline: bool,
    /// Must always be None on creation; rejected if provided.
    #[serde(default)]
    #[ts(optional)]
    pub preimage: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct AcceptTradeRequest {
    pub payment_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct FiatSentRequest {
    pub fiat_reference: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTradeRequest {
    pub preimage: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct CancelTradeRequest {
    #[serde(default)]
    #[ts(optional)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProbeUnauthorizedSettleResponse {
    pub rejected: bool,
    pub error: String,
    #[ts(type = "number")]
    pub latency_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct TradeEvent {
    pub event_type: String,
    pub trade: TradeRecord,
    #[ts(type = "number")]
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../apps/web/src/lib/api-types.generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorResponse {
    pub code: String,
    pub error: String,
}
