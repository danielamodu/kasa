# ARCHITECTURE.md — Kasa Championship System Architecture

## 1. High-Level Multi-Node Topology

Kasa separates **client-side secret custody (Browser)**, **Next.js UI (`apps/web :3000`)**, a **high-performance Rust Axum backend (`crates/kasa-api :4000` + SQLite WAL + SSE + `ts-rs`)**, and **3 live `fnn v0.10.1` daemons on AWS EC2 (`t3.medium`) connected to CKB Pudge Testnet**.

```
+---------------------------------------------------------------------------------+
|                              Browser (User / Judge)                             |
|                                                                                 |
|  [Customer View / Cash-Out & Cash-In]       [Agent Terminal + Camera QR]        |
|   - WebCrypto: 32B `preimage` (local!)       - Live SSE order queue             |
|   - `payment_hash = SHA256(preimage)`        - Cryptographic Lock badge         |
|   - QR Release + localStorage Recovery       - Camera QR Scanner + Fiat Ref     |
|   - Optional JoyID/CCC Wallet Inspector      - 1-Click Circular Rebalance       |
|   - Live Interactive Fiber Route Map + Corridor Economics Comparator            |
+------------------------+------------------------------------+-------------------+
                         | HTTPS (Caddy prod / Next.js dev rewrite)
                         +-------------------+----------------+
                         | /*                | /api/*
                         v                   v
+----------------------------------+  +-------------------------------------------+
|    Next.js App Router (apps/web) |  |      Rust Axum API (crates/kasa-api)      |
|    Port :3000 (Pure UI / SSR)    |  |      Port :4000 (~20 MB RAM, tokio)       |
|                                  |  |                                           |
|  - /            (Customer Desk)  |  |  - /api/health                            |
|  - /agent       (Agent Terminal) |  |  - /api/session  (signed HttpOnly cookie) |
|  - /demo        (Split-Screen)   |  |  - /api/agents                            |
|  - /receipts/[id] (Verifier)     |  |  - /api/agents/:id/rebalance              |
|  - Generated DTOs via `ts-rs`    |  |  - /api/network/graph                     |
|                                  |  |  - /api/metrics/proofs                    |
|                                  |  |  - /api/trades & /api/trades/:id          |
|                                  |  |  - /api/trades/:id/accept                 |
|                                  |  |  - /api/trades/:id/lock                   |
|                                  |  |  - /api/trades/:id/fiat-sent              |
|                                  |  |  - /api/trades/:id/release                |
|                                  |  |  - /api/trades/:id/cancel                 |
|                                  |  |  - /api/trades/:id/probe-unauthorized-settle
|                                  |  |  - /api/trades/:id/events (axum::Sse)     |
|                                  |  |  - sqlx SQLite WAL + Mutex + Demo Loop   |
+----------------------------------+  +-------+----------------+----------------+--+
                                              | RPC :8227      | RPC :8237      | RPC :8247
                                              v                v                v
+-------------------+       +----------------------+       +----------------------+
|   customer-fnn    |       |  agent-jakarta-fnn   |       |   agent-lagos-fnn    |
|  P2P :8228        |<----->|  IDR/PHP (NGN sec.)  |<----->|  NGN (IDR/PHP sec.)  |
|  (fnn v0.10.1)    |       |  P2P :8238           |       |  P2P :8248           |
+--------+----------+       +----------+-----------+       +----------+-----------+
         ^                             |                              ^
         |                             +------------------------------+
         +------ 3-Node Bidirectional Liquidity Triangle (guaranteed inbound + circular rebalance)
                                       | ~60ms Hold Invoice HTLC/TLC
                                       v
              +------------------------------------------------+
              |  Public Fiber Testnet Relays (node1 <-> node2) |
              |  (primary multi-hop + triangle guaranteed path)|
              +------------------------+-----------------------+
                                       | Channel open / close settlement
                                       v
              +------------------------------------------------+
              |  CKB Pudge Testnet (https://testnet.ckbapp.dev)|
              |  Whitelisted UDT: RUSD + Native CKB            |
              +------------------------------------------------+
```

