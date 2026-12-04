"use client";

import { motion, useReducedMotion, useScroll, useTransform } from "framer-motion";
import {
  ArrowRight,
  ChevronDown,
  Lock,
  Moon,
  ShieldAlert,
  ShieldCheck,
  Sun,
} from "lucide-react";
import Link from "next/link";
import React, { useEffect, useRef, useState } from "react";
import { CkbWalletPanel } from "@/components/CkbWalletPanel";
import { LiquidGlassDesk } from "@/components/LiquidGlassDesk";
import { useKasaTheme } from "@/components/Providers";
import { getHealth, getProofMetrics, type HealthResponse } from "@/lib/api-client";
import type { ProofMetrics } from "@/lib/api-types.generated";

const CORRIDOR_ROWS = [
  {
    code: "IDR",
    title: "Indonesia · BRILink & Instant Bank",
    desk: "Jakarta Cash Desk (Primary)",
    rate: "16,250 IDR / CKB",
    spread: "0.35%",
    kasaTime: "~60ms Hold Lock",
    legacyTime: "15–45 min custodial freeze risk",
    note: "Customer holds the 32-byte preimage locally in WebCrypto until BCA / BRILink settlement clears. Zero centralized escrow.",
  },
  {
    code: "NGN",
    title: "Nigeria · NIP Instant Transfer",
    desk: "Lagos Liquidity Desk (Primary)",
    rate: "1,610 NGN / CKB",
    spread: "0.40%",
    kasaTime: "~60ms Hold Lock",
    legacyTime: "2–4 days Wise / P2P disputes",
    note: "Supports both NGN cash-out and bidirectional NGN -> CKB/RUSD cash-in, automatically rebalancing Lagos <-> Jakarta liquidity.",
  },
  {
    code: "PHP",
    title: "Philippines · InstaPay & GCash",
    desk: "Jakarta & Lagos Competing Desks",
    rate: "58.40 PHP / CKB",
    spread: "0.35%",
    kasaTime: "~60ms Hold Lock",
    legacyTime: "1–3 days wire + $18 fee",
    note: "Competing local desks quote overlapping PHP spreads with automatic smart-liquidity fallback across the 3-node triangle.",
  },
];

function ScrollStepCard({
  index,
  stepNum,
  title,
  subtitle,
  badge,
  previewMetric,
  previewCaption,
  progress,
}: {
  index: number;
  stepNum: string;
  title: string;
  subtitle: string;
  badge: string;
  previewMetric: string;
  previewCaption: string;
  progress: ReturnType<typeof useScroll>["scrollYProgress"];
}) {
  const prefersReduced = useReducedMotion();
  const start = index * 0.22;
  const end = start + 0.35;
  const rotateX = useTransform(progress, [start, end], [10, 0]);
  const scale = useTransform(progress, [start, end], [0.95, 1]);
  const y = useTransform(progress, [start, end], [28, 0]);

  return (
    <motion.div
      style={
        prefersReduced
          ? undefined
          : {
              rotateX,
              scale,
              y,
              transformPerspective: 1200,
            }
      }
      className="smoked-glass-shell rounded-[32px] p-6 sm:p-7 text-[#F3F1EC] grid md:grid-cols-[1.2fr_0.9fr] gap-6 items-center"
    >
      <div className="space-y-3">
        <div className="flex items-center gap-3">
          <span className="font-mono-telemetry text-xs px-2.5 py-1 rounded-full bg-[#E2664B]/20 text-[#E2664B] border border-[#E2664B]/35">
            {stepNum}
          </span>
          <span className="text-xs uppercase tracking-[0.12em] text-white/55">
            {badge}
          </span>
        </div>
        <h3 className="text-2xl sm:text-3xl font-semibold tracking-tight">
          {title}
        </h3>
        <p className="text-sm sm:text-base text-white/70 leading-relaxed">
          {subtitle}
        </p>
      </div>

      {/* Concentric Mini Liquid Glass Preview */}
      <div className="smoked-glass-well rounded-[22px] p-5 space-y-3">
        <div className="flex items-center justify-between text-[11px] text-white/55">
          <span>•••</span>
          <span className="px-2.5 py-0.5 rounded-full bg-white/10 text-white/80">
            Live Fiber State
          </span>
        </div>
        <div className="text-2xl sm:text-3xl font-semibold tabular-nums">
          {previewMetric}
        </div>
        <div className="h-1 w-full rounded-full bg-white/10 overflow-hidden">
          <div
            className="h-full bg-[#E2664B] rounded-full"
            style={{ width: `${((index + 1) / 3) * 100}%` }}
          />
        </div>
        <div className="text-xs text-white/60">{previewCaption}</div>
      </div>
    </motion.div>
  );
}

