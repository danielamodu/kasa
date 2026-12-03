# SPEC.md — Kasa: Zero-Custody Bidirectional P2P Cash-Out & Cash-In Desk on Fiber

> **Target Competition:** Show Me the Use Case: Fiber Network Product Hackathon (Dec 4 – Dec 18, 2026, 23:59 UTC) on [CKBoost](https://ckboost.netlify.app/)  
> **10-Second Pitch:** *"Binance P2P without Binance."* Bidirectional `RUSD` <-> local fiat (`IDR` / `NGN` / `PHP`) settlement in **~60ms** across competing liquidity agents with **zero custodial escrow, zero L1 block wait, and zero P2P scam risk** — powered by Nervos Fiber Network Hold Invoices.

---

## 1. Problem Statement

Across Southeast Asia (Indonesia, Philippines), Africa (Nigeria, Kenya), and Latin America, millions of freelancers, remote workers, and retail holders convert USD stablecoins into local fiat (`IDR`, `NGN`, `PHP`) — and buy stablecoins back with local cash — through P2P desks and local agents. Every existing rail forces a broken trade-off:

1. **Centralized P2P Exchanges (e.g., Binance P2P):** Require KYC, hold custodial funds, freeze accounts arbitrarily, and charge platform spreads.
2. **Direct P2P / Over-the-Counter (WhatsApp / Telegram):** Suffers from the "who sends first?" deadlock. Whichever party transfers first can be scammed immediately.
3. **Layer-1 Smart Contract Escrows:** Force users to wait for L1 block confirmations, pay L1 gas to lock and release, and leak trade activity on-chain—killing real-time over-the-counter POS UX.

**Why Fiber Network Makes This Possible:**
Nervos **Fiber Network (`fnn v0.10.1`)** combines sub-second (~60ms) off-chain payment channels, **multi-asset UDT support (`RUSD`)** (eliminating Bitcoin Lightning's BTC volatility), **native Hold Invoices** (`new_invoice` with `payment_hash` only -> `settle_invoice(payment_hash, preimage)`), **Multi-Part Payments (`allow_mpp`)**, **Trampoline Routing**, and **1-click circular channel rebalancing (`allow_self_payment`)**. Kasa turns a cryptographic HTLC Hold Invoice into a bidirectional "locked glass box" connecting customers and competing local liquidity agents in real time.

---

## 2. Target Users

1. **Stablecoin Customer (Cash-Out & Cash-In End User):**
   - Converts `RUSD` (or `CKB` fallback) to `IDR` / `NGN` / `PHP` via bank transfer or physical cash — or buys `RUSD` with cash (**Bidirectional**).
   - Sees zero blockchain jargon (`channel`, `HTLC`, `pubkey`) in the primary flow.
   - In `CASH_OUT`, holds the release `preimage` strictly in their own browser until fiat arrives; in `CASH_IN`, sends fiat and receives `RUSD` upon the Agent releasing their `preimage`.

2. **Competing Local Liquidity / Cash Agents (Supply Side — e.g., BRILink-style POS Desks):**
   - Multiple independent Fiber nodes (`agent-jakarta-fnn` primary/best-rate `IDR`/`PHP`, secondary `NGN`; `agent-lagos-fnn` primary/best-rate `NGN`, secondary `IDR`/`PHP`) both quoting all 3 corridors so every corridor has genuine multi-agent competition and automatic smart-liquidity fallback.
   - Receive cryptographic proof (`payment_hash`, `parse_invoice`-verified lock) before initiating irreversible bank transfers or handing over physical cash (and hold the `preimage` locally during `CASH_IN` until fiat clears), plus **1-click Circular Channel Rebalancing** (`allow_self_payment` + `keysend`) in their Agent Terminal.

3. **Hackathon Judge / VC Advisor (Evaluator):**
   - Evaluates the full product in <2 minutes via **Split-Screen Judge Demo Mode (`/demo`)** or tests **True Two-Device Mode** (phone + laptop camera QR handoff) backed by **3 live `fnn v0.10.1` nodes** on CKB Pudge Testnet, live `graph_channels` route visualization, JoyID/CCC on-chain wallet inspection, and an exhaustive cryptographic proof suite.

---

## 3. Core Features (Maximum-Ambition Blueprint)

### 3.1 Client-Side Preimage Custody & `parse_invoice` Bait-and-Switch Guard
- The locker's browser generates a 32-byte random secret `preimage` (`crypto.getRandomValues(new Uint8Array(32))`) and computes `payment_hash = SHA-256(preimage)` locally via WebCrypto.
- **Hard Invariant:** The server and counterparty **never** receive or store `preimage` until explicit release. `localStorage` persistence scoped by `tradeId` + 1-click **"Copy Recovery Key"** protects against accidental browser refreshes.
- **Cryptographic Invoice Guard (`parse_invoice`):** Before locking funds via `send_payment`, the payer node executes `parse_invoice(invoiceAddress)` and verifies exact `amount`, `payment_hash`, `udt_type_script`, `payee_pubkey`, and `expiry` match the quoted trade — rejecting any tampered or bait-and-switch invoice.

### 3.2 Multi-Agent Live Market & Smart Liquidity Routing
- Backed by **3 live `fnn v0.10.1` nodes** (`customer-fnn`, `agent-jakarta-fnn`, `agent-lagos-fnn`) connected across public Fiber testnet relays (`node1`, `node2`).
- Queries live `graph_nodes`, `graph_channels`, and `list_channels` to rank agents by real verifiable inbound/outbound liquidity, hop count, FX rate, and spread.
- Automatically falls back to the next liquid agent (or flags `allow_mpp` multi-part routing where supported) if the primary agent lacks capacity.

### 3.3 Bidirectional Hold-Invoice Settlement (`CASH_OUT` & `CASH_IN`)
- **Cash-Out (`RUSD/CKB -> IDR/NGN/PHP`):** Customer generates `preimage`/`payment_hash` -> Agent node issues Hold Invoice -> Customer node parses & locks HTLC (~60ms, `Received`) -> Agent marks fiat sent with ref -> Customer taps Release / shows Release QR -> Agent settles (`settle_invoice` -> `Paid` in ~60ms).
- **Cash-In (`IDR/NGN/PHP -> RUSD/CKB`):** Customer creates `CASH_IN` request -> Agent generates `preimage` & `payment_hash` in Agent browser and locks `RUSD`/`CKB` onto Customer's Hold Invoice (`parse_invoice`-verified) -> Customer sends fiat and marks fiat sent with ref -> Agent releases `preimage` (or displays Release QR for Customer to scan) -> `customer-fnn` settles (`settle_invoice` -> `Paid` in ~60ms). Naturally demonstrates bidirectional channel liquidity balance.

### 3.4 True Two-Device Camera QR Handoff + Split-Screen Judge Demo Mode
- **Split-Screen Judge Demo Mode (`/demo`):** Side-by-side Customer + Agent panes in one browser window on live testnet nodes, with an automated **Demo Liquidity Loop** (keeping customer liquidity replenished during judging week) and 1-click **Scam/Cancel Protection** scenario.
- **True Two-Device Physical Cash Mode:** The `preimage` holder (`Customer` in `CASH_OUT`, `Agent` in `CASH_IN`) displays a crisp **Release QR Code** (plus copyable recovery code); the counterparty scans it via a real **camera QR scanner** (`html5-qrcode`) or manual recovery code input to trigger `settle_invoice` in person.

### 3.5 Live Interactive Fiber Route & Liquidity Map
- Visualizes `graph_nodes` and `graph_channels` in real time, highlighting the active multi-hop HTLC path (`Customer -> Relay 1 -> Relay 2 -> Jakarta/Lagos Agent`) as a Hold Invoice transitions through `LOCKED_IN_FLIGHT` -> `SETTLED` with live channel balance deltas.

### 3.6 Advanced Fiber `v0.10.1` Primitives & Optional JoyID/CCC Wallet Integration
- **1-Click Circular Channel Rebalancing:** Agent Terminal includes a live rebalance button calling `send_payment` with `allow_self_payment: true` and `keysend: true` to shift liquidity across channels.
- **MPP & Trampoline Support:** Exposes `allow_mpp` and `allow_trampoline_routing` toggles/metadata verified in Milestone 1.
- **Cross-Chain Hub (`Cch`) Feasibility Probe:** Milestone 1 probes whether a public testnet Bitcoin Lightning <-> Fiber `Cch` endpoint is reachable; if live and verifiable, expose an optional BTC Lightning cash-out tab—**never mocked if unavailable**.
- **JoyID / CCC Wallet Panel (`@ckb-ccc/connector-react`):** Optional CKB Pudge wallet connection allowing users/judges to inspect real on-chain `CKB`/`RUSD` balances alongside off-chain Fiber channels.

### 3.7 Interactive Corridor Economics Comparator & Cryptographic Receipt
- **Economics Comparator:** Live side-by-side speed & fee comparison reading **real measured Fiber settlement latency** from `docs/PROOF_REPORT.json` via `/api/metrics/proofs` (gracefully falling back to live DB settled-trade timings / M1.3 baseline until M4.1 generates `PROOF_REPORT.json`) vs CKB/Ethereum L1 vs Custodial P2P / Wise across `IDR`, `NGN`, and `PHP`.
- **Thermal-Style Cryptographic Receipt (`/receipts/[id]`):** Independent client-side WebCrypto `SHA-256(preimage) === payment_hash` verifier, lock/settle ms timings, hop count, invoice string, and CKB Pudge Explorer links (`https://pudge.explorer.nervos.org/`) for channel funding outpoints.

### 3.8 Exhaustive Verification, Benchmark & E2E Suite
- `pnpm verify:proofs`: **25 live multi-hop Hold Invoice cycles** (min / p50 / p95 / max ms) + **10 adversarial & fault-injection tests** (wrong preimage, bait-and-switch `parse_invoice` mismatch, premature preimage, double-settle/replay, concurrent release/cancel race, unpaid cancel, held-HTLC unauthorized settle rejection, over-capacity graceful error, node restart recovery, circular rebalance).
- `pnpm test:e2e`: Automated Playwright suite verifying Customer, Agent, Split-Screen Demo, and Receipt flows end-to-end.

---

## 4. Explicit Non-Goals (Real External Limits Only)

- **No Real Fiat Banking APIs / Money Transmitter Licensing / KYC:** Fiat bank transfers and cash handoffs use corridor payout references; **only the Fiber `RUSD`/`CKB` layer is real cryptographic settlement**.
- **No Mainnet Real-Money Custody:** Strictly **CKB Pudge Testnet** (`currency: "Fibt"`).
- **No Standalone Infra/SDK Pitch:** Kasa is strictly a user-facing product per hackathon rules.
- **No Custom CKB L1 RISC-V Escrow Contracts:** Fiber Hold Invoices replace L1 escrow by design.
- **No `.vercel.app` or `.netlify.app` Hosting:** Hosted on AWS EC2 (`t3.medium`) behind Cloudflare custom domain.
- **No Pre-Dec 4 Code or Git History:** Zero code or `git init` before Dec 4, 2026.

---

## 5. Project-Wide Acceptance Criteria (Mapped to Official Judging Rubric)

| Judging Criterion | Championship Acceptance Criteria |
|---|---|
| **1. Functional Completeness** | Bidirectional (`CASH_OUT` & `CASH_IN`) trades across 2 competing agent nodes + Split-Screen Demo + Two-Device QR handoff + circular rebalance + clean abort paths all run live on CKB Pudge Testnet `fnn v0.10.1` with zero mocked RPCs. |
| **2. User Flow & Experience** | Customer completes cash-out/cash-in in 3 plain steps (*Lock -> Confirm -> Release*) with zero exposed hex/channel jargon in primary UI and sub-second SSE feedback. |
| **3. Relevance to Fiber & CKB** | Load-bearing use of Hold Invoices, `parse_invoice`, `RUSD` UDT channels, `graph_channels`/`graph_nodes`, `allow_self_payment` rebalancing, `allow_mpp`, JoyID/CCC CKB inspection, and Pudge explorer outpoints. |
| **4. Technical Soundness** | Strict client-side `preimage` custody, `parse_invoice` anti-tamper guard, SQLite transactional state machine with race-condition mutexes, rate-limited endpoints, 25-cycle benchmark + 10 adversarial proofs + Playwright E2E passing. |
| **5. User Friendliness** | Responsive mobile + desktop UI, plain-language errors, live interactive Fiber route map, camera QR + copyable recovery fallback, and <90s cold-start `/demo` walkthrough. |
| **6. Market Viability & GTM** | Competing multi-corridor FX market (`IDR`/`NGN`/`PHP`), live Corridor Economics Comparator, and concrete GTM brief targeting BRILink-style POS cash agents & diaspora corridors. |
| **7. Documentation Quality** | Judge-grade `README.md`, architecture diagram, `PROOF_REPORT.md`, `DEMO_SCRIPT.md`, clean-room setup guide, and <=2-minute demo video. |
| **8. Practical Usefulness** | Eliminates custodial P2P freezes and "who sends first" scams with empirically measured ~60ms off-chain settlement. |
| **9. Potential for Further Development** | Multi-agent topology, bidirectional rebalancing, JoyID/CCC integration, and `Cch` Bitcoin Lightning readiness provide a direct path to Q1 mainnet launch. |
