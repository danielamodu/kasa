use crate::auth_limit::{client_ip_from_headers, enforce_trade_cap, SessionRole};
use crate::models::{
    AcceptTradeRequest, AgentId, ApiErrorResponse, CancelTradeRequest, CreateTradeRequest,
    FiatSentRequest, ProbeUnauthorizedSettleResponse, ReleaseTradeRequest, TradeDirection,
    TradeEvent, TradeStatus,
};
use crate::routes::{map_state_error, AppState};
use crate::state_machine::TradeEngine;
use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_core::Stream;
use rand::RngCore;
use serde::Deserialize;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTradesQuery {
    pub status: Option<String>,
    pub agent_id: Option<String>,
}

pub async fn list_trades(
    State(state): State<AppState>,
    Query(query): Query<ListTradesQuery>,
) -> Response {
    let status = match query.status.as_deref() {
        Some(s) if !s.is_empty() => match TradeStatus::from_db(s) {
            Ok(parsed) => Some(parsed),
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(ApiErrorResponse {
                        code: "INVALID_STATUS".to_string(),
                        error: e,
                    }),
                )
                    .into_response();
            }
        },
        _ => None,
    };

    let agent_id = match query.agent_id.as_deref() {
        Some(a) if !a.is_empty() => match AgentId::from_db(a) {
            Ok(parsed) => Some(parsed),
            Err(e) => {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(ApiErrorResponse {
                        code: "INVALID_AGENT_ID".to_string(),
                        error: e,
                    }),
                )
                    .into_response();
            }
        },
        _ => None,
    };

    match state.engine.store().list_trades(status, agent_id).await {
        Ok(trades) => Json(trades).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiErrorResponse {
                code: "DATABASE_ERROR".to_string(),
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

pub async fn get_trade(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.engine.get_trade(&id).await {
        Ok(trade) => Json(trade).into_response(),
        Err(e) => map_state_error(e),
    }
}

pub async fn create_trade(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(req): Json<CreateTradeRequest>,
) -> Response {
    let ip = client_ip_from_headers(&headers, addr.ip());
    if let Err(resp) = state.limiter.check(ip) {
        return resp;
    }

    if let Err(err_resp) = enforce_trade_cap(req.asset, &req.amount_units) {
        return err_resp.into_response();
    }

    match state.engine.create_trade(req).await {
        Ok(trade) => (StatusCode::CREATED, Json(trade)).into_response(),
        Err(e) => map_state_error(e),
    }
}

pub async fn accept_trade(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<AcceptTradeRequest>,
) -> Response {
    match state.engine.accept_trade(&id, req).await {
        Ok(trade) => Json(trade).into_response(),
        Err(e) => map_state_error(e),
    }
}

pub async fn lock_trade(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    match state.engine.lock_trade(&id).await {
        Ok(trade) => Json(trade).into_response(),
        Err(e) => map_state_error(e),
    }
}

pub async fn mark_fiat_sent(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(req): Json<FiatSentRequest>,
) -> Response {
    let trade = match state.engine.get_trade(&id).await {
        Ok(t) => t,
        Err(e) => return map_state_error(e),
    };

    let role = state.auth.extract_role(&headers);
    let authorized = match (trade.direction, role) {
        (_, Some(SessionRole::Demo)) => true,
        (TradeDirection::CashOut, Some(SessionRole::Agent)) => true,
        (TradeDirection::CashIn, Some(SessionRole::Customer)) => true,
        _ => state.auth.has_admin_secret(&headers),
    };

    if !authorized {
        return (
            StatusCode::FORBIDDEN,
            Json(ApiErrorResponse {
                code: "ROLE_MISMATCH".to_string(),
                error: "Active counterparty or demo session cookie required for fiat-sent"
                    .to_string(),
            }),
        )
            .into_response();
    }

    match state.engine.mark_fiat_sent(&id, req).await {
        Ok(updated) => Json(updated).into_response(),
        Err(e) => map_state_error(e),
    }
}

pub async fn release_trade(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ReleaseTradeRequest>,
) -> Response {
    match state.engine.release_trade(&id, req).await {
        Ok(trade) => Json(trade).into_response(),
        Err(e) => map_state_error(e),
    }
}

pub async fn cancel_trade(
    State(state): State<AppState>,
    Path(id): Path<String>,
    req: Option<Json<CancelTradeRequest>>,
) -> Response {
    let payload = req.map(|Json(v)| v).unwrap_or(CancelTradeRequest { reason: None });
    match state.engine.cancel_trade(&id, payload).await {
        Ok(trade) => Json(trade).into_response(),
        Err(e) => map_state_error(e),
    }
}

pub async fn probe_unauthorized_settle(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let is_demo = state.auth.extract_role(&headers) == Some(SessionRole::Demo);
    if !is_demo && !state.auth.has_admin_secret(&headers) {
        return (
            StatusCode::FORBIDDEN,
            Json(ApiErrorResponse {
                code: "DEMO_SESSION_REQUIRED".to_string(),
                error: "Demo session required to run unauthorized settle probe".to_string(),
            }),
        )
            .into_response();
    }

    let trade = match state.engine.get_trade(&id).await {
        Ok(t) => t,
        Err(e) => return map_state_error(e),
    };

    let Some(payment_hash) = trade.payment_hash.as_deref() else {
        return (
            StatusCode::CONFLICT,
            Json(ApiErrorResponse {
                code: "NO_PAYMENT_HASH".to_string(),
                error: "Trade has no paymentHash yet".to_string(),
            }),
        )
            .into_response();
    };

    if trade.status != TradeStatus::LockedInFlight && trade.status != TradeStatus::FiatMarkedSent {
        return (
            StatusCode::CONFLICT,
            Json(ApiErrorResponse {
                code: "NOT_IN_FLIGHT".to_string(),
                error: "Trade must be LOCKED_IN_FLIGHT or FIAT_MARKED_SENT to probe settle rejection"
                    .to_string(),
            }),
        )
            .into_response();
    }

    let mut wrong = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut wrong);
    let wrong_hex = format!("0x{}", hex::encode(wrong));

    let (_payer, receiver) = TradeEngine::<crate::node_pool::NodePool>::trade_nodes(
        trade.direction,
        trade.agent_id,
    );

    let start = Instant::now();
    match state
        .nodes
        .probe_unauthorized_settle(receiver, payment_hash, &wrong_hex)
        .await
    {
        Err(err) => Json(ProbeUnauthorizedSettleResponse {
            rejected: true,
            error: err.to_string(),
            latency_ms: start.elapsed().as_millis() as i64,
        })
        .into_response(),
        Ok(()) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiErrorResponse {
                code: "UNEXPECTED_SETTLE".to_string(),
                error: "fnn unexpectedly accepted wrong preimage".to_string(),
            }),
        )
            .into_response(),
    }
}