---

## 2. Components & Responsibilities

### 2.1 `crates/fiber-client` (Full Typed Rust Fiber `v0.10.1` RPC Crate)
- **Responsibility:** Strict `pubkey`-based JSON-RPC 2.0 client across all 3 `fnn v0.10.1` nodes built on `reqwest`, `serde`, and `tokio`.
- **RPC Coverage:**
  - `Info` & `Peer`: `node_info`, `connect_peer`, `list_peers`
  - `Channel` & `Graph`: `open_channel`, `list_channels`, `graph_channels`, `graph_nodes`, `shutdown_channel`
  - `Invoice`: `new_invoice` (with `allow_mpp`, `allow_trampoline_routing`), `parse_invoice`, `get_invoice`, `cancel_invoice`, `settle_invoice`
  - `Payment`: `send_payment` (standard, Hold Invoice, `allow_self_payment` + `keysend`), `get_payment`
  - `Cch` (if live testnet CCH probe succeeds in M1): `send_btc`, `receive_btc`, `get_cch_order`
- **Precision & Telemetry:**
  - Sub-millisecond timer (`std::time::Instant`) around every lock and settle call.
  - `lock_hold_invoice` flow: calls `payer_node.parse_invoice(invoice_address)` -> `payer_node.send_payment` -> polls `receiver_node.get_invoice(payment_hash)` (every 25–50ms, bounded timeout) until `status == InvoiceStatus::Received` (aborting immediately if `payer_node.get_payment` returns `Failed`), measuring `lock_latency_ms` across actual HTLC arrival at the receiver.
  - Exact `u128` `CKB` (`10^8` Shannons) and on-chain verified `RUSD` UDT base-unit conversion (zero float rounding).
  - Normalized `FiberError` enum (`InsufficientLiquidity`, `InvoiceTampered`, `InvoiceExpired`, `PreimageMismatch`, `ChannelUnavailable`, `ConcurrentModification`, `NodeUnreachable`).

### 2.2 `crates/kasa-api` — Rust Axum Backend, SQLx State Machine & `ts-rs` Bridge
- **Persistence (`sqlx` SQLite with WAL mode & embedded migrations):** Transactional updates with per-trade `tokio::sync::Mutex` map preventing concurrent `release` vs `cancel` race conditions.
- **Zero-Drift Type Bridge (`ts-rs`):** Core DTO structs/enums (`TradeRecord`, `AgentListing`, `NetworkGraphSnapshot`, `ProofMetrics`, API payloads) derive `#[derive(Serialize, Deserialize, TS)]` and export directly into `apps/web/src/lib/api-types.generated.ts` via `cargo test --workspace export_bindings`.
- **Cryptographic `parse_invoice` Anti-Tamper Guard:** Before `/lock` triggers `send_payment`, `kasa-api` calls `payer_node.parse_invoice(invoice_address)` and asserts:
  1. `invoice.data.payment_hash == trade.payment_hash`
  2. `invoice.amount == trade.amount_units`
  3. `invoice.data.udt_type_script` matches `RUSD` (or `None` for `CKB`)
  4. `payee_pubkey == expected_receiver_node.pubkey`
- **Bidirectional Trade State Machine (`CASH_OUT` & `CASH_IN`):**
  - `CREATED -> INVOICE_ISSUED -> LOCKED_IN_FLIGHT -> FIAT_MARKED_SENT -> SETTLED`
  - Terminal safe branches: `CANCELLED` (from `CREATED`/`INVOICE_ISSUED`), `EXPIRED` (via expiry sweeper), `FAILED`
  - **`CASH_OUT` Role Flow:** Customer creates trade with `payment_hash` -> `agent-fnn` calls `new_invoice(payment_hash)` (`INVOICE_ISSUED`) -> Customer triggers `/lock` (`customer-fnn` `parse_invoice` + `send_payment` -> poll `Received` -> `LOCKED_IN_FLIGHT`) -> Agent triggers `/fiat-sent` (`FIAT_MARKED_SENT`) -> Customer triggers `/release` with `preimage` -> `agent-fnn.settle_invoice` (`SETTLED`).
  - **`CASH_IN` Role Flow:** Customer creates trade with `payment_hash: null` (`CREATED`) -> Agent generates `preimage`/`payment_hash` in Agent browser and calls `POST /api/trades/:id/accept` with `payment_hash` -> `customer-fnn` calls `new_invoice(payment_hash)` (`INVOICE_ISSUED`) -> Agent triggers `/lock` (`agent-fnn` `parse_invoice` + `send_payment` -> poll `Received` -> `LOCKED_IN_FLIGHT`) -> Customer triggers `/fiat-sent` (`FIAT_MARKED_SENT`) -> Agent triggers `/release` with `preimage` -> `customer-fnn.settle_invoice` (`SETTLED`).
