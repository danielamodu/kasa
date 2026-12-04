use axum::http::{header, Method};
use kasa_api::auth_limit::{AuthConfig, IpRateLimiter};
use kasa_api::db::TradeStore;
use kasa_api::node_pool::NodePool;
use kasa_api::routes::{build_router, AppState};
use kasa_api::state_machine::TradeEngine;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let db_path = std::env::var("KASA_DB_PATH").unwrap_or_else(|_| "kasa.db".to_string());
    let db_url = if db_path.starts_with("sqlite:") {
        db_path
    } else {
        format!("sqlite://{db_path}")
    };

    let store = TradeStore::connect(&db_url).await?;
    let nodes = Arc::new(NodePool::from_env());
    let engine = Arc::new(TradeEngine::new(store, nodes.clone()));
    let auth = Arc::new(AuthConfig::from_env());
    let limiter = Arc::new(IpRateLimiter::new(120, Duration::from_secs(60)));

    match engine.reconcile_active_trades().await {
        Ok(reconciled) => tracing::info!(count = reconciled.len(), "startup trade reconciliation complete"),
        Err(err) => tracing::warn!(error = %err, "startup trade reconciliation finished with warning"),
    }

    let sweeper_engine = engine.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(15));
        loop {
            interval.tick().await;
            if let Err(err) = sweeper_engine.sweep_expired_trades().await {
                tracing::warn!(error = %err, "expiry sweeper error");
            }
        }
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::COOKIE, header::HeaderName::from_static("x-admin-secret")]);

    let state = AppState {
        engine,
        nodes,
        auth,
        limiter,
    };

    let app = build_router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let bind_addr: SocketAddr = std::env::var("KASA_API_BIND")
        .unwrap_or_else(|_| "127.0.0.1:4000".to_string())
        .parse()?;

    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    tracing::info!("kasa-api listening on http://{bind_addr}");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
