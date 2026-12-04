# TASKS.md — Ordered Championship Build Checklist (Dec 3 – Dec 18, 2026)

> **Rule Reminder:** Zero application code or git commits before **Dec 4, 2026**. Parallelizable tracks are tagged (`[Parallel-A]`, `[Parallel-B]`) and isolated by disjoint `Files touched` so multiple subagents can execute simultaneously without merge conflicts. Every parallel batch ends with an explicit **Integration Gate** (`M2.I`, `M3.I1`, `M3.I2`, `M4.I`). Tick `[x]` only after running the **Verification** step.

## Batch & Parallelism Overview

| Phase / Batch | Tasks | Execution Mode | Integration Gate |
|---|---|---|---|
| **Milestone 0 (Prep & Repo)** | `M0.1` -> `M0.2` -> `M0.3` | Sequential | — |
| **Milestone 1 (3-Node Fiber Bring-Up)** | `M1.1` -> `M1.2` -> `M1.3` | Sequential *(stateful chain/node setup)* | — |
| **Parallel Batch 1 (Core Rust Crates)** | `M2.1` `[Parallel-A]` \|\| `M2.2` `[Parallel-B]` | Parallel *(disjoint crates)* | **`M2.I`** -> then `M2.3` (Sequential) |
| **Parallel Batch 2 (Customer & Agent UIs)** | `M3.1` `[Parallel-A]` \|\| `M3.2` `[Parallel-B]` | Parallel *(disjoint routes/components)* | **`M3.I1`** |
| **Parallel Batch 3 (Demo & Receipt UIs)** | `M3.3` `[Parallel-A]` \|\| `M3.4` `[Parallel-B]` | Parallel *(disjoint routes/components)* | **`M3.I2`** |
| **Parallel Batch 4 (Proof & E2E Authoring)** | `M4.1` `[Parallel-A]` \|\| `M4.2` `[Parallel-B]` | Parallel to author; **run live sequentially** | **`M4.I`** |
| **Milestone 5 (EC2 Prod & Submit)** | `M5.1` -> `M5.2` -> `M5.3` | Sequential | — |

---

## Milestone 0: Pre-Kickoff & Environment Readiness (Dec 3–4)

