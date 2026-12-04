use crate::auth_limit::SessionRole;
use crate::models::{AgentId, AgentListing, ApiErrorResponse, CorridorCode};
use crate::node_pool::NodePool;
use crate::routes::AppState;
use crate::state_machine::FiberNodeRole;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RebalanceRequest {
    pub amount_units: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RebalanceResponse {
    pub agent_id: AgentId,
    pub payment_hash: String,
    pub fee_units: String,
    pub amount_units: String,
}

fn deterministic_fx(agent: AgentId) -> (HashMap<CorridorCode, f64>, u32, u32) {
    let mut rates = HashMap::new();
    match agent {
        AgentId::Jakarta => {
            // Best rates on IDR & PHP; secondary on NGN
            rates.insert(CorridorCode::IDR, 16_250.0);
            rates.insert(CorridorCode::PHP, 58.4);
            rates.insert(CorridorCode::NGN, 1_565.0);
            (rates, 35, 1)
        }
        AgentId::Lagos => {
            // Best rate on NGN; secondary on IDR & PHP
            rates.insert(CorridorCode::NGN, 1_610.0);
            rates.insert(CorridorCode::IDR, 15_980.0);
            rates.insert(CorridorCode::PHP, 57.1);
            (rates, 40, 2)
        }
    }
}

pub async fn list_agents(State(state): State<AppState>) -> Json<Vec<AgentListing>> {
    let mut out = Vec::with_capacity(2);
    for (agent, display_name) in [
        (AgentId::Jakarta, "Jakarta Cash Desk (BRILink Desk)"),
        (AgentId::Lagos, "Lagos Liquidity Desk (Victoria Island)"),
    ] {
        let (fx_rates, fee_bps, route_hops) = deterministic_fx(agent);
        let supported_corridors = NodePool::supported_corridors(agent);
        match state.nodes.agent_channel_summary(agent).await {
            Ok((node_pubkey, inbound, outbound, channel_outpoints)) => {
                out.push(AgentListing {
                    id: agent,
                    display_name: display_name.to_string(),
                    supported_corridors,
                    fx_rates,
                    fee_bps,
                    node_pubkey,
                    available_inbound: inbound.to_string(),
                    available_outbound: outbound.to_string(),
                    route_hops,
                    channel_outpoints,
                    online: true,
                });
            }
            Err(_) => {
                out.push(AgentListing {
                    id: agent,
                    display_name: display_name.to_string(),
                    supported_corridors,
                    fx_rates,
                    fee_bps,
                    node_pubkey: String::new(),
                    available_inbound: "0".to_string(),
                    available_outbound: "0".to_string(),
                    route_hops,
                    channel_outpoints: Vec::new(),
                    online: false,
                });
            }
        }
    }
    Json(out)
}

pub async fn rebalance_agent(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<RebalanceRequest>,
) -> Response {
    let is_demo_session = state.auth.extract_role(&headers) == Some(SessionRole::Demo);
    if !state.auth.has_admin_secret(&headers) && !is_demo_session {
        return (
            StatusCode::UNAUTHORIZED,
            Json(ApiErrorResponse {
                code: "UNAUTHORIZED".to_string(),
                error: "ADMIN_SECRET or demo session required for circular rebalance".to_string(),
            }),
        )
            .into_response();
    }

    let Ok(agent_id) = AgentId::from_db(&id) else {
        return (
            StatusCode::NOT_FOUND,
            Json(ApiErrorResponse {
                code: "AGENT_NOT_FOUND".to_string(),
                error: format!("Unknown agent id: {id}"),
            }),
        )
            .into_response();
    };

    // Default 5 CKB (500,000,000 base units)
    let amount_units: u128 = match req.amount_units.as_deref() {
        Some(raw) => match raw.parse::<u128>() {
            Ok(v) if v > 0 => v,
            _ => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(ApiErrorResponse {
                        code: "INVALID_AMOUNT".to_string(),
                        error: "amountUnits must be a positive integer string".to_string(),
                    }),
                )
                    .into_response();
            }
        },
        None => 500_000_000,
    };

    match state
        .nodes
        .circular_rebalance(FiberNodeRole::Agent(agent_id), amount_units)
        .await
    {
        Ok((payment_hash, fee_units)) => Json(RebalanceResponse {
            agent_id,
            payment_hash,
            fee_units,
            amount_units: amount_units.to_string(),
        })
        .into_response(),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(ApiErrorResponse {
                code: "REBALANCE_FAILED".to_string(),
                error: err.to_string(),
            }),
        )
            .into_response(),
    }
}