- **Lifecycle Reconciliation & Expiry Sweeper:** Background `tokio::spawn` sweeper (plus on-read check) transitions expired `CREATED`/`INVOICE_ISSUED` trades past `expires_at` to `EXPIRED`, and `reconcile_active_trades()` syncs in-flight trades against live `get_invoice` / `get_payment` state on startup or node restart.
- **Security, Auth, SSE & Demo Guardrails:**
  - **Preimage Invariant:** `POST /api/trades` rejects any payload containing `preimage`. `preimage` is accepted only on `POST /api/trades/:id/release` and verified via `sha2::Sha256` before `settle_invoice`.
  - **Role & Admin Protection:** `POST /api/session` issues a lightweight HMAC-signed HttpOnly role cookie for `/agent` and `/demo` sessions (`fiat-sent` verifies caller role matches trade direction, or valid `/demo` session); `POST /api/agents/:id/rebalance` requires `ADMIN_SECRET` (or internal post-settle Demo Liquidity Loop trigger with cooldown in `liquidity_loop.rs`).
  - **Scam-Protection Proof Endpoint:** `POST /api/trades/:id/probe-unauthorized-settle` (demo-guarded) calls live `fnn` `settle_invoice` on a `LOCKED_IN_FLIGHT` invoice using a random wrong preimage and returns the raw `fnn` cryptographic rejection without mutating trade state.
  - **SSE Delivery & Deterministic FX:** `GET /api/trades/:id/events` uses `axum::response::Sse` backed by `tokio::sync::broadcast`, setting `Cache-Control: no-cache, no-transform`, `X-Accel-Buffering: no`, and 15s keepalive comments (paired with Caddy `flush_interval -1`) to survive Cloudflare/proxy timeouts. Corridor FX quotes use deterministic configurable base rates + per-agent spreads (zero external FX API dependency).
  - **Public Testnet Safety & Demo Liquidity Loop:** Enforces per-trade demo caps (max `25 RUSD` / `50 CKB`), IP rate limiting, and an automated **Demo Liquidity Loop** (plus `CASH_IN` trades) so `customer-fnn` stays funded across consecutive judge sessions.

### 2.3 `apps/web` — Frontend Surfaces (Pure Next.js UI)
- **Dev/Prod Routing:** In local dev, `apps/web/next.config.ts` rewrites `/api/*` -> `http://127.0.0.1:4000/api/*` (cookie-transparent); in EC2 prod, Caddy routes `/api/*` directly to `:4000` and `/*` to `:3000`.
- **Customer Desk (`/`):** Corridor selector (`IDR`, `NGN`, `PHP`), `CASH_OUT` / `CASH_IN` direction toggle, `RUSD`/`CKB` selector, optional `allow_mpp`/`allow_trampoline_routing` metadata toggles (plus conditional `Cch` tab only if M1.3 probe passes), competing Agent market cards with automatic smart-liquidity fallback, WebCrypto `preimage` custody (`CASH_OUT`), `localStorage` + Copy Recovery Key, Release QR code (and QR scan/paste for `CASH_IN`), plus optional **JoyID/CCC Wallet Inspector** (`@ckb-ccc/connector-react`).
- **Agent Terminal (`/agent`):** Switch between Jakarta (`IDR`/`PHP` primary, `NGN` secondary) and Lagos (`NGN` primary, `IDR`/`PHP` secondary) desks, live SSE order queue (`GET /api/trades`), Agent-side WebCrypto `preimage` custody + `localStorage` + Release QR (`CASH_IN`), cryptographic lock badge, camera QR scanner (`html5-qrcode`) + manual preimage input (`CASH_OUT`), 1-click **Circular Rebalance** (`allow_self_payment`), and live channel capacity telemetry.
- **Split-Screen Judge Demo Mode (`/demo`):** Side-by-side Customer + Agent panes in one viewport, top live **Interactive Fiber Route & Liquidity Map**, 1-click **Scam-Protection Proof** (calls `/probe-unauthorized-settle` showing live `fnn` `settle_invoice` rejection), and embedded **Corridor Economics Comparator** (reading `/api/metrics/proofs`).
- **Cryptographic Receipt (`/receipts/[id]`):** Thermal-style receipt with client-side WebCrypto `SHA-256(preimage) === payment_hash` re-verifier, lock/settle ms timings, hop path, invoice string, and CKB Pudge Explorer links.

