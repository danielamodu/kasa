use crate::auth_limit::{SessionRole, SESSION_COOKIE_NAME};
use crate::models::ApiErrorResponse;
use crate::routes::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRequest {
    pub role: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionResponse {
    pub role: String,
    pub authenticated: bool,
}

pub async fn create_session(
    State(state): State<AppState>,
    Json(req): Json<SessionRequest>,
) -> Response {
    let Some(role) = SessionRole::parse(&req.role) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiErrorResponse {
                code: "INVALID_ROLE".to_string(),
                error: "role must be customer, agent, or demo".to_string(),
            }),
        )
            .into_response();
    };

    let token = state.auth.sign_session_cookie(role);
    let secure_flag = if state.auth.secure_cookies {
        "; Secure"
    } else {
        ""
    };
    let cookie = format!(
        "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=86400{secure_flag}"
    );

    let mut headers = HeaderMap::new();
    if let Ok(val) = HeaderValue::from_str(&cookie) {
        headers.insert(header::SET_COOKIE, val);
    }

    (
        StatusCode::OK,
        headers,
        Json(SessionResponse {
            role: role.as_str().to_string(),
            authenticated: true,
        }),
    )
        .into_response()
}
