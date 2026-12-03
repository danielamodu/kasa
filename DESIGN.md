# DESIGN.md — Kasa Visual & Interaction Design System

> **Living Design Specification** — Synthesizes studied design references into concrete tokens, materials, typography, layout rhythm, and component rules for `apps/web` (landing page, `/`, `/agent`, `/demo`, `/receipts/[id]`).

---

## 1. Design North Star & Anti-Patterns

- **North Star:** **Apple Pay + Apple Wallet precision** applied to global stablecoin cash-out. The interface should feel like a trusted consumer financial instrument — calm, tactile, hardware-grade, and immediately legible in under 5 seconds.
- **Core Pillars:**
  1. **Clarity:** Every screen answers one primary question at a glance (how much I send, how much local fiat I get, and whether funds are safely locked or settled).
  2. **Deference:** Chrome, borders, and controls recede so live numbers, status, and actions command attention.
  3. **Depth:** Physical separation between the floating control/navigation layer (**Liquid Glass**) and the underlying content layer (elevated sheets and cards).
- **Explicit Anti-Patterns (Strictly Banned):**
  - Generic dark-mode neon-purple/cyan "Web3/AI slop" gradients and glowing drop shadows.
  - **Muddy unstyled glass-on-glass:** Liquid Glass State Cards must sit over a high-contrast fluted or ambient architectural backdrop (never flat grey-on-grey), using crisp `1px` specular edge rims (`rgba(255,255,255,0.22)`) to separate outer shell (`32px`) from concentric inner well (`22px`).
  - Exposing raw protocol jargon (`HTLC`, `TLC`, `secp256k1`, `pubkey`, `shannons`) in primary Customer controls (keep cryptographic telemetry cleanly tucked into `/receipts/[id]` and expandable proof drawers).
  - Unstable numeric layout shift during SSE updates or millisecond timers.

---

## 2. References Studied Log