### 2.4 Verification & E2E Tooling
- `crates/kasa-proofs` (`proof-of-life` & `verify-proofs`, invoked via `pnpm verify:proofs` -> `cargo run --release -p kasa-proofs --bin verify-proofs`): 25 live multi-hop Hold Invoice cycles + 10 adversarial & fault-injection tests -> outputs `docs/PROOF_REPORT.json` and `docs/PROOF_REPORT.md`.
- `scripts/test-api.ts` (`pnpm test:api`): HTTP + SSE integration verification against live `kasa-api :4000` + 3 `fnn` nodes.
- `tests/e2e/` (`pnpm test:e2e`): Playwright E2E suite exercising `/`, `/agent`, `/demo`, and `/receipts/[id]` against live local `fnn` nodes + `kasa-api`.

---

## 3. Component Interfaces (Rust DTOs -> Generated TypeScript via `ts-rs`)

Defined canonically in `crates/kasa-api/src/models.rs` with `#[derive(TS)]` and exported to `apps/web/src/lib/api-types.generated.ts`:

```ts
export type AssetSymbol = "RUSD" | "CKB";
export type CorridorCode = "IDR" | "NGN" | "PHP";
export type TradeDirection = "CASH_OUT" | "CASH_IN";

export type TradeStatus =
  | "CREATED"
  | "INVOICE_ISSUED"
  | "LOCKED_IN_FLIGHT"
  | "FIAT_MARKED_SENT"
  | "SETTLED"
  | "CANCELLED"
  | "EXPIRED"
  | "FAILED";

export interface AgentListing {
  id: "agent-jakarta" | "agent-lagos";
  displayName: string;
  supportedCorridors: CorridorCode[];
  fxRates: Record<CorridorCode, number>;
  feeBps: number;
  nodePubkey: string;
  availableInbound: string;
  availableOutbound: string;
  routeHops: number;
  channelOutpoints: string[];
  online: boolean;
}

export interface NetworkGraphSnapshot {
  nodes: Array<{ pubkey: string; alias: string; role: "customer" | "agent" | "relay" }>;
  channels: Array<{
    channelOutpoint: string;
    node1: string;
    node2: string;
    capacityUnits: string;
    localBalance?: string;
    remoteBalance?: string;
  }>;
  updatedAt: number;
}

export interface TradeRecord {
  id: string;
  direction: TradeDirection;
  corridor: CorridorCode;
  asset: AssetSymbol;
  amountUnits: string;
  displayAmount: string;
  fiatAmount: string;
  agentId: "agent-jakarta" | "agent-lagos";
  paymentHash: string | null; // 0x-prefixed; null on CASH_IN until Agent accepts
  invoiceAddress: string | null;
  allowMpp: boolean;
  allowTrampoline: boolean;
  status: TradeStatus;
  fiatReference: string | null;
  preimage: string | null;    // NULL until explicit release!
  lockLatencyMs: number | null;
  settleLatencyMs: number | null;
  routeHops: number | null;
  channelOutpoint: string | null;
  errorMessage: string | null;
  expiresAt: number;
  createdAt: number;
  updatedAt: number;
}
```