pub async fn trade_events(State(state): State<AppState>, Path(id): Path<String>) -> Response {
    let initial_trade = match state.engine.get_trade(&id).await {
        Ok(t) => t,
        Err(e) => return map_state_error(e),
    };

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    let initial_event = TradeEvent {
        event_type: "snapshot".to_string(),
        trade: initial_trade,
        timestamp: now,
    };

    let rx = state.engine.subscribe();
    let trade_id = id.clone();

    let live_stream = BroadcastStream::new(rx).filter_map(move |item| match item {
        Ok(ev) if ev.trade.id == trade_id => {
            let payload = serde_json::to_string(&ev).unwrap_or_default();
            Some(Ok::<Event, Infallible>(Event::default().event("trade").data(payload)))
        }
        _ => None,
    });

    let init_payload = serde_json::to_string(&initial_event).unwrap_or_default();
    let init_stream = tokio_stream::once(Ok::<Event, Infallible>(
        Event::default().event("trade").data(init_payload),
    ));

    let combined: std::pin::Pin<Box<dyn Stream<Item = Result<Event, Infallible>> + Send>> =
        Box::pin(init_stream.chain(live_stream));

    let sse = Sse::new(combined).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keepalive"),
    );

    let mut response = sse.into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache, no-transform"),
    );
    headers.insert("X-Accel-Buffering", HeaderValue::from_static("no"));
    response
}