- [ ] **M0.1 — Register on CKBoost, Secure Custom Domain & Provision EC2 `t3.medium`** *(Human / Prep — Dec 3)*
  - **Depends on:** None
  - **Parallel safety:** Sequential (human prep on Dec 3; independent of local repo)
  - **Files touched:** None (external: CKBoost, Cloudflare DNS, AWS EC2)
  - **What to do:** Register solo participant profile on [CKBoost](https://ckboost.netlify.app/), point a custom domain (e.g., `usekasa.xyz`) to Cloudflare DNS, and launch an AWS EC2 `t3.medium` (4GB RAM, Ubuntu 24.04, 30GB gp3 EBS, Elastic IP; security group opening `22`, `80`, `443`, and Fiber P2P `8228`, `8238`, `8248` TCP — keep API port `4000` and RPC ports `8227`/`8237`/`8247` closed externally).
  - **Done when:** CKBoost registration confirmed, custom domain resolves in Cloudflare, and SSH access to EC2 verified.
  - **Verification:** Open CKBoost campaign dashboard showing registered status, run `nslookup <your-domain>`, and `ssh ubuntu@<ec2-eip> "free -m && df -h"`.

- [x] **M0.2 — Rename `qday` -> `kasa` & Initialize Fresh Hackathon Repo** *(Dec 4)*
  - **Depends on:** `M0.1` *(optional — only Dec 4 00:00 UTC gate is hard)*
  - **Parallel safety:** Sequential (renames workspace root & initializes `.gitignore`)
  - **Files touched:** `.gitignore`, `Cargo.toml`, `package.json`, `pnpm-workspace.yaml`, `tsconfig.base.json`
  - **What to do:** Rename `c:\Users\USER\Desktop\qday` -> `c:\Users\USER\Desktop\kasa` (reopen IDE), run `git init` on or after Dec 4, 2026 00:00 UTC, configure `.gitignore` (excluding `**/ckb/key`, `**/store/`, `*.db*`, `.env*`, `bin/`, `target/`), and scaffold the Rust workspace (`Cargo.toml`) + `pnpm` workspace + `tsconfig.base.json`.
  - **Done when:** Clean `kasa` repo with first commit dated >= Dec 4, 2026, `rustc 1.99+`/`cargo`, Node 22+ / `pnpm` verified, and secrets ignored.
  - **Verification:** Run `git log -1 --format="%ai"` (>= Dec 4, 2026), `git check-ignore -v infra/customer-fnn/ckb/key .env data.db target/debug/kasa-api`, `cargo --version`, and `pnpm -r list` exits `0`.

- [x] **M0.3 — Install `fnn v0.10.1` & `ckb-cli` Binaries** *(Dec 4)*
  - **Depends on:** `M0.2`
  - **Parallel safety:** Sequential (requires gitignored `bin/` from `M0.2`)
  - **Files touched:** `bin/fnn.exe` *(gitignored)*, `bin/ckb-cli.exe` *(gitignored)*
  - **What to do:** Download `fnn_v0.10.1-x86_64-windows.tar.gz` and `ckb-cli` into gitignored `bin/` folder.
  - **Done when:** Both binaries execute cleanly in PowerShell.
  - **Verification:** Run `.\bin\fnn.exe --version` and `.\bin\ckb-cli.exe --version`.

---

## Milestone 1: 3-Node Live Fiber Topology & Primitive Probes (Dec 4–5)

- [x] **M1.1 — Generate 3 Node Keys, Verify `RUSD` Decimals & Fund Wallets (`CKB` + `RUSD`)** *(Dec 4)*
  - **Depends on:** `M0.3`
  - **Parallel safety:** Sequential (generates node keys & logs `RUSD` decimals)
  - **Files touched:** `infra/customer-fnn/ckb/key` *(gitignored)*, `infra/agent-jakarta-fnn/ckb/key` *(gitignored)*, `infra/agent-lagos-fnn/ckb/key` *(gitignored)*, `DECISIONS.md`
  - **What to do:** Create accounts for `customer-fnn`, `agent-jakarta-fnn`, and `agent-lagos-fnn` via `ckb-cli`, export keys to gitignored `infra/*/ckb/key`, claim `>= 2,000 CKB` per node from `https://faucet.nervos.org/` (plus `>= 500 CKB` in JoyID if transferring `RUSD` from JoyID), claim testnet `RUSD` via `https://testnet0815.stablepp.xyz/faucet`, and inspect on-chain `RUSD` UDT cell/tx to verify exact decimal precision.
  - **Done when:** All 3 nodes hold `>= 2,000 CKB` + `RUSD` (or `CKB`-primary readiness if RUSD faucet is down), and `RUSD` decimals are logged in `DECISIONS.md`.
  - **Verification:** Check both `CKB` and `RUSD` balances for all 3 addresses on `https://pudge.explorer.nervos.org/` or `ckb-cli wallet get-capacity`, and confirm `RUSD` decimals are recorded in `DECISIONS.md`.

- [x] **M1.2 — Boot 3 `fnn` Nodes & Open Multi-Hop + Triangle Testnet Channels** *(Dec 5)*
  - **Depends on:** `M1.1`
  - **Parallel safety:** Sequential (boots 3 `fnn` nodes & opens live testnet channels)
  - **Files touched:** `infra/customer-fnn/config.yml`, `infra/agent-jakarta-fnn/config.yml`, `infra/agent-lagos-fnn/config.yml`, `DECISIONS.md`
  - **What to do:** Configure `customer-fnn` (`:8227/:8228`), `agent-jakarta-fnn` (`:8237/:8238`), and `agent-lagos-fnn` (`:8247/:8248`) with `config/testnet/config.yml` + `RUSD` whitelist. Connect to public relays `node1` & `node2` AND open the **3-node bidirectional liquidity triangle** (`customer -> jakarta -> lagos -> customer` with balanced funding) for `RUSD` + `CKB` so every node has non-zero inbound capacity (`remote_balance > 0`) and a guaranteed 3-hop circular rebalance cycle, and wait for `CHANNEL_READY`.
  - **Done when:** `list_channels` on all 3 nodes shows `CHANNEL_READY` with both `local_balance > 0` and `remote_balance > 0`, and `graph_channels` reflects all nodes.
  - **Verification:** Query `node_info` and `list_channels` on `:8227`, `:8237`, `:8247`; confirm `local_balance > 0` and `remote_balance > 0` across nodes and record all channel funding tx hashes.

- [ ] **M1.3 — Empirical Multi-Node Hold Invoice, `parse_invoice`, Rebalance & `Cch` Probe (`crates/kasa-proofs`)** *(Dec 5)*
  - **Depends on:** `M1.2`
  - **Parallel safety:** Sequential (mutates live channel balances & establishes RPC ground truth)
  - **Files touched:** `crates/kasa-proofs/Cargo.toml`, `crates/kasa-proofs/src/bin/proof_of_life.rs`, `DECISIONS.md`
  - **What to do:** Write and run a Rust CLI binary (`proof-of-life`) testing all core & advanced `fnn v0.10.1` primitives live:
    1. Hold Invoice lifecycle (`new_invoice(payment_hash)` -> `parse_invoice` verification -> `send_payment` -> poll `get_invoice` until `Received` -> `settle_invoice` -> `Paid`) in both directions (`customer -> jakarta` and `lagos -> customer`).
    2. `cancel_invoice` on `Open` vs `Received` hold invoices, wrong-preimage rejection, and `final_expiry_delta` / `send_payment.timeout` behavior.
    3. `allow_self_payment` + `keysend` circular rebalance test (across the 3-node triangle), `allow_mpp`, and `allow_trampoline_routing` flag checks.
    4. Live `Cch` (BTC Lightning <-> Fiber) endpoint reachability probe (enable only if real testnet CCH node responds).
  - **Done when:** All behaviors are empirically observed and logged in `DECISIONS.md`.
  - **Verification:** Run `cargo run -p kasa-proofs --bin proof-of-life` and observe `Paid` statuses, balance deltas, and logged probe results in `DECISIONS.md`.

---

## Milestone 2: Core Rust Backend (`crates/kasa-api` + `crates/fiber-client`) & Bidirectional Engine (Dec 6–8)

### Parallel Batch 1 (`M2.1` || `M2.2`)

- [ ] **M2.1 `[Parallel-A]` — Build Full Rust `crates/fiber-client`** *(Dec 6)*
  - **Depends on:** `M1.3`
  - **Parallel safety:** Safe in parallel with `M2.2` (Batch 1 — disjoint Rust crate directory)
  - **Files touched:** `crates/fiber-client/Cargo.toml`, `crates/fiber-client/src/lib.rs`, `crates/fiber-client/src/types.rs`, `crates/fiber-client/src/client.rs`, `crates/fiber-client/src/rusd.rs`, `crates/fiber-client/src/errors.rs`
  - **What to do:** Implement typed `fnn v0.10.1` JSON-RPC client (`reqwest` + `serde` + `tokio`) covering `Info`, `Peer`, `Channel`, `Graph`, `Invoice` (`parse_invoice`, `allow_mpp`, `allow_trampoline_routing`), `Payment` (`allow_self_payment`, `keysend`), and `Cch` (if M1.3 probe passed), plus `lock_hold_invoice` (`parse_invoice` -> `send_payment` -> `get_invoice` `Received` polling + `get_payment` failure detection), `u128` unit conversion, `std::time::Instant` latency timer, and normalized `FiberError` taxonomy.
  - **Done when:** Strict Rust build, Clippy, and unit tests for formatting, `parse_invoice` assertions, `Received` polling, and error mapping pass.
  - **Verification:** Run `cargo test -p fiber-client && cargo clippy -p fiber-client -- -D warnings`.

- [ ] **M2.2 `[Parallel-B]` — Implement SQLx SQLite WAL Store, `ts-rs` Models & Bidirectional State Machine** *(Dec 7)*
  - **Depends on:** `M1.3`
  - **Parallel safety:** Safe in parallel with `M2.1` (Batch 1 — disjoint crate directory; unit tests inject a mock `FiberGateway` trait)
  - **Files touched:** `crates/kasa-api/Cargo.toml`, `crates/kasa-api/migrations/*`, `crates/kasa-api/src/models.rs`, `crates/kasa-api/src/db.rs`, `crates/kasa-api/src/state_machine.rs`, `crates/kasa-api/src/preimage.rs`
  - **What to do:** Build `crates/kasa-api` core: `models.rs` with `#[derive(TS)]` DTOs, `db.rs` (`sqlx` SQLite WAL mode + migrations), `preimage.rs` (`sha2::Sha256` verification), and `state_machine.rs` supporting `CASH_OUT` & `CASH_IN` (nullable `payment_hash` on `CASH_IN` until `/accept`), per-trade `tokio::sync::Mutex` preventing concurrent `release`/`cancel` races, expiry sweeper (`EXPIRED`), `reconcile_active_trades()` startup/read sync against `get_invoice`/`get_payment`, strict `preimage` invariant, and `parse_invoice` anti-tamper check.
  - **Done when:** Exhaustive Rust unit tests verify valid `CASH_OUT`/`CASH_IN` transitions, expiry transitions, node-restart reconciliation, premature preimage rejection, hash mismatch, and concurrent race protection.
  - **Verification:** Run `cargo test -p kasa-api && cargo clippy -p kasa-api -- -D warnings` and observe 100% pass.

### Integration Gate 1 (`M2.I`) & Axum API Layer (`M2.3`)

- [ ] **M2.I — Integration: Wire `fiber-client` into `kasa-api`, Export `ts-rs` Types & Scaffold `apps/web`** *(Dec 7)*
  - **Depends on:** `M2.1`, `M2.2`
  - **Parallel safety:** Sequential (integration gate closing Batch 1)
  - **Files touched:** `crates/kasa-api/Cargo.toml`, `crates/kasa-api/src/node_pool.rs`, `crates/kasa-api/src/state_machine.rs`, `apps/web/package.json`, `apps/web/next.config.ts`, `apps/web/src/lib/api-types.generated.ts`, `apps/web/src/lib/api-client.ts`, `apps/web/src/lib/preimage.ts`, `pnpm-lock.yaml`
  - **What to do:** Wire `fiber-client` into `crates/kasa-api` (`node_pool.rs` 3-node pool), export TypeScript DTOs via `ts-rs` into `apps/web/src/lib/api-types.generated.ts`, configure `apps/web/next.config.ts` (`/api/*` -> `http://127.0.0.1:4000/api/*` dev rewrite), build `api-client.ts` + browser `preimage.ts`, and pre-install Milestone 3 UI packages (`@ckb-ccc/connector-react`, `html5-qrcode`, `qrcode`, `tsx`) so Batch 2 never contends on `package.json`.
  - **Done when:** Rust workspace compiles & tests pass, `ts-rs` bindings generate cleanly, and `apps/web` typechecks against generated DTOs.
  - **Verification:** Run `cargo test --workspace && pnpm install && pnpm --filter web typecheck` and observe 100% pass.

- [ ] **M2.3 — Implement Axum Routes, Live Graph Indexer, SSE, Auth & Guards** *(Dec 8)*
  - **Depends on:** `M2.I`, `M1.2`
  - **Parallel safety:** Sequential (owns `crates/kasa-api/src/routes/*` & live HTTP/SSE integration)
  - **Files touched:** `crates/kasa-api/src/main.rs`, `crates/kasa-api/src/auth_limit.rs`, `crates/kasa-api/src/routes/*`, `scripts/test-api.ts`
  - **What to do:** Implement Axum handlers on `:4000` for `/api/health`, `/api/session` (signed HttpOnly role cookie), `/api/metrics/proofs`, `/api/network/graph`, `/api/agents` (deterministic corridor FX + per-agent spreads across overlapping `IDR`/`NGN`/`PHP` corridors), `/api/agents/:id/rebalance` (`ADMIN_SECRET`-guarded), `GET/POST /api/trades`, `GET /api/trades/:id`, `/api/trades/:id/{accept,lock,fiat-sent,release,cancel,probe-unauthorized-settle,events}` (`axum::Sse` + `tokio::sync::broadcast` + `Cache-Control: no-cache, no-transform`, `X-Accel-Buffering: no`, 15s keepalives), conditional `Cch` route (only if M1.3 probe passed), per-trade caps, IP rate limiting, and `scripts/test-api.ts`.
  - **Done when:** Both `CASH_OUT` and `CASH_IN` flows plus circular rebalance, unauthorized-settle probe, and graph snapshot work end-to-end over HTTP + SSE against `kasa-api :4000` and all 3 live `fnn` nodes.
  - **Verification:** Run `pnpm test:api` (`pnpm tsx scripts/test-api.ts`) executing real bidirectional trades + rebalance via HTTP and verifying SSE event sequence.

---

## Milestone 3: High-Craft Frontend, Two-Device QR, Live Graph & Wallet UI (Dec 9–12)

### Parallel Batch 2 (`M3.1` || `M3.2`)

- [ ] **M3.1 `[Parallel-A]` — Customer Cash-Out & Cash-In Desk + WebCrypto Custody** *(Dec 9)*
  - **Depends on:** `M2.3`
  - **Parallel safety:** Safe in parallel with `M3.2` (Batch 2 — disjoint page & component files; `package.json` & generated types frozen by `M2.I`)
  - **Files touched:** `apps/web/src/app/page.tsx`, `apps/web/src/components/CkbWalletPanel.tsx`, `apps/web/src/components/QrDisplay.tsx`
  - **What to do:** Build `/` importing types from `api-types.generated.ts`: corridor selector (`IDR`/`NGN`/`PHP`), `CASH_OUT`/`CASH_IN` toggle, `RUSD`/`CKB` selector, optional `allow_mpp`/`allow_trampoline_routing` metadata toggles (plus conditional `Cch` tab only if M1.3 passed), competing agent cards (with smart fallback if primary agent lacks liquidity), WebCrypto `preimage` generation (`CASH_OUT`), `localStorage` persistence + Copy Recovery Key, Release QR code (`CASH_OUT`) + fiat-sent/QR scan-or-paste (`CASH_IN`), and optional JoyID/CCC (`@ckb-ccc/connector-react`) Pudge wallet inspector.
  - **Done when:** Customer executes both `CASH_OUT` and `CASH_IN` cleanly with zero blockchain jargon, zero `preimage` leakage prior to release, and clean SSR/build.
  - **Verification:** Run `pnpm --filter web typecheck && pnpm --filter web build`, verify JoyID/CCC panel renders without SSR hydration errors, inspect browser Network tab during trade creation & lock (`preimage` absent), and verify refresh recovery preserves `preimage`.

- [ ] **M3.2 `[Parallel-B]` — Multi-Desk Agent Terminal + Camera QR Scanner + Circular Rebalance** *(Dec 10)*
  - **Depends on:** `M2.3`
  - **Parallel safety:** Safe in parallel with `M3.1` (Batch 2 — disjoint page & component files; `package.json` & generated types frozen by `M2.I`)
  - **Files touched:** `apps/web/src/app/agent/page.tsx`, `apps/web/src/components/QrScanner.tsx`
  - **What to do:** Build `/agent` importing types from `api-types.generated.ts`: switch between Jakarta (`IDR`/`PHP` primary, `NGN` secondary) and Lagos (`NGN` primary, `IDR`/`PHP` secondary) desks, live SSE lock queue, cryptographic lock proof card, Agent-side WebCrypto `preimage` custody + `localStorage` + Release QR (`CASH_IN`), `html5-qrcode` camera QR scanner + manual code release (`CASH_OUT`), fiat payout ref submission, and 1-click **Circular Rebalance** (`allow_self_payment`) with live channel capacity gauge.
  - **Done when:** Agent can accept locks, execute `CASH_OUT` & `CASH_IN` handoffs, scan/enter QR release codes, rebalance channels, and see real-time channel balance updates.
  - **Verification:** Complete 2-tab live walkthrough (`/` + `/agent`) for both Jakarta (`IDR`) and Lagos (`NGN`) trades, trigger 1-click circular rebalance confirming balance delta, and verify manual code fallback when camera permission is denied, with zero console errors.

### Integration Gate 2 (`M3.I1`)

- [ ] **M3.I1 — Integration: Unify Customer (`/`) & Agent (`/agent`) Handoff, `QrHandoff` Barrel & Shared Layout** *(Dec 10)*
  - **Depends on:** `M3.1`, `M3.2`
  - **Parallel safety:** Sequential (integration gate closing Batch 2)
  - **Files touched:** `apps/web/src/components/QrHandoff.tsx`, `apps/web/src/app/layout.tsx`, `apps/web/src/app/page.tsx`, `apps/web/src/app/agent/page.tsx`
  - **What to do:** Compose `QrDisplay` + `QrScanner` behind the unified `QrHandoff.tsx` component, wire shared navigation and JoyID/CCC provider in `layout.tsx`, and verify symmetric `CASH_OUT` and `CASH_IN` QR/manual handoffs between `/` and `/agent`.
  - **Done when:** Customer and Agent surfaces build together cleanly and complete live bidirectional trades across tabs without console or SSR errors.
  - **Verification:** Run `pnpm --filter web typecheck && pnpm --filter web build`, then run a 2-tab live walkthrough (`/` <-> `/agent`) completing one `CASH_OUT` (`IDR`) and one `CASH_IN` (`NGN`) trade.

### Parallel Batch 3 (`M3.3` || `M3.4`)

- [ ] **M3.3 `[Parallel-A]` — Split-Screen Judge Demo Mode, Live Route Map & Economics Comparator** *(Dec 11)*
  - **Depends on:** `M3.I1`
  - **Parallel safety:** Safe in parallel with `M3.4` (Batch 3 — disjoint route & visualization components)
  - **Files touched:** `apps/web/src/app/demo/page.tsx`, `apps/web/src/components/RouteMap.tsx`, `apps/web/src/components/EconomicsCompare.tsx`
  - **What to do:** Build `/demo`: side-by-side Customer + Agent panes, interactive **Live Fiber Route & Liquidity Map** (`graph_nodes` + `graph_channels` highlighting active HTLC hops), **Corridor Economics Comparator** (reading `/api/metrics/proofs` with graceful fallback to live DB / M1.3 baseline until M4.1 generates `PROOF_REPORT.json`), and 1-click **"Simulate Agent Ghost / Scam Protection"** button calling `/probe-unauthorized-settle` to prove raw `fnn` `settle_invoice` rejection.
  - **Done when:** First-time judge completes happy path + scam-protection proof in <90s on desktop or mobile, and Economics Comparator renders without `PROOF_REPORT.json`.
  - **Verification:** Cold-start timed run on `/demo` (<90s) + verify live graph reflects real `fnn` node pubkeys/channels and Economics Comparator gracefully falls back before M4.1.

- [ ] **M3.4 `[Parallel-B]` — Thermal Cryptographic Receipt & WebCrypto Verifier** *(Dec 12)*
  - **Depends on:** `M3.I1`
  - **Parallel safety:** Safe in parallel with `M3.3` (Batch 3 — disjoint receipt route & component)
  - **Files touched:** `apps/web/src/app/receipts/[id]/page.tsx`, `apps/web/src/components/ReceiptCard.tsx`
  - **What to do:** Build `/receipts/[id]` + drawer: local WebCrypto `SHA-256(preimage) === payment_hash` re-verifier badge, lock/settle ms timings, hop count, invoice string, and clickable CKB Pudge Explorer links (`https://pudge.explorer.nervos.org/`) for backing channel funding outpoints.
  - **Done when:** Every settled trade produces a shareable receipt URL whose hash check and explorer links verify cleanly.
  - **Verification:** Open `/receipts/<id>`, click **"Re-verify Hash Locally"** -> `MATCH` badge, and click explorer link -> 200 OK on Pudge Explorer.

### Integration Gate 3 (`M3.I2`)

- [ ] **M3.I2 — Integration: Wire Receipt Drawer & Links Across All Surfaces + Full Frontend Build** *(Dec 12)*
  - **Depends on:** `M3.3`, `M3.4`
  - **Parallel safety:** Sequential (integration gate closing Batch 3)
  - **Files touched:** `apps/web/src/app/page.tsx`, `apps/web/src/app/agent/page.tsx`, `apps/web/src/app/demo/page.tsx`, `apps/web/src/app/layout.tsx`
  - **What to do:** Wire settled-trade actions on `/`, `/agent`, and `/demo` to open the `ReceiptCard` drawer and link to `/receipts/[id]`, unify navigation links across all 4 routes, and verify clean production Next.js build.
  - **Done when:** Every surface navigates seamlessly to verifiable cryptographic receipts with zero TypeScript, SSR, or build errors.
  - **Verification:** Run `pnpm --filter web typecheck && pnpm --filter web build` and click through `/demo` -> settle -> `/receipts/[id]` -> **"Re-verify Hash Locally"** (`MATCH`).

---

## Milestone 4: Exhaustive Verification, Benchmark & E2E Pyramid (Dec 13–14)

### Parallel Batch 4 (`M4.1` || `M4.2`)

- [ ] **M4.1 `[Parallel-A]` — 25-Cycle Live Benchmark & 10-Case Adversarial Suite (`crates/kasa-proofs`)** *(Dec 13)*
  - **Depends on:** `M3.I2`
  - **Parallel safety:** Safe to **author** in parallel with `M4.2` (Batch 4 — disjoint files; **do NOT run live against the 3 `fnn` nodes concurrently with `M4.2`** because Case 10 restarts an `fnn` node)
  - **Files touched:** `crates/kasa-proofs/src/bin/verify_proofs.rs`, `docs/PROOF_REPORT.json`, `docs/PROOF_REPORT.md`
  - **What to do:** Implement `verify_proofs` binary (wired to `pnpm verify:proofs` -> `cargo run --release -p kasa-proofs --bin verify-proofs`) running against `kasa-api :4000` + the 3 live `fnn` nodes:
    - **Benchmark:** 25 live multi-hop Hold Invoice lock + settle cycles -> output min, p50, p95, max ms.
    - **10 Adversarial & Fault-Injection Cases:** (1) wrong preimage rejected, (2) premature preimage rejected, (3) `parse_invoice` tampered amount/hash/payee rejected, (4) double-settle/replay idempotency, (5) concurrent release+cancel mutex lock, (6) `Open` invoice cancel via `cancel_invoice`, (7) `Received` invoice unauthorized settle rejected, (8) over-capacity graceful fallback/error, (9) circular `allow_self_payment` rebalance verification, (10) node restart recovery & `reconcile_active_trades` sync.
    - Export `docs/PROOF_REPORT.json` and `docs/PROOF_REPORT.md` (consumed live by `/api/metrics/proofs`).
  - **Done when:** 25/25 benchmark cycles and 10/10 adversarial tests pass reproducibly.
  - **Verification:** Run `pnpm verify:proofs` and inspect `docs/PROOF_REPORT.md`.

- [ ] **M4.2 `[Parallel-B]` — Automated Demo Liquidity Loop & Playwright E2E Suite** *(Dec 14)*
  - **Depends on:** `M3.I2`
  - **Parallel safety:** Safe to **author** in parallel with `M4.1` (Batch 4 — disjoint files; **run live E2E sequentially in `M4.I`**)
  - **Files touched:** `crates/kasa-api/src/liquidity_loop.rs`, `playwright.config.ts`, `tests/e2e/kasa.spec.ts`
  - **What to do:** Implement the automated **Demo Liquidity Loop** in Rust (agent-to-customer rebalance below floor) + write Playwright E2E tests (`tests/e2e/kasa.spec.ts`) covering `CASH_OUT`, `CASH_IN`, scam-protection proof, and `/receipts/[id]` local hash verifier across `/`, `/agent`, `/demo`, and `/receipts/[id]` against live local `fnn` nodes + `kasa-api :4000`.
  - **Done when:** 25 back-to-back demo trades keep customer outbound liquidity above floor and all Playwright E2E specs pass.
  - **Verification:** Run `pnpm test:e2e` and a 25-trade Demo Liquidity Loop soak check, observing all specs green and customer outbound balance healthy.

### Integration Gate 4 (`M4.I`)

- [ ] **M4.I — Integration: Sequential Full Verification Pyramid & Live `PROOF_REPORT.json` Wiring** *(Dec 14)*
  - **Depends on:** `M4.1`, `M4.2`
  - **Parallel safety:** Sequential (integration gate closing Batch 4; executes live node suites one after another)
  - **Files touched:** `package.json` *(root `verify:proofs` & `test:e2e` scripts)*, `docs/PROOF_REPORT.json`, `docs/PROOF_REPORT.md`
  - **What to do:** Register root `verify:proofs` and `test:e2e` scripts, execute `pnpm verify:proofs` first (generating fresh `docs/PROOF_REPORT.json` & `.md`), then execute `pnpm test:e2e` and the 25-trade Demo Liquidity Loop soak check, verifying `/demo`'s Economics Comparator now renders live `PROOF_REPORT.json` percentiles instead of fallback values.
  - **Done when:** 25/25 benchmark cycles, 10/10 adversarial tests, 25-trade Demo Liquidity Loop soak, and 100% of Playwright E2E specs pass back-to-back against `kasa-api` + 3 live `fnn` nodes.
  - **Verification:** Run `cargo test --workspace && pnpm verify:proofs && pnpm test:e2e` sequentially and confirm zero failures + `/api/metrics/proofs` serves the freshly generated `PROOF_REPORT.json`.

---

## Milestone 5: EC2 `t3.medium` Production Deploy, Video & CKBoost Submission (Dec 15–18)

- [ ] **M5.1 — EC2 `t3.medium` Multi-Node Production Deploy & Custom Domain** *(Dec 15)*
  - **Depends on:** `M4.I`, `M0.1`
  - **Parallel safety:** Sequential (production EC2 provisioning & live channel funding)
  - **Files touched:** `infra/Caddyfile`, `infra/supervisord.conf`, `infra/*/config.yml` *(EC2 prod configs)*, `docs/PROOF_REPORT.json`, `docs/PROOF_REPORT.md`
  - **What to do:** Provision EC2 `t3.medium` (30GB EBS + 2GB swap), Linux `fnn v0.10.1` (`customer-fnn`, `agent-jakarta-fnn`, `agent-lagos-fnn`), compiled Rust `kasa-api` release binary (`:4000`), Next.js production server (`:3000`), SQLite WAL DB, `supervisord`, and Caddy reverse proxy (`/api/*` -> `:4000` with `flush_interval -1` for SSE, `/*` -> `:3000`). Fund production nodes (`>= 2,000 CKB` + `RUSD`), open public relay + 3-node triangle channels, enable Cloudflare HTTPS on custom domain, and run `pnpm verify:proofs` against production nodes.
  - **Done when:** Custom HTTPS domain serves `/`, `/agent`, `/demo`, `/receipts/[id]`, `/api/health` shows 3 synced `ChannelReady` nodes, ports `4000`/`8227`/`8237`/`8247` are unreachable externally, and production `PROOF_REPORT.md` passes.
  - **Verification:** Incognito browser test on custom domain completing `CASH_OUT`, `CASH_IN`, scam-protection proof, and mobile HTTPS camera QR handoff + `curl https://<domain>/api/health` returning `ok` + `pnpm verify:proofs` passing on prod + external port check confirming `4000`/`8227`/`8237`/`8247` are closed.

- [ ] **M5.2 — Final Docs, GTM Brief & 2-Minute Demo Video** *(Dec 16)*
  - **Depends on:** `M5.1`
  - **Parallel safety:** Sequential (documents final prod URL, proof hashes & records live prod video)
  - **Files touched:** `README.md`, `docs/DEMO_SCRIPT.md`
  - **What to do:** Finalize `docs/DEMO_SCRIPT.md` and judge-grade `README.md` (10s pitch, architecture diagram, live custom-domain URL, `PROOF_REPORT.md` summary, explorer tx proofs, GTM brief targeting SEA/African POS cash networks), and record crisp <=2-minute demo video.
  - **Done when:** Video uploaded, clean-room clone & build verified, all links tested.
  - **Verification:** Clean shell `cargo test --workspace && pnpm install && pnpm --filter web typecheck && pnpm --filter web build` succeeds; watch full demo video end-to-end.

- [ ] **M5.3 — Submit on CKBoost (24h Buffer Before Dec 18 Deadline)** *(Dec 17)*
  - **Depends on:** `M5.2`
  - **Parallel safety:** Sequential (final external submission)
  - **Files touched:** None (external: CKBoost portal)
  - **What to do:** Submit live custom-domain URL, repository access, demo video, and testnet proof hashes on [CKBoost](https://ckboost.netlify.app/) at least 24 hours before Dec 18, 23:59 UTC (optionally claim $20 AI tooling allowance if eligible).
  - **Done when:** CKBoost submission confirmed and every link verified in incognito.
  - **Verification:** Open CKBoost submission view and click every submitted link (live site, repo, video) confirming 200 OK.