### Verified Testnet Constants (`fnn v0.10.1`)
- **Chain:** `testnet` (`currency: "Fibt"`)
- **CKB Pudge RPC:** `https://testnet.ckbapp.dev/` · **Explorer:** `https://pudge.explorer.nervos.org/`
- **Public Relay `node1` pubkey:** `02b6d4e3ab86a2ca2fad6fae0ecb2e1e559e0b911939872a90abdda6d20302be71`
- **Public Relay `node2` pubkey:** `0291a6576bd5a94bd74b27080a48340875338fff9f6d6361fe6b8db8d0d1912fcc`
- **Whitelisted `RUSD` UDT Type Script:**
  - `code_hash`: `0x1142755a044bf2ee358cba9f2da187ce928c91cd4dc8692ded0337efa677d21a`
  - `hash_type`: `type`
  - `args`: `0x878fcc6f1f08d48e87bb1c3b3d5083f23f8a39c5d5c764f253b55b998526439b`
- **Channel Reserve Rule:** Minimum `99 CKB` reserved per side (`98 CKB` commitment lock + `1 CKB` shutdown fee).

---

## 4. Tech Stack & Rationale

| Layer | Choice | Reason |
|---|---|---|
| **Fiber Nodes** | 3 × `nervosnetwork/fiber` prebuilt `v0.10.1` | Real multi-agent competition + multi-hop routing + Hold Invoices + `allow_self_payment` + `allow_mpp`. |
| **Backend & RPC** | **Rust** (`axum`, `tokio`, `reqwest`, `sqlx`, `sha2`, `ts-rs`) | Nervos-native engineering craft, ~20 MB RAM footprint on EC2, compile-time trade state safety, native `tokio::sync::Mutex`/`Sse`, and zero-drift TS bindings via `ts-rs`. |
| **Database** | SQLite via `sqlx` (WAL mode, bundled `libsqlite3`) | Atomic transactions + mutex-safe state machine on EC2 EBS volume with zero Node-GYP native build issues. |
| **Frontend & Monorepo** | Next.js (App Router) + Tailwind CSS + `pnpm` workspaces | Pure UI/SSR on `:3000`, consuming `ts-rs` generated types and proxying `/api/*` to `:4000`. |
| **Wallet UI** | `@ckb-ccc/connector-react` (JoyID/CCC) | Native CKB Pudge wallet connection for on-chain `CKB`/`RUSD` balance inspection. |
| **Verification** | Rust `kasa-proofs` + `tsx` API test + Playwright | Live 25-cycle benchmark, 10 adversarial/fault-injection tests, HTTP/SSE integration test, and full browser E2E coverage. |
| **Hosting** | AWS EC2 (`t3.medium`, Ubuntu 24.04, 30GB EBS, Elastic IP) + Caddy + Cloudflare | 4GB RAM runs 3 `fnn` nodes + Rust `kasa-api` + Next.js cleanly; Caddy splits `/api/*` -> `:4000` (`flush_interval -1`) and `/*` -> `:3000`; Cloudflare provides custom HTTPS domain. |

---

## 5. Proposed Folder Structure

