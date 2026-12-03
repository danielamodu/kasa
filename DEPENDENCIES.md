# DEPENDENCIES.md — External Requirements & Blocking Matrix

Every external account, binary, API, fund source, and deployment dependency required to ship **Kasa**, what it is used for, and which tasks in [TASKS.md](file:///c:/Users/USER/Desktop/qday/TASKS.md) it blocks.

---

## 1. Accounts, Platforms & Hosting

| Dependency | Purpose | Source / Access | Tasks Blocked |
|---|---|---|---|
| **CKBoost Hackathon Account** | Official solo registration and final project submission portal (DoraHacks is NOT used). | [https://ckboost.netlify.app/](https://ckboost.netlify.app/) | `M0.1`, `M5.3` |
| **Fresh GitHub Repository** | Host brand-new source code created >= Dec 4, 2026 (public or judge-accessible private). | GitHub (created Dec 4) | `M0.2`, `M5.2`, `M5.3` |
| **Custom Domain + Cloudflare DNS** | Professional live demo URL (avoiding `.vercel.app` / `.netlify.app`) with HTTPS proxy (required for mobile camera QR permissions in production; `localhost` works for local `M3.2` dev). | Domain registrar + Cloudflare | `M0.1`, `M5.1`, `M5.3` |
| **AWS EC2 `t3.medium` + Elastic IP** | Run 3 stateful `fnn v0.10.1` daemons (`customer-fnn`, `agent-jakarta-fnn`, `agent-lagos-fnn`) + Rust `kasa-api` (`:4000`) + Next.js (`:3000`) + SQLite WAL on persistent 30GB EBS with open P2P TCP ports (`8228`, `8238`, `8248`). | AWS EC2 (Ubuntu 24.04, 4GB RAM, `t3.medium`, 30GB gp3 EBS, Elastic IP) | `M0.1`, `M5.1` |
| **Screen Recording Tool** | Capture crisp <=2-minute demo video for submission. | OBS / Loom / Screen Studio | `M5.2`, `M5.3` |

---

## 2. Local Developer Tools, Libraries & Node Binaries

| Dependency | Purpose | Source / Version | Tasks Blocked |
|---|---|---|---|
| **Rust Toolchain (`rustc` / `cargo`)** | Build and test `crates/fiber-client`, `crates/kasa-api` (`axum`, `tokio`, `sqlx` SQLite, `ts-rs`), and `crates/kasa-proofs`. | `rustc >= 1.99` / `cargo` (installed locally; `rustup` or cross-compiled Linux binary for EC2) | `M0.2`, `M1.3`, `M2.1`–`M2.3`, `M4.1`–`M5.2` |
| **Node.js, `pnpm` & `tsx`** | Build/run `apps/web` (Next.js UI), Playwright, and `scripts/test-api.ts` integration runner. | Node `>= 22.x`, `pnpm >= 9.x`, `tsx` | `M0.2`, `M2.I`, `M2.3`–`M5.2` |
| **Caddy & `supervisord`** | Manage 3 persistent `fnn` daemons + `kasa-api` + Next.js on EC2; Caddy routes `/api/*` -> `:4000` (`flush_interval -1` for SSE) and `/*` -> `:3000`. | Ubuntu 24.04 packages (`caddy`, `supervisor`) | `M5.1` |
| **Fiber Network Node (`fnn`)** | Core Layer-2 payment channel daemon (`Hold Invoices`, `parse_invoice`, `allow_mpp`, `allow_self_payment`, `graph_channels`). | [nervosnetwork/fiber `v0.10.1`](https://github.com/nervosnetwork/fiber/releases/tag/v0.10.1) (`x86_64-windows` local, `x86_64-linux-portable` EC2) | `M0.3`, `M1.2`–`M5.1` |
| **CKB CLI (`ckb-cli`)** | Generate `ckt...` testnet accounts for 3 nodes and export private keys for `fnn`. | [nervosnetwork/ckb-cli](https://github.com/nervosnetwork/ckb-cli/releases) | `M0.3`, `M1.1` |
| **CCC / JoyID Connector & QR Libs** | Optional CKB Pudge wallet balance inspection (`@ckb-ccc/connector-react`) + camera QR scanning (`html5-qrcode`) + QR generation (`qrcode`). | npm packages installed in `apps/web` (Dec 4+) | `M3.1`, `M3.2` |
| **Playwright** | Automated end-to-end browser verification across Customer, Agent, Demo, and Receipt flows (`playwright install chromium`). | `@playwright/test` + Chromium binary (Dec 4+) | `M4.2` |

---

## 3. Network Infrastructure, Contracts & Testnet Funds

| Dependency | Purpose | Exact Verified Details | Tasks Blocked |
|---|---|---|---|
| **CKB Pudge Testnet RPC** | Underlying Layer-1 state/funding RPC required by all 3 `fnn` nodes. | `https://testnet.ckbapp.dev/` (backup: `https://testnet.ckb.dev/`) | `M1.1`–`M5.1` |
| **CKB Pudge Explorer** | Verify channel funding transactions and link clickable proofs in Receipt UI. | `https://pudge.explorer.nervos.org/` | `M1.1`, `M3.4`, `M5.2` |
| **Testnet `CKB` Funds (3 Nodes + JoyID)** | Minimum `99 CKB` reserve per channel side + funding + fees. Target `>= 2,000 CKB` per node (`>= 6,000 CKB` total local, same for EC2 prod) plus `>= 500 CKB` in JoyID if transferring `RUSD` out of JoyID. | [https://faucet.nervos.org/](https://faucet.nervos.org/) (limit: 300,000 CKB/month per `ckt` address) | `M1.1`, `M1.2`, `M5.1` |
| **Whitelisted `RUSD` UDT Script** | Stablecoin asset for Fiber multi-asset Hold Invoice channels. | `code_hash`: `0x1142755a044bf2ee358cba9f2da187ce928c91cd4dc8692ded0337efa677d21a`<br>`hash_type`: `type`<br>`args`: `0x878fcc6f1f08d48e87bb1c3b3d5083f23f8a39c5d5c764f253b55b998526439b` | `M1.2`, `M1.3`, `M2.1` |
| **Testnet `RUSD` Funds (+ JoyID Wallet)** | Fund `customer-fnn` and both agent nodes with `RUSD` (may require claiming via JoyID testnet wallet first, then transferring to `fnn` `ckt` addresses). | [https://testnet0815.stablepp.xyz/faucet](https://testnet0815.stablepp.xyz/faucet) + JoyID Testnet | `M1.1`, `M1.2`, `M5.1` |
| **Public Fiber Testnet Relays** | Multi-hop routing across real network nodes (paired with Kasa's 3-node inbound triangle). | `node1`: `02b6d4e3ab86a2ca2fad6fae0ecb2e1e559e0b911939872a90abdda6d20302be71`<br>`node2`: `0291a6576bd5a94bd74b27080a48340875338fff9f6d6361fe6b8db8d0d1912fcc`<br>Bootnodes from `config/testnet/config.yml` | `M1.2`, `M1.3`, `M4.1`, `M5.1` |
| **Corridor FX Rates (`IDR`/`NGN`/`PHP`)** | Deterministic configurable corridor reference rates + per-agent spreads (zero external FX API outage risk). | Local config in `crates/kasa-api` | `M2.3` |
| **Testnet `Cch` Hub (Optional Probe)** | Bitcoin Lightning <-> Fiber cross-chain swap hub. **Only enabled if live public testnet hub responds in `M1.3`; never mocked.** | Probed during `M1.3` | `M1.3` *(non-blocking)* |
