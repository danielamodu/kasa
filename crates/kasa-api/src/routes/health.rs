use crate::routes::AppState;
use axum::extract::State;
use axum::Json;
use fiber_client::rusd::hex_to_u128;
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeHealthDto {
    pub role: &'static str,
    pub online: bool,
    pub pubkey: Option<String>,
    pub channel_count: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    pub status: &'static str,
    pub nodes: Vec<NodeHealthDto>,
    pub timestamp: i64,
}

async fn check_node(role: &'static str, client: &fiber_client::FiberClient) -> NodeHealthDto {
    match client.node_info().await {
        Ok(info) => NodeHealthDto {
            role,
            online: true,
            pubkey: Some(info.pubkey),
            channel_count: hex_to_u128(&info.channel_count).unwrap_or(0) as u64,
        },
        Err(_) => NodeHealthDto {
            role,
            online: false,
            pubkey: None,
            channel_count: 0,
        },
    }
}

pub async fn get_health(State(state): State<AppState>) -> Json<HealthResponse> {
    let (cust, jkt, lag) = tokio::join!(
        check_node("customer", &state.nodes.customer),
        check_node("agent-jakarta", &state.nodes.agent_jakarta),
        check_node("agent-lagos", &state.nodes.agent_lagos),
    );
    let all_online = cust.online && jkt.online && lag.online;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    Json(HealthResponse {
        status: if all_online { "ok" } else { "degraded" },
        nodes: vec![cust, jkt, lag],
        timestamp,
    })
}