```text
kasa/                          # (currently c:\Users\USER\Desktop\qday — rename Dec 4)
├── SPEC.md
├── ARCHITECTURE.md
├── TASKS.md
├── DEPENDENCIES.md
├── RISKS.md
├── DECISIONS.md
├── GEMINI.md
├── README.md                  # Judge-ready README + GTM brief
├── Cargo.toml                 # Rust workspace (crates/*)
├── package.json               # JS workspace + unified scripts (verify:proofs, test:api, test:e2e)
├── pnpm-workspace.yaml
├── tsconfig.base.json
├── infra/
│   ├── customer-fnn/          # config.yml template (gitignored keys/store)
│   ├── agent-jakarta-fnn/     # config.yml template (IDR/PHP)
│   ├── agent-lagos-fnn/       # config.yml template (NGN)
│   ├── Caddyfile              # /api/* -> :4000 (flush_interval -1), /* -> :3000
│   └── supervisord.conf       # Process manager for 3 fnn nodes + kasa-api + web on EC2
├── crates/
│   ├── fiber-client/          # Full typed Rust fnn v0.10.1 JSON-RPC adapter
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── types.rs       # fnn v0.10.1 RPC structs & enums
│   │       ├── client.rs      # RpcClient + Instant latency + lock_hold_invoice
│   │       ├── rusd.rs        # RUSD UDT script & u128 unit formatting
│   │       └── errors.rs      # Normalized FiberError taxonomy
│   ├── kasa-api/              # Rust Axum API server (:4000)
│   │   ├── Cargo.toml
│   │   ├── migrations/        # SQLx SQLite WAL schema migrations
│   │   └── src/
│   │       ├── main.rs        # Axum router, CORS/auth, startup reconcile, expiry sweeper
│   │       ├── models.rs      # #[derive(TS)] DTOs exporting to apps/web
│   │       ├── db.rs          # SQLx queries & transactional state updates
│   │       ├── node_pool.rs   # 3-node FiberClient pool & liquidity indexer
│   │       ├── liquidity_loop.rs # Automated post-settle Demo Liquidity Loop
│   │       ├── state_machine.rs  # Bidirectional invariants, mutexes & parse_invoice guard
│   │       ├── preimage.rs    # sha2 SHA-256 verification
│   │       ├── auth_limit.rs  # HMAC session cookie, ADMIN_SECRET, caps & IP rate limit
│   │       └── routes/
│   │           ├── mod.rs
│   │           ├── health.rs
│   │           ├── session.rs
│   │           ├── metrics.rs
│   │           ├── network.rs
│   │           ├── agents.rs
│   │           └── trades.rs  # CRUD + accept, lock, fiat-sent, release, cancel, probe, SSE
│   └── kasa-proofs/           # Rust CLI binaries for M1.3 & M4.1
│       ├── Cargo.toml
│       └── src/
│           └── bin/
│               ├── proof_of_life.rs # M1.3 3-node Hold Invoice + Cch probe
│               └── verify_proofs.rs # M4.1 25-cycle benchmark + 10 adversarial tests
├── apps/
│   └── web/
│       ├── package.json
│       ├── next.config.ts     # Rewrites /api/* -> http://127.0.0.1:4000/api/* in dev
│       └── src/
│           ├── app/
│           │   ├── layout.tsx
│           │   ├── page.tsx               # Customer Cash-Out & Cash-In Desk
│           │   ├── agent/page.tsx         # Multi-Desk Agent Terminal + Rebalance + QR Scanner
│           │   ├── demo/page.tsx          # Split-Screen Judge Mode + Route Map + Economics
│           │   └── receipts/[id]/page.tsx # Thermal Receipt + WebCrypto Verifier
│           ├── components/
│           │   ├── RouteMap.tsx           # Interactive Fiber graph & hop animator
│           │   ├── EconomicsCompare.tsx   # Live measured latency vs L1/CEX/Wise
│           │   ├── QrDisplay.tsx
│           │   ├── QrScanner.tsx
│           │   ├── QrHandoff.tsx          # Unified QR display + html5-qrcode scanner
│           │   ├── ReceiptCard.tsx        # Thermal receipt + local WebCrypto verifier
│           │   └── CkbWalletPanel.tsx     # JoyID / CCC Pudge wallet inspector
│           └── lib/
│               ├── api-types.generated.ts # Auto-generated by `ts-rs` from Rust models
│               ├── api-client.ts          # Typed fetch + EventSource SSE wrapper
│               └── preimage.ts            # Browser WebCrypto + localStorage recovery
├── tests/
│   └── e2e/
│       └── kasa.spec.ts       # Playwright E2E suite
├── scripts/
│   └── test-api.ts            # Milestone 2 HTTP + SSE integration suite against :4000
└── docs/
    ├── PROOF_REPORT.json      # Generated machine-readable benchmark artifact
    ├── PROOF_REPORT.md        # Generated evidence artifact
    └── DEMO_SCRIPT.md         # 2-minute video script & GTM brief
```
