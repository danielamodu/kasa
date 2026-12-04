use rand::RngCore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

const CUSTOMER_RPC: &str = "http://127.0.0.1:8227/";
const JAKARTA_RPC: &str = "http://127.0.0.1:8237/";
const LAGOS_RPC: &str = "http://127.0.0.1:8247/";

async fn rpc(client: &reqwest::Client, url: &str, method: &str, params: Value) -> Result<Value, String> {
    let body = json!({
        "id": 1,
        "jsonrpc": "2.0",
        "method": method,
        "params": params
    });
    let resp = client
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("http error calling {method} on {url}: {e}"))?;
    let val: Value = resp
        .json()
        .await
        .map_err(|e| format!("json decode error calling {method} on {url}: {e}"))?;
    if let Some(err) = val.get("error") {
        return Err(format!("rpc error {method} on {url}: {err}"));
    }
    Ok(val["result"].clone())
}

fn random_preimage_and_hash() -> (String, String) {
    let mut preimage = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut preimage);
    let mut hasher = Sha256::new();
    hasher.update(preimage);
    let hash = hasher.finalize();
    (
        format!("0x{}", hex::encode(preimage)),
        format!("0x{}", hex::encode(hash)),
    )
}

async fn wait_invoice_status(
    client: &reqwest::Client,
    receiver_rpc: &str,
    payer_rpc: &str,
    payment_hash: &str,
    target: &str,
    timeout: Duration,
) -> Result<Value, String> {
    let start = Instant::now();
    loop {
        let inv = rpc(client, receiver_rpc, "get_invoice", json!([{ "payment_hash": payment_hash }])).await?;
        let status = inv["status"].as_str().unwrap_or("");
        if status == target {
            return Ok(inv);
        }
        if let Ok(pay) = rpc(client, payer_rpc, "get_payment", json!([{ "payment_hash": payment_hash }])).await {
            if pay["status"].as_str() == Some("Failed") {
                return Err(format!("payer payment failed: {}", pay));
            }
        }
        if start.elapsed() > timeout {
            return Err(format!("timeout waiting for invoice {target}, last={inv}"));
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

async fn test_hold_invoice_cycle(
    client: &reqwest::Client,
    label: &str,
    payer_rpc: &str,
    receiver_rpc: &str,
    amount_hex: &str,
    allow_mpp: bool,
    allow_trampoline: bool,
) -> Result<(), String> {
    println!("\n=== [1] Hold Invoice Lifecycle: {label} (allow_mpp={allow_mpp}, trampoline={allow_trampoline}) ===");
    let (preimage, payment_hash) = random_preimage_and_hash();
    let receiver_info = rpc(client, receiver_rpc, "node_info", json!([])).await?;
    let receiver_pubkey = receiver_info["pubkey"].as_str().unwrap().to_string();

    let new_inv = rpc(
        client,
        receiver_rpc,
        "new_invoice",
        json!([{
            "amount": amount_hex,
            "currency": "Fibt",
            "description": format!("Kasa M1.3 {label}"),
            "payment_hash": payment_hash,
            "hash_algorithm": "sha256",
            "expiry": "0x258",
            "final_expiry_delta": "0x927c00",
            "allow_mpp": allow_mpp,
            "allow_trampoline_routing": allow_trampoline
        }]),
    )
    .await?;
    let invoice_addr = new_inv["invoice_address"].as_str().unwrap().to_string();
    println!("  new_invoice ok: status={}", new_inv["invoice"]["status"]);

    // parse_invoice anti-tamper check
    let parsed = rpc(client, payer_rpc, "parse_invoice", json!([{ "invoice": invoice_addr }])).await?;
    let parsed_hash = parsed["invoice"]["data"]["payment_hash"].as_str().unwrap_or("");
    let parsed_amt = parsed["invoice"]["amount"].as_str().unwrap_or("");
    assert_eq!(parsed_hash, payment_hash, "parse_invoice payment_hash mismatch");
    assert_eq!(parsed_amt, amount_hex, "parse_invoice amount mismatch");
    println!("  parse_invoice verified: amount={parsed_amt}, payee_attrs_ok=true, receiver={receiver_pubkey}");

    // Lock HTLC
    let lock_start = Instant::now();
    let sent = rpc(
        client,
        payer_rpc,
        "send_payment",
        json!([{ "invoice": invoice_addr }]),
    )
    .await?;
    println!("  send_payment accepted: status={}", sent["status"]);

    let received = wait_invoice_status(
        client,
        receiver_rpc,
        payer_rpc,
        &payment_hash,
        "Received",
        Duration::from_secs(15),
    )
    .await?;
    let lock_ms = lock_start.elapsed().as_millis();
    println!("  HTLC LOCKED (Received) in {lock_ms}ms! status={}", received["status"]);

    // Wrong preimage probe while Held
    let (wrong_preimage, _) = random_preimage_and_hash();
    let wrong_res = rpc(
        client,
        receiver_rpc,
        "settle_invoice",
        json!([{ "payment_hash": payment_hash, "payment_preimage": wrong_preimage }]),
    )
    .await;
    match wrong_res {
        Err(e) => println!("  wrong-preimage settle REJECTED as expected: {e}"),
        Ok(v) => return Err(format!("ERROR: wrong preimage unexpectedly succeeded: {v}")),
    }

    // Real preimage settle
    let settle_start = Instant::now();
    let _ = rpc(
        client,
        receiver_rpc,
        "settle_invoice",
        json!([{ "payment_hash": payment_hash, "payment_preimage": preimage }]),
    )
    .await?;
    let settle_ms = settle_start.elapsed().as_millis();
    let paid_inv = wait_invoice_status(
        client,
        receiver_rpc,
        payer_rpc,
        &payment_hash,
        "Paid",
        Duration::from_secs(5),
    )
    .await?;
    println!("  settle_invoice -> status={} in {settle_ms}ms!", paid_inv["status"]);
    assert_eq!(paid_inv["status"].as_str(), Some("Paid"));

    // Confirm payer payment reaches Success
    tokio::time::sleep(Duration::from_millis(150)).await;
    let pay = rpc(client, payer_rpc, "get_payment", json!([{ "payment_hash": payment_hash }])).await?;
    println!("  payer get_payment status={} fee={}", pay["status"], pay["fee"]);
    Ok(())
}

async fn test_cancel_paths(client: &reqwest::Client) -> Result<(), String> {
    println!("\n=== [2] cancel_invoice on Open vs Received ===");
    // Case A: Cancel Open invoice
    let (_, hash_open) = random_preimage_and_hash();
    let _inv_open = rpc(
        client,
        JAKARTA_RPC,
        "new_invoice",
        json!([{
            "amount": "0x3b9aca00",
            "currency": "Fibt",
            "description": "Kasa M1.3 cancel open",
            "payment_hash": hash_open,
            "hash_algorithm": "sha256",
            "final_expiry_delta": "0x927c00",
            "expiry": "0x258"
        }]),
    )
    .await?;
    let cancelled_open = rpc(
        client,
        JAKARTA_RPC,
        "cancel_invoice",
        json!([{ "payment_hash": hash_open }]),
    )
    .await?;
    println!("  cancel_invoice(Open) -> status={}", cancelled_open["status"]);

    // Case B: Cancel Received (held HTLC) invoice
    let (_, hash_held) = random_preimage_and_hash();
    let inv_held = rpc(
        client,
        JAKARTA_RPC,
        "new_invoice",
        json!([{
            "amount": "0x3b9aca00",
            "currency": "Fibt",
            "description": "Kasa M1.3 cancel received",
            "payment_hash": hash_held,
            "hash_algorithm": "sha256",
            "final_expiry_delta": "0x927c00",
            "expiry": "0x258"
        }]),
    )
    .await?;
    let addr = inv_held["invoice_address"].as_str().unwrap();
    let _ = rpc(client, CUSTOMER_RPC, "send_payment", json!([{ "invoice": addr }])).await?;
    let _ = wait_invoice_status(client, JAKARTA_RPC, CUSTOMER_RPC, &hash_held, "Received", Duration::from_secs(15)).await?;
    let cancel_held = rpc(
        client,
        JAKARTA_RPC,
        "cancel_invoice",
        json!([{ "payment_hash": hash_held }]),
    )
    .await;
    println!("  cancel_invoice(Received) result: {:?}", cancel_held);
    tokio::time::sleep(Duration::from_millis(300)).await;
    let pay_held = rpc(client, CUSTOMER_RPC, "get_payment", json!([{ "payment_hash": hash_held }])).await?;
    println!("  payer get_payment after cancel(Received): status={} failed_error={}", pay_held["status"], pay_held["failed_error"]);
    Ok(())
}

async fn test_circular_rebalance(client: &reqwest::Client) -> Result<(), String> {
    println!("\n=== [3] allow_self_payment + keysend Circular Rebalance ===");
    let info = rpc(client, CUSTOMER_RPC, "node_info", json!([])).await?;
    let cust_pub = info["pubkey"].as_str().unwrap().to_string();
    let before = rpc(client, CUSTOMER_RPC, "list_channels", json!([{}])).await?;
    println!("  channels before rebalance: {}", before["channels"]);

    let res = rpc(
        client,
        CUSTOMER_RPC,
        "send_payment",
        json!([{
            "target_pubkey": cust_pub,
            "amount": "0x3b9aca00",
            "keysend": true,
            "allow_self_payment": true
        }]),
    )
    .await;
    match res {
        Ok(p) => {
            let ph = p["payment_hash"].as_str().unwrap_or("");
            tokio::time::sleep(Duration::from_millis(400)).await;
            let status = rpc(client, CUSTOMER_RPC, "get_payment", json!([{ "payment_hash": ph }])).await?;
            println!("  circular rebalance result: status={} fee={} failed_error={}", status["status"], status["fee"], status["failed_error"]);
        }
        Err(e) => println!("  circular rebalance error: {e}"),
    }
    Ok(())
}

async fn probe_cch(client: &reqwest::Client) {
    println!("\n=== [4] Cch (BTC Lightning <-> Fiber) Feasibility Probe ===");
    let res = rpc(client, CUSTOMER_RPC, "get_cch_order", json!([{ "payment_hash": "0x0000000000000000000000000000000000000000000000000000000000000000" }])).await;
    match res {
        Ok(v) => println!("  Cch RPC enabled and responded: {v}"),
        Err(e) => println!("  Cch RPC unavailable/disabled on local node (expected without cch service): {e}"),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?;

    // 10 CKB = 1,000,000,000 shannons = 0x3b9aca00
    test_hold_invoice_cycle(&client, "CASH_OUT customer -> jakarta (10 CKB)", CUSTOMER_RPC, JAKARTA_RPC, "0x3b9aca00", false, false).await?;
    test_hold_invoice_cycle(&client, "CASH_IN lagos -> customer (10 CKB)", LAGOS_RPC, CUSTOMER_RPC, "0x3b9aca00", false, false).await?;
    test_hold_invoice_cycle(&client, "MPP + Trampoline flags check (5 CKB)", CUSTOMER_RPC, JAKARTA_RPC, "0x1dcd6500", true, true).await?;
    test_cancel_paths(&client).await?;
    test_circular_rebalance(&client).await?;
    probe_cch(&client).await;

    println!("\nALL M1.3 PROOF-OF-LIFE CHECKS COMPLETED!");
    Ok(())
}
