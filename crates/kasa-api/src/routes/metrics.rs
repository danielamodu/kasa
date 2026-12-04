use crate::models::{ProofMetrics, TradeStatus};
use crate::routes::AppState;
use axum::extract::State;
use axum::Json;
use std::time::{SystemTime, UNIX_EPOCH};

pub async fn get_proof_metrics(State(state): State<AppState>) -> Json<ProofMetrics> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    if let Ok(raw) = tokio::fs::read_to_string("docs/PROOF_REPORT.json").await {
        if let Ok(parsed) = serde_json::from_str::<ProofMetrics>(&raw) {
            return Json(parsed);
        }
    }

    if let Ok(settled) = state
        .engine
        .store()
        .list_trades(Some(TradeStatus::Settled), None)
        .await
    {
        if !settled.is_empty() {
            let mut locks: Vec<i64> = settled.iter().filter_map(|t| t.lock_latency_ms).collect();
            let mut settles: Vec<i64> = settled.iter().filter_map(|t| t.settle_latency_ms).collect();
            if !locks.is_empty() && !settles.is_empty() {
                locks.sort_unstable();
                settles.sort_unstable();
                let avg_lock = locks.iter().sum::<i64>() as f64 / locks.len() as f64;
                let avg_settle = settles.iter().sum::<i64>() as f64 / settles.len() as f64;
                let p95_lock = locks[(locks.len() * 95 / 100).min(locks.len() - 1)] as f64;
                let p95_settle = settles[(settles.len() * 95 / 100).min(settles.len() - 1)] as f64;

                return Json(ProofMetrics {
                    source: "live_db_settled".to_string(),
                    total_cycles: settled.len() as u32,
                    successful_cycles: settled.len() as u32,
                    avg_lock_latency_ms: (avg_lock * 10.0).round() / 10.0,
                    p95_lock_latency_ms: p95_lock,
                    avg_settle_latency_ms: (avg_settle * 10.0).round() / 10.0,
                    p95_settle_latency_ms: p95_settle,
                    adversarial_passed: 0,
                    adversarial_total: 10,
                    updated_at: now,
                });
            }
        }
    }

    // M1.3 empirical baseline before M4.1 PROOF_REPORT.json is generated.
    Json(ProofMetrics {
        source: "m1_3_baseline".to_string(),
        total_cycles: 3,
        successful_cycles: 3,
        avg_lock_latency_ms: 57.0,
        p95_lock_latency_ms: 206.0,
        avg_settle_latency_ms: 1.5,
        p95_settle_latency_ms: 2.0,
        adversarial_passed: 2,
        adversarial_total: 10,
        updated_at: now,
    })
}
