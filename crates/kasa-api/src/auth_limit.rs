use crate::models::{ApiErrorResponse, AssetSymbol};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

/// Public testnet demo caps: 25 RUSD or 50 CKB (both 8 decimals = 10^8 units).
pub const MAX_DEMO_RUSD_UNITS: u128 = 25 * 100_000_000;
pub const MAX_DEMO_CKB_UNITS: u128 = 50 * 100_000_000;
pub const SESSION_COOKIE_NAME: &str = "kasa_session";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionRole {
    Customer,
    Agent,
    Demo,
}

impl SessionRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Agent => "agent",
            Self::Demo => "demo",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "customer" => Some(Self::Customer),
            "agent" => Some(Self::Agent),
            "demo" => Some(Self::Demo),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub session_secret: String,
    pub admin_secret: String,
    pub secure_cookies: bool,
}

impl AuthConfig {
    pub fn from_env() -> Self {
        Self {
            session_secret: std::env::var("SESSION_SECRET")
                .unwrap_or_else(|_| "kasa-local-dev-session-secret-change-in-prod".to_string()),
            admin_secret: std::env::var("ADMIN_SECRET")
                .unwrap_or_else(|_| "kasa-local-dev-admin-secret".to_string()),
            secure_cookies: std::env::var("COOKIE_SECURE")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
        }
    }

    pub fn sign_session_cookie(&self, role: SessionRole) -> String {
        let exp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            + 86_400;
        let payload = format!("{}.{}", role.as_str(), exp);
        let sig = self.hmac_hex(&payload);
        format!("{payload}.{sig}")
    }

    pub fn verify_session_token(&self, token: &str) -> Option<SessionRole> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return None;
        }
        let role = SessionRole::parse(parts[0])?;
        let exp: u64 = parts[1].parse().ok()?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        if exp < now {
            return None;
        }
        let payload = format!("{}.{}", parts[0], parts[1]);
        let expected = self.hmac_hex(&payload);
        if constant_time_eq(parts[2].as_bytes(), expected.as_bytes()) {
            Some(role)
        } else {
            None
        }
    }

    pub fn extract_role(&self, headers: &HeaderMap) -> Option<SessionRole> {
        let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;
        for part in cookie_header.split(';') {
            let trimmed = part.trim();
            if let Some(val) = trimmed.strip_prefix(&format!("{SESSION_COOKIE_NAME}=")) {
                if let Some(role) = self.verify_session_token(val) {
                    return Some(role);
                }
            }
        }
        None
    }

    pub fn has_admin_secret(&self, headers: &HeaderMap) -> bool {
        headers
            .get("x-admin-secret")
            .and_then(|v| v.to_str().ok())
            .map(|s| constant_time_eq(s.as_bytes(), self.admin_secret.as_bytes()))
            .unwrap_or(false)
    }

    fn hmac_hex(&self, payload: &str) -> String {
        let mut mac =
            HmacSha256::new_from_slice(self.session_secret.as_bytes()).expect("hmac key valid");
        mac.update(payload.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn enforce_trade_cap(asset: AssetSymbol, amount_units: &str) -> Result<u128, (StatusCode, Json<ApiErrorResponse>)> {
    let units: u128 = amount_units.parse().map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiErrorResponse {
                code: "INVALID_AMOUNT".to_string(),
                error: "amountUnits must be a positive integer string".to_string(),
            }),
        )
    })?;

    if units == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiErrorResponse {
                code: "INVALID_AMOUNT".to_string(),
                error: "amountUnits must be greater than zero".to_string(),
            }),
        ));
    }

    let cap = match asset {
        AssetSymbol::RUSD => MAX_DEMO_RUSD_UNITS,
        AssetSymbol::CKB => MAX_DEMO_CKB_UNITS,
    };

    if units > cap {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiErrorResponse {
                code: "TRADE_CAP_EXCEEDED".to_string(),
                error: format!(
                    "Demo cap exceeded for {}: max {} base units",
                    asset.as_str(),
                    cap
                ),
            }),
        ));
    }

    Ok(units)
}

pub struct IpRateLimiter {
    window: Duration,
    max_requests: usize,
    hits: Mutex<HashMap<IpAddr, VecDeque<Instant>>>,
}

impl IpRateLimiter {
    pub fn new(max_requests: usize, window: Duration) -> Self {
        Self {
            window,
            max_requests,
            hits: Mutex::new(HashMap::new()),
        }
    }

    pub fn check(&self, ip: IpAddr) -> Result<(), Response> {
        let now = Instant::now();
        let mut guard = self.hits.lock().expect("rate limiter mutex poisoned");
        let queue = guard.entry(ip).or_default();
        while let Some(&front) = queue.front() {
            if now.duration_since(front) > self.window {
                queue.pop_front();
            } else {
                break;
            }
        }
        if queue.len() >= self.max_requests {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                Json(ApiErrorResponse {
                    code: "RATE_LIMITED".to_string(),
                    error: "Too many requests; please wait a moment and try again.".to_string(),
                }),
            )
                .into_response());
        }
        queue.push_back(now);
        Ok(())
    }
}

pub fn client_ip_from_headers(headers: &HeaderMap, fallback: IpAddr) -> IpAddr {
    if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
        if let Some(first) = xff.split(',').next() {
            if let Ok(ip) = first.trim().parse::<IpAddr>() {
                return ip;
            }
        }
    }
    fallback
}