export default function HomePage() {
  const { theme, toggleTheme } = useKasaTheme();
  const prefersReduced = useReducedMotion();
  const stackRef = useRef<HTMLDivElement>(null);
  const { scrollYProgress } = useScroll({
    target: stackRef,
    offset: ["start end", "end start"],
  });

  const [metrics, setMetrics] = useState<ProofMetrics>({
    source: "m1_3_baseline",
    totalCycles: 3,
    successfulCycles: 3,
    avgLockLatencyMs: 57,
    p95LockLatencyMs: 206,
    avgSettleLatencyMs: 1.5,
    p95SettleLatencyMs: 2,
    adversarialPassed: 2,
    adversarialTotal: 10,
    updatedAt: 0,
  });
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [expandedCorridor, setExpandedCorridor] = useState<string>("IDR");

  useEffect(() => {
    getProofMetrics()
      .then(setMetrics)
      .catch(() => {});
    getHealth()
      .then(setHealth)
      .catch(() => {});
  }, []);

  const onlineNodes = health?.nodes.filter((n) => n.online).length ?? 3;
  const allOperational = health ? health.status === "ok" : true;

  return (
    <div className="min-h-screen flex flex-col">
      {/* 1. Floating Liquid Glass Navbar */}
      <header className="sticky top-4 z-50 px-4 sm:px-8">
        <nav className="max-w-6xl mx-auto liquid-glass-nav rounded-full px-4 sm:px-6 h-14 flex items-center justify-between gap-4">
          <Link href="/" className="flex items-center gap-2.5 shrink-0">
            <img
              src={
                theme === "dark"
                  ? "/images/logo-dark-mark.png"
                  : "/images/logo-light-mark.png"
              }
              alt="Kasa"
              className="w-7 h-7 rounded-md object-cover"
            />
            <span className="font-semibold tracking-tight text-base">
              kasa
            </span>
            <span className="w-1.5 h-1.5 rounded-full bg-[#E2664B]" />
          </Link>

          <div className="hidden md:flex items-center gap-6 text-sm text-[var(--ink-secondary)]">
            <a href="#cash-desk" className="hover:text-[var(--ink-primary)] transition">
              Cash Desk
            </a>
            <Link href="/agent" className="hover:text-[var(--ink-primary)] transition">
              Agent Terminal
            </Link>
            <Link href="/demo" className="hover:text-[var(--ink-primary)] transition">
              Split-Screen Demo
            </Link>
            <a href="#proofs" className="hover:text-[var(--ink-primary)] transition">
              Proofs
            </a>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={toggleTheme}
              aria-label="Toggle Light/Dark theme"
              className="w-9 h-9 rounded-full border border-[var(--border-subtle)] bg-[var(--surface-primary)] flex items-center justify-center hover:opacity-80 transition"
            >
              {theme === "dark" ? (
                <Sun className="w-4 h-4" strokeWidth={1.75} />
              ) : (
                <Moon className="w-4 h-4" strokeWidth={1.75} />
              )}
            </button>
            <Link
              href="/demo"
              className="px-4 py-2 rounded-full text-xs font-semibold bg-[var(--cta-primary-bg)] text-[var(--cta-primary-ink)] hover:opacity-90 active:scale-[0.985] transition"
            >
              Try 60ms Demo
            </Link>
          </div>
        </nav>
      </header>

      {/* 2. Beat 1 — Asymmetrical 50/50 Hero (Paper 50) */}
      <section
        id="cash-desk"
        className="px-4 sm:px-8 pt-10 sm:pt-14 pb-12 max-w-6xl mx-auto w-full"
      >
        <div className="grid lg:grid-cols-2 gap-10 lg:gap-12 items-stretch">
          {/* Left Column */}
          <div className="flex flex-col justify-between py-2 space-y-10">
            <div className="space-y-6">
              <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full border border-[var(--border-subtle)] bg-[var(--surface-primary)] text-xs font-medium text-[var(--ink-secondary)]">
                <span className="w-2 h-2 rounded-full bg-[#E2664B]" />
                Nervos Fiber Network · CKB Pudge Testnet
              </div>

              <h1 className="text-4xl sm:text-5xl lg:text-[58px] font-semibold tracking-[-0.03em] leading-[1.04]">
                Cash out stablecoins in{" "}
                <span className="tabular-nums">60ms</span>.{" "}
                <span className="block mt-1">
                  Without{" "}
                  <span className="font-serif-editorial italic font-normal text-[#B1432C]">
                    trusting anyone.
                  </span>
                </span>
              </h1>

              <p className="text-base sm:text-[17px] text-[var(--ink-secondary)] leading-[1.5] max-w-lg">
                &ldquo;Binance P2P without Binance.&rdquo; Lock CKB or RUSD inside a
                cryptographic Hold Invoice glass box across competing local desks in{" "}
                <strong className="font-medium text-[var(--ink-primary)]">
                  Indonesia, Nigeria, and the Philippines
                </strong>
                —zero custodial escrow, zero L1 block wait, zero scam risk.
              </p>

              <div className="flex flex-wrap items-center gap-3 pt-1">
                <Link
                  href="/demo"
                  className="px-6 py-3 rounded-full text-sm font-semibold bg-[var(--cta-primary-bg)] text-[var(--cta-primary-ink)] inline-flex items-center gap-2 hover:opacity-90 active:scale-[0.985] transition"
                >
                  Watch 60ms Split-Screen Demo
                  <ArrowRight className="w-4 h-4" strokeWidth={1.75} />
                </Link>
                <Link
                  href="/agent"
                  className="px-6 py-3 rounded-full text-sm font-medium border border-[var(--border-subtle)] bg-[var(--surface-primary)] hover:bg-[var(--surface-secondary)] transition"
                >
                  Open Agent Terminal
                </Link>
              </div>
            </div>

            {/* Bottom 3-Metric Strip (bird layout anchor) */}
            <div className="grid grid-cols-3 gap-4 pt-6 border-t border-[var(--border-subtle)]">
              <div>
                <div className="text-2xl sm:text-3xl font-semibold tabular-nums">
                  ~{Math.round(metrics.avgLockLatencyMs)}ms
                </div>
                <div className="text-xs text-[var(--ink-secondary)] mt-0.5">
                  Measured HTLC Finality
                </div>
              </div>
              <div>
                <div className="text-2xl sm:text-3xl font-semibold tabular-nums">
                  0%
                </div>
                <div className="text-xs text-[var(--ink-secondary)] mt-0.5">
                  Custodial Escrow
                </div>
              </div>
              <div>
                <div className="text-2xl sm:text-3xl font-semibold tabular-nums">
                  {onlineNodes}
                </div>
                <div className="text-xs text-[var(--ink-secondary)] mt-0.5">
                  Live Fiber Nodes
                </div>
              </div>
            </div>
          </div>

          {/* Right Column: Gallery-Framed Pantheon Oculus Stage + 3D Liquid Glass State Card */}
          <div className="relative rounded-[28px] overflow-hidden border border-[var(--border-subtle)] p-4 sm:p-7 flex items-center justify-center min-h-[540px] bg-[#1F1E1C]">
            <img
              src="/images/hero-oculus.jpg"
              alt="Pantheon coffered dome halftone backdrop"
              className="absolute inset-0 w-full h-full object-cover opacity-85 scale-[1.03]"
            />
            <div
              className="absolute inset-0"
              style={{
                background:
                  "radial-gradient(circle at 30% 20%, rgba(226,102,75,0.12), rgba(20,20,19,0.58) 70%)",
              }}
            />
            <div className="relative z-10 w-full">
              <LiquidGlassDesk />
            </div>
          </div>
        </div>

        {/* Quiet 1-Line Hero Proof Ticker */}
        <div className="mt-8 pt-5 border-t border-[var(--border-subtle)] flex flex-wrap items-center justify-center gap-x-8 gap-y-2 text-xs text-[var(--ink-secondary)]">
          <span className="inline-flex items-center gap-1.5">
            <ShieldCheck className="w-3.5 h-3.5 text-[#445941]" />
            0% Custodial Escrow
          </span>
          <span>•</span>
          <span className="tabular-nums">
            ~{Math.round(metrics.avgLockLatencyMs)}ms Hold Invoices
          </span>
          <span>•</span>
          <span>Live on CKB Pudge Testnet</span>
          <span>•</span>
          <span>Client-Side WebCrypto SHA-256</span>
        </div>
      </section>

      {/* 3. Beat 2 — How the 60ms Glass Box Works (Graphite 900 Dark Chapter + 3D Scroll Stack) */}
      <section
        ref={stackRef}
        className="relative bg-[#1F1E1C] text-[#F3F1EC] py-24 sm:py-28 px-4 sm:px-8 overflow-hidden border-y border-[#3D3A33]"
      >
        <img
          src="/images/dark-athena.jpg"
          alt="Monochrome halftone Athena backdrop"
          className="absolute left-0 top-0 h-full w-auto max-w-none object-cover opacity-35 pointer-events-none select-none"
        />
        <div
          className="absolute inset-0 pointer-events-none"
          style={{
            background:
              "linear-gradient(90deg, rgba(31,30,28,0.35) 0%, rgba(31,30,28,0.88) 45%, rgba(31,30,28,0.96) 100%)",
          }}
        />

        <div className="relative z-10 max-w-5xl mx-auto space-y-12">
          <div className="max-w-2xl space-y-4">
            <div className="text-xs font-medium uppercase tracking-[0.14em] text-[#E2664B]">
              How the 60ms Glass Box Works
            </div>
            <h2 className="text-3xl sm:text-5xl font-semibold tracking-[-0.025em] leading-[1.08]">
              Lock funds inside a{" "}
              <span className="font-serif-editorial italic font-normal">
                mathematical vault
              </span>{" "}
              only your receipt can open.
            </h2>
            <p className="text-sm sm:text-base text-white/70 leading-relaxed">
              Unlike WhatsApp OTC or centralized exchanges, neither Kasa nor the
              cash desk ever touches your release key until fiat arrives in your bank.
            </p>
          </div>

          <div className="space-y-6">
            <ScrollStepCard
              index={0}
              stepNum="01"
              badge="Lock"
              title="Browser holds the key; Fiber locks the invoice"
              subtitle="Your browser generates a random 32-byte secret locally and sends only its SHA-256 hash. Customer-fnn verifies the invoice via parse_invoice and locks an HTLC in ~60ms."
              previewMetric="~57ms LOCK"
              previewCaption="Preimage stays 100% inside browser WebCrypto + localStorage."
              progress={scrollYProgress}
            />
            <ScrollStepCard
              index={1}
              stepNum="02"
              badge="Fiat Handoff"
              title="Agent sends local cash with cryptographic certainty"
              subtitle="Because the desk sees funds provably locked to your hash on Fiber, they transfer IDR, NGN, or PHP instantly—no platform middleman, no chargeback deadlock."
              previewMetric="0% CUSTODY"
              previewCaption="Agent submits bank reference (BRI / GTB / GCash) over live SSE."
              progress={scrollYProgress}
            />
            <ScrollStepCard
              index={2}
              stepNum="03"
              badge="Release"
              title="Tap Release or scan QR to settle in ~2ms"
              subtitle="Revealing your preimage (or letting the desk scan your Release QR) settles the Hold Invoice atomically via settle_invoice—then flips straight into a verifiable SHA-256 receipt."
              previewMetric="~2ms SETTLE"
              previewCaption="Full CKB Pudge outpoint + local WebCrypto verification."
              progress={scrollYProgress}
            />
          </div>

          {/* Scam-Protection Callout */}
          <div className="rounded-[24px] border border-[#E2664B]/40 bg-[#27241D]/85 backdrop-blur-md p-6 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
            <div className="flex items-start gap-3.5">
              <div className="w-10 h-10 rounded-full bg-[#C23B3B]/25 border border-[#C23B3B]/50 flex items-center justify-center shrink-0">
                <ShieldAlert className="w-5 h-5 text-[#F07B77]" strokeWidth={1.75} />
              </div>
              <div className="space-y-1">
                <div className="text-sm font-semibold">
                  Mathematically Immune to Rogue-Agent Theft
                </div>
                <p className="text-xs sm:text-sm text-white/70">
                  Even if an operator tries calling <code className="font-mono-telemetry text-[#F3F1EC]">settle_invoice</code> with a forged secret while funds are locked, <code className="font-mono-telemetry text-[#F3F1EC]">fnn v0.10.1</code> rejects it at the protocol level (<code className="font-mono-telemetry text-[#F07B77]">Hash mismatch</code>).
                </p>
              </div>
            </div>
            <Link
              href="/demo"
              className="px-5 py-2.5 rounded-full bg-[#F3F1EC] text-[#1F1E1C] text-xs font-semibold shrink-0 hover:bg-white transition text-center"
            >
              Test Live Attack Proof
            </Link>
          </div>
        </div>
      </section>

      {/* 4. Beat 3 — Live Competing Corridors & Economics Broadsheet (Paper 50) */}
      <section
        id="proofs"
        className="px-4 sm:px-8 py-24 max-w-6xl mx-auto w-full space-y-14"
      >
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-6 pb-8 border-b border-[var(--border-subtle)]">
          <div className="space-y-3 max-w-xl">
            <div className="text-xs font-medium uppercase tracking-[0.14em] text-[#B1432C]">
              Live Economics & Corridor Ledger
            </div>
            <h2 className="text-3xl sm:text-4xl font-semibold tracking-[-0.02em]">
              Sub-second Fiber settlement vs legacy rails.
            </h2>
          </div>
          <div className="flex items-center gap-6 tabular-nums">
            <div>
              <div className="text-2xl font-semibold">
                {metrics.avgLockLatencyMs.toFixed(1)}ms
              </div>
              <div className="text-xs text-[var(--ink-secondary)]">
                Avg Lock ({metrics.source})
              </div>
            </div>
            <div className="h-8 w-px bg-[var(--border-subtle)]" />
            <div>
              <div className="text-2xl font-semibold">
                {metrics.avgSettleLatencyMs.toFixed(1)}ms
              </div>
              <div className="text-xs text-[var(--ink-secondary)]">
                Avg Settle
              </div>
            </div>
          </div>
        </div>

        {/* High-Contrast Expandable Corridor Rows (bird pattern) */}
        <div className="divide-y divide-[var(--border-subtle)] border-y border-[var(--border-subtle)]">
          {CORRIDOR_ROWS.map((row) => {
            const isOpen = expandedCorridor === row.code;
            return (
              <div
                key={row.code}
                className={`transition-colors duration-200 ${
                  isOpen
                    ? "bg-[#1F1E1C] text-[#F3F1EC]"
                    : "bg-transparent hover:bg-[var(--surface-secondary)]/60"
                }`}
              >
                <button
                  type="button"
                  onClick={() =>
                    setExpandedCorridor(isOpen ? "" : row.code)
                  }
                  className="w-full px-5 sm:px-7 py-5 flex flex-wrap items-center justify-between gap-4 text-left"
                >
                  <div className="flex items-center gap-4 min-w-[220px]">
                    <span
                      className={`font-mono-telemetry text-xs px-2.5 py-1 rounded-full ${
                        isOpen
                          ? "bg-[#E2664B] text-white"
                          : "bg-[var(--surface-secondary)] text-[var(--ink-primary)]"
                      }`}
                    >
                      {row.code}
                    </span>
                    <div>
                      <div className="font-semibold text-base">{row.title}</div>
                      <div
                        className={`text-xs ${
                          isOpen ? "text-white/65" : "text-[var(--ink-secondary)]"
                        }`}
                      >
                        {row.desk}
                      </div>
                    </div>
                  </div>

                  <div className="flex items-center gap-6 sm:gap-10 tabular-nums text-sm">
                    <div>
                      <div className="font-semibold">{row.rate}</div>
                      <div
                        className={`text-[11px] ${
                          isOpen ? "text-white/55" : "text-[var(--ink-secondary)]"
                        }`}
                      >
                        Spread {row.spread}
                      </div>
                    </div>
                    <div className="hidden sm:block">
                      <div className="font-semibold text-[#6E8A6A]">
                        {row.kasaTime}
                      </div>
                      <div
                        className={`text-[11px] ${
                          isOpen ? "text-white/55" : "text-[var(--ink-secondary)]"
                        }`}
                      >
                        vs {row.legacyTime}
                      </div>
                    </div>
                    <ChevronDown
                      className={`w-4 h-4 transition-transform ${
                        isOpen ? "rotate-180" : ""
                      }`}
                    />
                  </div>
                </button>

                {isOpen && (
                  <div className="px-5 sm:px-7 pb-6 pt-1 text-sm text-white/75 flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-t border-white/10">
                    <p className="max-w-2xl leading-relaxed">{row.note}</p>
                    <a
                      href="#cash-desk"
                      className="inline-flex items-center gap-1.5 text-xs font-semibold text-[#E2664B] hover:underline shrink-0"
                    >
                      Quote {row.code} in Cash Desk <ArrowRight className="w-3.5 h-3.5" />
                    </a>
                  </div>
                )}
              </div>
            );
          })}
        </div>

        {/* Comparison Broadsheet */}
        <div className="rounded-[28px] border border-[var(--border-subtle)] bg-[var(--surface-primary)] overflow-hidden">
          <div className="px-6 py-4 border-b border-[var(--border-subtle)] flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-[0.12em] text-[var(--ink-secondary)]">
              Settlement Rail Comparison
            </span>
            <span className="text-xs text-[var(--ink-secondary)]">
              0% Platform Custody
            </span>
          </div>
          <div className="overflow-x-auto">
            <table className="w-full text-sm text-left">
              <thead className="border-b border-[var(--border-subtle)] text-xs text-[var(--ink-secondary)]">
                <tr>
                  <th className="py-3.5 px-6 font-medium">Rail</th>
                  <th className="py-3.5 px-6 font-medium">Settlement Time</th>
                  <th className="py-3.5 px-6 font-medium">Custodial Risk</th>
                  <th className="py-3.5 px-6 font-medium">On-Chain Gas</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-subtle)] tabular-nums">
                <tr className="bg-[var(--surface-stone)] font-medium">
                  <td className="py-4 px-6 flex items-center gap-2">
                    <Lock className="w-3.5 h-3.5 text-[#E2664B]" />
                    Kasa on Fiber Hold Invoice
                  </td>
                  <td className="py-4 px-6 text-[var(--status-settled-ink)]">
                    ~{Math.round(metrics.avgLockLatencyMs)}ms lock /{" "}
                    {metrics.avgSettleLatencyMs.toFixed(1)}ms settle
                  </td>
                  <td className="py-4 px-6">None (Client Preimage)</td>
                  <td className="py-4 px-6">0 L1 tx per trade</td>
                </tr>
                <tr>
                  <td className="py-4 px-6 text-[var(--ink-secondary)]">
                    L1 Smart Contract Escrow
                  </td>
                  <td className="py-4 px-6">12s – 3 min</td>
                  <td className="py-4 px-6">None (Public L1)</td>
                  <td className="py-4 px-6">2 L1 txs + gas</td>
                </tr>
                <tr>
                  <td className="py-4 px-6 text-[var(--ink-secondary)]">
                    Centralized P2P / Wise
                  </td>
                  <td className="py-4 px-6">15 min – 3 days</td>
                  <td className="py-4 px-6 text-[var(--status-rejected-ink)]">
                    Account freezes &amp; KYC hold
                  </td>
                  <td className="py-4 px-6">0.8% – 3.5% FX spread</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        {/* Optional JoyID / CCC Pudge Wallet Inspector */}
        <CkbWalletPanel />
      </section>

      {/* 5. Monumental Architectural Footer (answerr cadence on Paper 50) */}
      <footer className="mt-auto border-t border-[var(--border-subtle)] relative overflow-hidden">
        {/* Top Vertical Pinstripe Tick-Band */}
        <div className="h-10 w-full pinstripe-tick-band border-b border-[var(--border-subtle)]" />

        <div className="max-w-6xl mx-auto px-4 sm:px-8 pt-16 pb-52 sm:pb-64 relative z-10 space-y-16">
          {/* Centered Closing Serif CTA */}
          <div className="text-center max-w-xl mx-auto space-y-5">
            <h2 className="font-serif-editorial text-3xl sm:text-5xl tracking-tight">
              Settle locally in 60ms.
            </h2>
            <p className="text-sm sm:text-base text-[var(--ink-secondary)]">
              3 live Fiber nodes on CKB Pudge Testnet. Built for real emerging-market
              cash desks with zero custodial risk.
            </p>
            <div className="flex flex-wrap items-center justify-center gap-3 pt-1">
              <a
                href="#cash-desk"
                className="px-6 py-3 rounded-full text-xs font-semibold bg-[var(--cta-primary-bg)] text-[var(--cta-primary-ink)] hover:opacity-90 transition"
              >
                Open Cash Desk
              </a>
              <Link
                href="/demo"
                className="px-6 py-3 rounded-full text-xs font-medium border border-[var(--border-subtle)] bg-[var(--surface-primary)] hover:bg-[var(--surface-secondary)] transition"
              >
                Launch Split-Screen Demo
              </Link>
            </div>
          </div>

          {/* 3-Column Links + Live Health Readout */}
          <div className="grid sm:grid-cols-2 lg:grid-cols-4 gap-8 pt-8 border-t border-[var(--border-subtle)] text-sm">
            <div className="space-y-3">
              <div className="flex items-center gap-2">
                <img
                  src={
                    theme === "dark"
                      ? "/images/logo-dark-mark.png"
                      : "/images/logo-light-mark.png"
                  }
                  alt="Kasa mark"
                  className="w-6 h-6 rounded object-cover"
                />
                <span className="font-semibold">kasa</span>
              </div>
              <p className="text-xs text-[var(--ink-secondary)] leading-relaxed">
                Zero-custody bidirectional P2P cash-out &amp; cash-in desk powered by
                Nervos Fiber Network Hold Invoices.
              </p>
            </div>

            <div className="space-y-2 text-xs">
              <div className="uppercase tracking-[0.12em] text-[var(--ink-tertiary)] font-medium">
                Platform
              </div>
              <ul className="space-y-1.5 text-[var(--ink-secondary)]">
                <li>
                  <a href="#cash-desk" className="hover:text-[var(--ink-primary)]">
                    Customer Cash Desk
                  </a>
                </li>
                <li>
                  <Link href="/agent" className="hover:text-[var(--ink-primary)]">
                    Agent Terminal
                  </Link>
                </li>
                <li>
                  <Link href="/demo" className="hover:text-[var(--ink-primary)]">
                    Split-Screen Judge Demo
                  </Link>
                </li>
              </ul>
            </div>

            <div className="space-y-2 text-xs">
              <div className="uppercase tracking-[0.12em] text-[var(--ink-tertiary)] font-medium">
                Corridors
              </div>
              <ul className="space-y-1.5 text-[var(--ink-secondary)]">
                <li>Indonesia (IDR · BRILink)</li>
                <li>Nigeria (NGN · NIP)</li>
                <li>Philippines (PHP · InstaPay)</li>
              </ul>
            </div>

            <div className="space-y-3 text-xs">
              <div className="uppercase tracking-[0.12em] text-[var(--ink-tertiary)] font-medium">
                Proofs &amp; Telemetry
              </div>
              <div className="inline-flex items-center gap-2 px-3 py-1.5 rounded-full border border-[var(--border-subtle)] bg-[var(--surface-primary)]">
                <span
                  className={`w-2 h-2 rounded-full ${
                    allOperational ? "bg-[#6E8A6A]" : "bg-[#E0A23A]"
                  }`}
                />
                <span>
                  {allOperational
                    ? `All ${onlineNodes} Fiber nodes operational`
                    : `${onlineNodes}/3 Fiber nodes online`}
                </span>
              </div>
              <div className="flex flex-wrap gap-3 text-[var(--ink-secondary)]">
                <a
                  href="https://github.com/danielamodu/kasa"
                  target="_blank"
                  rel="noreferrer"
                  className="hover:text-[var(--ink-primary)] underline-offset-2 hover:underline"
                >
                  GitHub
                </a>
                <a
                  href="https://pudge.explorer.nervos.org/"
                  target="_blank"
                  rel="noreferrer"
                  className="hover:text-[var(--ink-primary)] underline-offset-2 hover:underline"
                >
                  Pudge Explorer
                </a>
                <a
                  href="https://ckboost.netlify.app/"
                  target="_blank"
                  rel="noreferrer"
                  className="hover:text-[var(--ink-primary)] underline-offset-2 hover:underline"
                >
                  CKBoost
                </a>
              </div>
            </div>
          </div>
        </div>

        {/* Bottom-Edge Classical Arch Engraving Fading into Paper 50 */}
        <div className="pointer-events-none select-none absolute inset-x-0 bottom-0 h-56 sm:h-72 overflow-hidden">
          <img
            src="/images/arch-landscape.jpg"
            alt="Classical halftone arch landscape"
            className="w-full h-full object-cover object-bottom opacity-35 dark:opacity-20"
          />
          <div
            className="absolute inset-0"
            style={{
              background:
                "linear-gradient(to bottom, var(--bg-canvas) 0%, transparent 65%)",
            }}
          />
        </div>
      </footer>

      {/* Thumb-Height Mobile Floating Dock */}
      <div className="md:hidden fixed bottom-4 inset-x-4 z-50 flex justify-center pointer-events-none">
        <div className="pointer-events-auto liquid-glass-nav rounded-full p-1.5 flex items-center gap-1 text-xs font-medium">
          <Link
            href="/"
            className="px-4 py-2 rounded-full bg-[var(--cta-primary-bg)] text-[var(--cta-primary-ink)]"
          >
            Desk
          </Link>
          <Link href="/agent" className="px-4 py-2 rounded-full">
            Agent
          </Link>
          <Link href="/demo" className="px-4 py-2 rounded-full">
            Demo
          </Link>
        </div>
      </div>
    </div>
  );
}
