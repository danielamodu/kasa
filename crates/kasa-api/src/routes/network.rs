use crate::models::ApiErrorResponse;
use crate::routes::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

pub async fn get_network_graph(State(state): State<AppState>) -> Response {
    match state.nodes.network_graph().await {
        Ok(snapshot) => Json(snapshot).into_response(),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(ApiErrorResponse {
                code: "GRAPH_UNAVAILABLE".to_string(),
                error: err.to_string(),
            }),
        )
            .into_response(),
    }
}
