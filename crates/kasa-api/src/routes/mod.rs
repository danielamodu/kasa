pub mod agents;
pub mod health;
pub mod metrics;
pub mod network;
pub mod session;
pub mod trades;

use crate::auth_limit::{AuthConfig, IpRateLimiter};
use crate::models::ApiErrorResponse;
use crate::node_pool::NodePool;
use crate::state_machine::{StateMachineError, TradeEngine};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<TradeEngine<NodePool>>,
    pub nodes: Arc<NodePool>,
    pub auth: Arc<AuthConfig>,
    pub limiter: Arc<IpRateLimiter>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health::get_health))
        .route("/api/session", post(session::create_session))
        .route("/api/metrics/proofs", get(metrics::get_proof_metrics))
        .route("/api/network/graph", get(network::get_network_graph))
        .route("/api/agents", get(agents::list_agents))
        .route("/api/agents/{id}/rebalance", post(agents::rebalance_agent))
        .route("/api/trades", get(trades::list_trades).post(trades::create_trade))
        .route("/api/trades/{id}", get(trades::get_trade))
        .route("/api/trades/{id}/accept", post(trades::accept_trade))
        .route("/api/trades/{id}/lock", post(trades::lock_trade))
        .route("/api/trades/{id}/fiat-sent", post(trades::mark_fiat_sent))
        .route("/api/trades/{id}/release", post(trades::release_trade))
        .route("/api/trades/{id}/cancel", post(trades::cancel_trade))
        .route(
            "/api/trades/{id}/probe-unauthorized-settle",
            post(trades::probe_unauthorized_settle),
        )
        .route("/api/trades/{id}/events", get(trades::trade_events))
        .with_state(state)
}

pub fn map_state_error(err: StateMachineError) -> Response {
    let (status, code) = match &err {
        StateMachineError::NotFound(_) => (StatusCode::NOT_FOUND, "NOT_FOUND"),
        StateMachineError::PrematurePreimage => (StatusCode::BAD_REQUEST, "PREMATURE_PREIMAGE"),
        StateMachineError::InvalidInput(_) => (StatusCode::BAD_REQUEST, "INVALID_INPUT"),
        StateMachineError::Preimage(_) => (StatusCode::BAD_REQUEST, "PREIMAGE_MISMATCH"),
        StateMachineError::InvalidTransition { .. } => (StatusCode::CONFLICT, "INVALID_TRANSITION"),
        StateMachineError::TradeExpired => (StatusCode::GONE, "TRADE_EXPIRED"),
        StateMachineError::InvoiceTampered(_) => (StatusCode::BAD_REQUEST, "INVOICE_TAMPERED"),
        StateMachineError::Gateway(_) => (StatusCode::BAD_GATEWAY, "FIBER_GATEWAY_ERROR"),
        StateMachineError::Db(_) => (StatusCode::INTERNAL_SERVER_ERROR, "DATABASE_ERROR"),
    };
    (
        status,
        Json(ApiErrorResponse {
            code: code.to_string(),
            error: err.to_string(),
        }),
    )
        .into_response()
}