| Date | Reference | Core Takeaways Absorbed |
|---|---|---|
| 2026-12-03 | [Apple Design](https://developer.apple.com/design/) | Editorial restraint, spacious negative space, high-contrast display hierarchy, hardware-inspired surface craft. |
| 2026-12-03 | [Apple Human Interface Guidelines (HIG)](https://developer.apple.com/design/human-interface-guidelines/) | Liquid Glass vs standard material separation, adaptive Light/Dark semantic color system, SF Pro Dynamic Type hierarchy, sparing semantic color. |
| 2026-12-03 | [Apple Design Resources](https://developer.apple.com/design/resources/) | Apple Pay sheet ergonomics, Live Activity status pills, Wallet Pass receipt geometry, uniform-weight SF Symbols discipline. |
| 2026-12-03 | **10-Role OKLCH Editorial Palette** *(User-supplied 10-card system)* | Unified warm editorial palette (`Paper 50`, `Stone`, `Slate`, `Graphite 900`, `Coral 500`, `Sky 500`, `Amber 400`, `Sage 500`, `Crimson 600`) with verified WCAG AA/AAA contrast and OKLCH hue harmony (`85°–89°` neutrals + `34°` Coral spark). |
| 2026-12-03 | [Increase](https://increase.com/) & [Topology](https://www.topology.vc/) | Editorial fintech authority: `1px` architectural hairline grids, generous breathing room, and **data-as-design** typographic metrics (`~60ms`, `0% Custody`, `3 Live Nodes`). |
| 2026-12-03 | [Jeton](https://www.jeton.com/), [Liquid](https://www.liquid.trade/), [Atoma](https://atoma.fi/), [Aave](https://aave.com/), [Titan](https://titan.com/) | Asymmetric hero pacing, high-trust fintech hierarchy, live liquidity telemetry tables, and thumb-height mobile floating Liquid Glass dock. |
| 2026-12-03 | Motion & Component Stack (`transitions.dev`, `beam.jakubantalik.com`, `gooey.jakubantalik.com`, `orbs.jakubantalik.com`, `metal.jakubantalik.com`, `animatedbuttons.colorion.co`, `kinetics.colorion.co`, `ui.shadcn.com`) | `border-beam` on active HTLC locks, `liquid-gooey` morphing segmented switch, `thinking-orbs` during Fiber routing, `metal-fx` cursor-reactive cryptographic seal, tactile CTA press/morph states, and Radix/shadcn headless accessibility customized into our system. |
| 2026-12-03 | **Aristide Benoist & Huy Phan** | Motion as narrative, expressive grotesque + serif-italic editorial contrast, live status metadata strips, and anti-template art direction. |
| 2026-12-03 | **Apple HIG Liquid Glass State Cards** *(User-supplied 3-card reference: Focus / Tasks / Controls)* | Smoked frosted-glass `32px` state shell over fluted ambient backdrop, `•••` handle + status pill, solid pill CTA + circular secondary button, concentric `22px` inner glass well, 3-segment thin progress bar, 3-column telemetry footer, bottom list fade mask, and pill slider/switches. |
| 2026-12-03 | [Ethena Pay](https://pay.ethena.fi) | Tonal unpredictability across scroll beats, sticky-scroll narrative chapters, and numbered step cards embedding live mini UI state previews (breaking generic SaaS symmetry). |
| 2026-12-03 | **Halftone Classical Architecture Prints** (`assets/`) | Pantheon Oculus (`hero-oculus.jpg`), Monochrome Athena (`dark-athena.jpg`), and Classical Arch Landscape (`arch-landscape.jpg`) backdrops paired with smoked Liquid Glass State Cards for refraction, negative-space framing, and monumental treasury permanence. |
| 2026-12-03 | **Editorial Layout & Architectural Footer Study** (`answerr`, `bird`, `Scribblit`) | 50/50 editorial hero split anchored by a bottom 3-metric strip, gallery-framed (`rounded-[28px]`) hero stage + quiet 1-line proof strip, high-contrast `Graphite 900` active expandable rows, and a monumental footer with vertical pinstripe tick-band, live `● All 3 Fiber nodes operational` status readout, and bottom-edge halftone architecture fading into `Paper 50`. |
| 2026-12-03 | [Mobbin](https://mobbin.com/discover/sites/latest) (Fintech) & [Godly](https://godly.website/?styles=%5B%22minimal%22%5D) (Minimal) | Live above-the-fold interactive instrument, strict 90/5/5 anti-slop color discipline, tabular precision, and intent-driven 3D spatial depth (`Lenis` + GPU `preserve-3d` without gimmick WebGL blobs). |

---

## 3. Materials & Concentric Geometry

### 3.1 Material Layer Discipline
- **Floating Control, Navigation & Active State Layer (`Liquid Glass`):**
  - Used for the sticky top navbar, segmented mode pills (`Cash Out | Cash In`), floating mobile dock, Live Activity pill, and **Liquid Glass State Cards** representing live interactive trade states (`Quote / Agent List`, `Locked In-Flight`, `Fiat Sent / Release`, `Routing Controls`).
  - Spec: `backdrop-filter: blur(24px) saturate(180%)`, crisp `1px` specular rim (`rgba(255, 255, 255, 0.22)` on dark/smoked glass, `var(--glass-border)` on light), subtle elevation shadow. Always stage Liquid Glass State Cards over a textured/fluted Graphite or contrasting Paper backdrop so refraction and depth read cleanly.
- **Editorial & Receipt Surfaces (Solid & Elevated Paper/Stone):**
  - Narrative sections, data tables (`EconomicsCompare`), and Thermal Receipts sit on crisp `Paper 50` / `Stone 50` / `White` surfaces with `1px solid #DAD6CD` (`Stone 200`) hairline dividers.

### 3.2 Concentric Radii Rule
Every nested container obeys `outerRadius = innerRadius + padding` so corners track harmoniously:

| Level | Component | Border Radius |
|---|---|---|
| **Outer State Shell** | Liquid Glass State Card, Split-Screen pane, Thermal Receipt container | `28px–32px` (`rounded-[32px]`) |
| **Inner Glass Well** | Concentric status readout / list container / slider well (`10px` inset) | `20px–22px` (`rounded-[22px]`) |
| **Nested Control** | Input well, metric badge, mini QR frame (`4px–8px` inset) | `12px` (`rounded-xl`) |
| **Action Controls** | Primary CTAs, circular icon buttons (`+`/`↻`), segmented switches, status pills | `9999px` (`rounded-full`) |

### 3.3 Backdrop Assets (`assets/` -> `apps/web/public/images/`)
- `assets/hero-oculus.jpg` — **Beat 1 Hero stage** behind the smoked Liquid Glass Cash-Out State Card (Pantheon coffered dome & oculus warm bronze/graphite halftone light shaft).
- `assets/dark-athena.jpg` — **Beat 2 (`Graphite 900` Dark Chapter)** backdrop behind the 3-step Liquid Glass cards (Athena bust anchored left, pure black halftone negative space on right).
- `assets/arch-landscape.jpg` — **Section 6 Monumental Footer** bottom-edge architectural silhouette fading seamlessly into `Paper 50` (cool slate halftone classical triumphal arch & cypress landscape on right, open negative space on left).
- `assets/logo-dark.png`, `assets/logo-light.png`, `assets/logo-vault.png` — Full `2000×2000` Canva-exported brand tiles (`Signature Dark`, `Editorial Light`, `Warm Vault Minimal`) for social cards, README, and OG/submission covers.
- `assets/logo-dark-mark.png`, `assets/logo-light-mark.png`, `assets/logo-vault-mark.png` — Tightly cropped `598×590` borderless emblem marks (zero outer canvas padding) for interchangeable navbar, Liquid Glass card headers, favicons, and thermal receipts.

---

## 4. Adaptive Color Tokens (Paper + Stone + Graphite + Coral)

Light mode is the **default canvas** — warm architectural paper paired with crisp Graphite ink and strictly semantic states (instantly separating Kasa from cold grey or neon dark-mode crypto templates). Adaptive Dark mode is supported via CSS custom properties.

### 4.1 The 90 / 5 / 5 Color Budget Rule
- **90% Warm Neutrals (`Paper` + `Stone` + `Slate` + `Graphite`):** Canvas, cards, hairline borders, typography, and **solid `Graphite 900` (`#1F1E1C`) primary CTA pills**.
- **~5% Brand Spark (`Coral 500`):** Reserved exclusively for the Kasa mark, active segmented-control accent, and live HTLC route pulse — **never spammed on every button, and never placed adjacent to `Crimson` error states**.
- **~5% Semantic States (`Sage`, `Amber`, `Crimson`, `Sky`):** Strictly functional feedback only.

### 4.2 Exact Verified Tokens (Hex + OKLCH)

| Token | Light Mode (Default) | Dark Mode | OKLCH / Contrast | Semantic Usage |
|---|---|---|---|---|
| `--bg-canvas` | `#F3F1EC` *(Paper 50)* | `#141413` | `oklch(95.8% 0.007 89)` | Warm editorial page canvas |
| `--surface-primary` | `#FFFFFF` *(or `#FBF6ED` Stone 50)* | `#1F1E1C` *(Graphite 900)* | — | Elevated Apple Pay sheet, cards, thermal receipt |
| `--surface-secondary` | `#EFEBE2` *(Stone 100)* | `#27241D` *(Stone 900)* | — | Recessed input wells, secondary panels |
| `--border-subtle` | `#DAD6CD` *(Stone 200)* | `#3D3A33` *(Stone 800)* | `oklch(87.7% 0.013 87)` | Hairline structural dividers & card borders |
| `--ink-primary` | `#1F1E1C` *(Graphite 900)* | `#F3F1EC` *(Paper 50)* | `oklch(23.5% 0.004 85)` · `16.7:1 AAA` | Headlines, primary amounts, key labels |
| `--ink-secondary` | `#6B6F76` *(Slate 600)* | `#9DA2A9` *(Slate 400)* | `oklch(54.1% 0.012 262)` · `5.0:1 AA` | Subtitles, FX breakdown, helper copy |
| `--ink-tertiary` | `#878683` *(Graphite 500)* | `#82868E` *(Slate 500)* | — | Timestamps, muted metadata |
| `--cta-primary-bg` | `#1F1E1C` *(Graphite 900)* | `#F3F1EC` *(Paper 50)* | `16.7:1 AAA` | Primary CTA pills (*Lock Funds*, *Release*) |
| `--cta-primary-ink` | `#F3F1EC` *(Paper 50)* | `#1F1E1C` *(Graphite 900)* | `16.3:1 AAA` | Primary CTA button text |
| `--brand-spark` | `#E2664B` *(Coral 500)* | `#E2664B` *(Coral 500)* | `oklch(65.7% 0.161 34)` · `5.5:1 AA` w/ Graphite | Brand mark, active indicator, live hop pulse (`#B1432C` Coral 600 hover/text) |
| `--glass-bg` | `rgba(243, 241, 236, 0.78)` | `rgba(31, 30, 28, 0.78)` | — | Liquid Glass nav & floating control pills |
| `--glass-border` | `rgba(255, 255, 255, 0.60)` | `rgba(255, 255, 255, 0.14)` | — | Specular edge highlight on Liquid Glass |
| `--status-settled` | `#445941` *(Sage 700)* / `#DEF2DB` *(Sage 100)* | `#6E8A6A` *(Sage 500)* | `oklch(60.3% 0.057 142)` · `4.8:1 AA` | *Cryptographically Locked*, *Settled (~60ms)*, *SHA-256 Match* |
| `--status-pending` | `#906102` *(Amber 600)* / `#FFE7C7` *(Amber 100)* | `#E0A23A` *(Amber 400)* | `oklch(75.4% 0.137 76)` · `8.3:1 AAA` w/ Graphite | *Awaiting Fiat Transfer*, countdowns |
| `--status-rejected` | `#C23B3B` *(Crimson 600)* / `#FFE4E1` *(Crimson 100)* | `#D95450` *(Crimson 500)* | `oklch(55.1% 0.172 25)` · `5.3:1 AA` w/ White | *Unauthorized Settle Rejected*, tampering blocked, errors |
| `--telemetry-info` | `#3071A1` *(Sky 600)* / `#D8EEFE` *(Sky 100)* | `#4C93C9` *(Sky 500)* | `oklch(64.0% 0.108 244)` · `5.6:1 AA` w/ Graphite | Fiber route telemetry & multi-hop metrics |

---

## 5. Typography & Tabular Numerals

- **Font Stacks (Loaded via `next/font/google` — Cross-Platform Consistent):**
  - **Primary UI, Numerals & Liquid Glass State Cards:** `Geist` (`100–900` variable, OFL 1.1) — delivers Apple SF Pro-grade geometric clarity inside Liquid Glass cards while avoiding ugly Windows Segoe UI fallback on judges' laptops.
  - **Editorial Display / Hero Italic Accent (Huy Phan / Topology contrast):** `Fraunces` (`100–900` variable, OFL 1.1, optical sizing + italic) — used strictly on 1–2 punchline words in the Hero headline (e.g., *"Without **trusting anyone.**"*) and editorial section anchors on `Paper 50`.
  - **Cryptographic / Telemetry Mono:** `Geist Mono` — restricted strictly to `payment_hash`, `preimage`, invoice strings, outpoints, and ms timings, using proper minus signs `−`.
- **Scale & Hierarchy:**
  - **Hero Display:** `48px–64px`, weight `600–700`, tracking `-0.03em`, line-height `1.05`.
  - **Section Title:** `28px–36px`, weight `600`, tracking `-0.02em`, line-height `1.15`.
  - **Sheet Amount Readout:** `36px–44px`, weight `600`, tracking `-0.025em`.
  - **Body:** `17px` default (`line-height: 1.47`), minimum UI micro-label `12px` (`weight: 500`, never ultra-thin/light weights on small text).
- **Tabular Numerals (Mandatory):**
  - Apply `font-variant-numeric: tabular-nums` to **all** currency inputs, FX quotes, live channel liquidity bars, countdown timers, and millisecond latency badges so numbers align vertically and never jitter during live SSE ticks.

---

## 6. Iconography, Motion & Component Patterns

### 6.1 Iconography (SF Symbols Discipline)
- Use clean, uniform-stroke icons (`lucide-react` at consistent `1.75px` stroke weight) with hierarchical opacity (`100%` primary symbol, `65%` secondary detail) — avoid mismatched multi-style illustration packs.

### 6.2 Motion & Micro-Interaction Spec
- **Spring Curve:** `cubic-bezier(0.22, 1, 0.36, 1)` (`220ms–320ms`) for sheet transitions, segmented pill slides, and shared-layout transitions (`Quote -> Locked Glass Box -> Thermal Receipt`).
- **Active Hold-Invoice Border Beam (`border-beam`):** A restrained `1.5px` animated hairline border beam (`Coral 500` -> `Sage 500`) runs **exclusively** around the Liquid Glass State Card actively holding an in-flight HTLC (`LOCKED_IN_FLIGHT`) so users feel the cryptographic lock without neon clutter.
- **Liquid Morph Switch (`liquid-gooey`):** Organic gooey morph transition on the `Cash Out | Cash In` segmented toggle and floating Live Activity pill.
- **Routing Pulse (`thinking-orbs`):** Subtle organic orb indicator while `lock_hold_invoice` confirms HTLC arrival across Fiber hops.
- **Cryptographic Metal Seal (`metal-fx`):** Brushed-metal, cursor-light-tracking **SHA-256 VERIFIED** seal badge on settled Thermal Receipts.
- **Tactile CTA Morph (`animatedbuttons.colorion.co`):** Primary solid pill CTAs compress subtly (`scale(0.985)`) on press, morph cleanly into an inline progress ring during the ~60ms lock, and resolve with a crisp `Sage` checkmark.
- **Thumb-Height Mobile Floating Dock (`jeton.com` + Apple HIG):** On mobile viewports, a bottom Liquid Glass floating pill switches cleanly between `Desk`, `Agent`, and `Demo`.
- **3D Spatial Transitions (60fps GPU-Accelerated — `Lenis` + Framer Motion + `perspective(1200px)` / `preserve-3d`):**
  1. **Hero 3D Parallax Stage (`Beat 1`):** Cursor-tracked `±6deg` 3D tilt (`translateZ`) on the smoked Liquid Glass State Card over `assets/hero-oculus.jpg`, with a dynamic specular light rim shifting across its `1px` glass border.
  2. **Scroll-Scrubbed 3D Card Stack (`Beat 2`):** Scroll-linked `rotateX`, `scale`, and `translateZ` depth stacking across `01 Lock -> 02 Fiat -> 03 Release` inside the `Graphite 900` chapter over `assets/dark-athena.jpg`.
  3. **3D Spatial Settlement Morph (`/` & `/demo`):** Crisp 3D flip/morph from the locked Liquid Glass card into the perforated Thermal Cryptographic Receipt + `metal-fx` **SHA-256 VERIFIED** seal upon ~60ms `preimage` release.
  4. **Inertial Smooth Scroll (`Lenis`) + Shared-Element Page Transitions:** Momentum scrolling across editorial beats and route switches, staying 60fps without heavy WebGL overhead.
- **Accessibility:** All transitions, 3D perspective transforms, `Lenis` smoothing, and shader/beam effects honor `prefers-reduced-motion: reduce`.

### 6.3 Signature Component Patterns
- **Liquid Glass State Card Anatomy (3-Card Reference Standard):**
  Used for the interactive trade widget on `/`, `/agent`, and `/demo` staged against a subtle fluted/ambient Graphite or warm Paper backdrop:
  1. **Top Bar:** Centered `•••` drag/handle dots + compact translucent micro-status pill (e.g., `RUSD Locked · Step 2 of 3`).
  2. **Action Header:** High-contrast solid pill CTA (`Lock 25 RUSD` / `Release Funds`) paired beside a circular translucent icon action button (`+` new trade / `↻` reset / cancel).
  3. **Concentric Inner Glass Well (`22px` radius, `1px` inner rim):**
     - *Active Lock / Settlement State (`Focus` card pattern):* Uppercase micro-eyebrow (`LOCKED IN-FLIGHT`), oversized centered `tabular-nums` anchor (`25.00 RUSD` or `62ms`), **3-segment thin horizontal progress bar** (`Lock -> Fiat -> Release`), hairline divider, and **3-column compact telemetry footer** (`~62ms LOCK` · `2 HOPS` · `0% CUSTODY`).
     - *Agent / Corridor List State (`Tasks` card pattern):* Clean rows with circular play/select action buttons and a subtle bottom fade mask (`mask-image: linear-gradient(...)`) for scrollable lists.
     - *Routing & Amount Controls State (`Living room` card pattern):* Tactile full-pill amount slider + high-contrast toggle switches (`Multi-Part Routing`, `Trampoline`, `Auto-Rebalance`).
- **3-Tier Card Hierarchy (`liquid.trade` / `titan.com` / `aave.com`):** Anchor Metric (`36px–44px` bold) -> Contextual FX/Liquidity (`15px` Slate) -> Focal Solid Pill CTA (never 6-badge clutter).
- **Wallet Pass / Thermal Receipt (`/receipts/[id]`):** Elevated `28px`-radius `Paper 50` / `White` pass card with perforated hairline divider separating human summary (Corridor, Fiat Received, Speed + `metal-fx` verified seal) from the collapsible cryptographic audit block (`payment_hash`, `preimage`, local `Re-verify Hash` button, and Pudge Explorer links).

---

## 7. Landing Page & Core Surface Blueprint

### 7.1 Architectural Grid & Component Primitives
- **Editorial Hairline Grid (`increase.com` + `topology.vc`):** Sections sit on the `Paper 50` (`#F3F1EC`) canvas separated by crisp `1px solid #DAD6CD` (`Stone 200`) structural borders, wide breathing room (`py-20`–`py-28`), and oversized **data-as-design** typographic numerals (`~60ms`, `0% Custody`, `3 Live Nodes`).
- **Headless Accessibility (`ui.shadcn.com`):** Dialogs, drawers, segmented tabs, tooltips, and focus traps use Radix/shadcn primitives, **100% custom-styled** into our Paper/Stone/Graphite/Coral tokens (zero default shadcn look).

### 7.2 Six-Section Landing Architecture — Alternating Tonal Rhythm (`Paper 50 -> Graphite 900 -> Paper 50`)
1. **Liquid Glass Floating Navbar:** Kasa wordmark + `Coral 500` spark dot, clean links (`Cash Desk`, `Agent Terminal`, `Split-Screen Demo`, `Proofs`), Light/Dark toggle, and solid `Graphite 900` *"Try Live Demo"* pill.
2. **Beat 1 — Asymmetrical 50/50 Hero (`Paper 50` Editorial Light):**
   - *Left Column:* Tight-tracked `Geist` + `Fraunces` italic headline (*"Cash out stablecoins in 60ms. Without **trusting anyone.**"*) + 10-second pitch + dual action pills (*Open Cash Desk* & *Watch 60ms Split-Screen Demo*), anchored at the bottom by a **3-metric strip** (`~60ms` Finality · `0%` Custody · `3` Live Nodes).
   - *Right Column:* A `rounded-[28px]` gallery-framed `assets/hero-oculus.jpg` Pantheon dome & oculus halftone stage hosting the floating smoked **Liquid Glass State Card** wired directly to real testnet agent quotes (`RUSD -> IDR / NGN / PHP`).
   - *Hero Proof Strip:* Quiet 1-line horizontal proof ticker directly beneath the hero split (`0% Custodial Escrow · ~60ms Hold Invoices · Live on CKB Pudge · Client-Side SHA-256`).
3. **Beat 2 — How the 60ms Glass Box Works (`Graphite 900` Cinematic Dark Chapter, `pay.ethena.fi` rhythm):**
   - Sudden dramatic tonal drop to deep `Graphite 900` (`#1F1E1C`) over `assets/dark-athena.jpg` (Athena anchored left, pure black halftone negative space right), featuring a sticky-scroll narrative with numbered step cards (`01 Lock · 02 Fiat · 03 Release`), each embedding a live mini **Liquid Glass State preview** (Lock state, Tasks/Agents list, Controls), plus a crisp Scam-Protection callout proving an unrevealed `preimage` makes theft mathematically impossible.
4. **Beat 3 — Live Competing Corridors & Economics Ledger (Snaps back to `Paper 50` Broadsheet):**
   - Data-as-design comparison table with `1px` `Stone 200` hairline rules pulling real measured Fiber latencies from `/api/metrics/proofs` against CKB/ETH L1, Custodial P2P, and Wise across `IDR`, `NGN`, and `PHP`. Expandable corridor detail / FAQ rows flip cleanly into deep `Graphite 900` (`#1F1E1C`) with light ink when active.
5. **Live Fiber Testnet Proof Strip & Thermal Receipt Preview (`Paper 50`):**
   - Interactive 3-node route map preview (`Customer <-> Jakarta / Lagos <-> Public Relays`), live `PROOF_REPORT.json` p50/p95 ms badges, clickable CKB Pudge Explorer outpoints, and a sample perforated Thermal Receipt featuring the cursor-reactive `metal-fx` **SHA-256 VERIFIED** seal.
6. **Monumental Architectural Footer (`answerr` cadence on `Paper 50`):**
   - Top vertical hairline pinstripe tick-band separating a centered `Fraunces` closing CTA + dual action pills (*Open Cash Desk* / *Watch Demo*).
   - 3-column minimal navigation (`Platform`, `Corridors`, `Proofs`), live `● All 3 Fiber nodes operational` status readout (wired to `/api/health`), GitHub / CKBoost / CKB Pudge Explorer links, and Light/Dark theme switch.
   - Anchored along the bottom edge by `assets/arch-landscape.jpg` rising seamlessly out of the `Paper 50` canvas.
