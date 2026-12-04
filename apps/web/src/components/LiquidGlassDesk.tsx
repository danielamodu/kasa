"use client";

import { motion, useMotionValue, useReducedMotion, useSpring, useTransform } from "framer-motion";
import {
  ArrowRight,
  Check,
  ChevronDown,
  Lock,
  RefreshCw,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  X,
} from "lucide-react";
import Link from "next/link";
import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  cancelTrade,
  createSession,
  createTrade,
  getAgents,
  KasaApiError,
  lockTrade,
  markFiatSent,
  releaseTrade,
  subscribeTradeEvents,
} from "@/lib/api-client";
import type {
  AgentId,
  AgentListing,
  AssetSymbol,
  CorridorCode,
  TradeDirection,
  TradeRecord,
} from "@/lib/api-types.generated";
import {
  generatePreimageAndHash,
  loadLocalPreimage,
  saveLocalPreimage,
} from "@/lib/preimage";
import { QrDisplay } from "./QrDisplay";

const CORRIDORS: Array<{
  code: CorridorCode;
  label: string;
  country: string;
  rail: string;
}> = [
  { code: "IDR", label: "IDR", country: "Indonesia", rail: "BRILink / BCA" },
  { code: "NGN", label: "NGN", country: "Nigeria", rail: "NIP / Instant Bank" },
  { code: "PHP", label: "PHP", country: "Philippines", rail: "InstaPay / GCash" },
];

const FALLBACK_AGENTS: AgentListing[] = [
  {
    id: "agent-jakarta",
    displayName: "Jakarta Cash Desk",
    supportedCorridors: ["IDR", "PHP", "NGN"],
    fxRates: { IDR: 16250, PHP: 58.4, NGN: 1565 },
    feeBps: 35,
    nodePubkey: "036df6164bbb53998a0cf9bc189d24864a13492e5e867b80d68280cd3a3abe5b07",
    availableInbound: "80000000000",
    availableOutbound: "10000000000",
    routeHops: 1,
    channelOutpoints: [],
    online: true,
  },
  {
    id: "agent-lagos",
    displayName: "Lagos Liquidity Desk",
    supportedCorridors: ["NGN", "IDR", "PHP"],
    fxRates: { NGN: 1610, IDR: 15980, PHP: 57.1 },
    feeBps: 40,
    nodePubkey: "03a263c8cd65fb29d70e0bb6ef615903f2e56aca84d12344f5428799efef7c64a5",
    availableInbound: "80000000000",
    availableOutbound: "10000000000",
    routeHops: 2,
    channelOutpoints: [],
    online: true,
  },
];

function toBaseUnits(display: string): string {
  const cleaned = display.trim();
  if (!cleaned) return "0";
  const num = Number(cleaned);
  if (!Number.isFinite(num) || num <= 0) return "0";
  return Math.round(num * 1e8).toString();
}

function formatFiat(unitsAmount: number, rate: number, feeBps: number, corridor: CorridorCode): string {
  const net = unitsAmount * rate * (1 - feeBps / 10_000);
  if (!Number.isFinite(net) || net <= 0) return "0";
  return new Intl.NumberFormat("en-US", {
    maximumFractionDigits: corridor === "IDR" ? 0 : 2,
  }).format(net);
}

export function LiquidGlassDesk({
  onLiveTradeChange,
}: {
  onLiveTradeChange?: (trade: TradeRecord | null) => void;
}) {
  const prefersReduced = useReducedMotion();
  const cardRef = useRef<HTMLDivElement>(null);

  // Cursor-tracked 3D spatial tilt (±6deg)
  const mouseX = useMotionValue(0);
  const mouseY = useMotionValue(0);
  const smoothX = useSpring(mouseX, { stiffness: 180, damping: 22 });
  const smoothY = useSpring(mouseY, { stiffness: 180, damping: 22 });
  const rotateX = useTransform(smoothY, [-0.5, 0.5], [5.5, -5.5]);
  const rotateY = useTransform(smoothX, [-0.5, 0.5], [-5.5, 5.5]);

  const [direction, setDirection] = useState<TradeDirection>("CASH_OUT");
  const [corridor, setCorridor] = useState<CorridorCode>("IDR");
  const [asset, setAsset] = useState<AssetSymbol>("CKB");
  const [amountInput, setAmountInput] = useState<string>("5");
  const [agents, setAgents] = useState<AgentListing[]>(FALLBACK_AGENTS);
  const [selectedAgentId, setSelectedAgentId] = useState<AgentId>("agent-jakarta");
  const [allowMpp, setAllowMpp] = useState(false);
  const [allowTrampoline, setAllowTrampoline] = useState(false);
  const [showRoutingControls, setShowRoutingControls] = useState(false);

  const [activeTrade, setActiveTrade] = useState<TradeRecord | null>(null);
  const [localPreimage, setLocalPreimage] = useState<string | null>(null);
  const [fiatRefInput, setFiatRefInput] = useState("BRI-KASA-2026");
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  // Load live agents on mount + refresh
  useEffect(() => {
    let active = true;
    const refresh = () => {
      getAgents()
        .then((list) => {
          if (active && list.length > 0) setAgents(list);
        })
        .catch(() => {
          // Keep fallback preview quotes if backend isn't started yet.
        });
    };
    refresh();
    const id = setInterval(refresh, 15_000);
    return () => {
      active = false;
      clearInterval(id);
    };
  }, []);

  // Smart liquidity fallback: auto-pick best online liquid agent for selected corridor
  const rankedAgents = useMemo(() => {
    const reqUnits = BigInt(toBaseUnits(amountInput));
    return [...agents].sort((a, b) => {
      const aAvail =
        direction === "CASH_OUT"
          ? BigInt(a.availableInbound || "0")
          : BigInt(a.availableOutbound || "0");
      const bAvail =
        direction === "CASH_OUT"
          ? BigInt(b.availableInbound || "0")
          : BigInt(b.availableOutbound || "0");
      const aCan = a.online && aAvail >= reqUnits ? 1 : 0;
      const bCan = b.online && bAvail >= reqUnits ? 1 : 0;
      if (aCan !== bCan) return bCan - aCan;
      const aRate = a.fxRates[corridor] ?? 0;
      const bRate = b.fxRates[corridor] ?? 0;
      return bRate - aRate;
    });
  }, [agents, amountInput, corridor, direction]);

  useEffect(() => {
    if (!activeTrade && rankedAgents.length > 0) {
      setSelectedAgentId(rankedAgents[0].id);
    }
  }, [rankedAgents, activeTrade]);

  // Subscribe to SSE for active trade
  useEffect(() => {
    if (!activeTrade) {
      onLiveTradeChange?.(null);
      return;
    }
    onLiveTradeChange?.(activeTrade);
    const saved = loadLocalPreimage(activeTrade.id);
    if (saved) setLocalPreimage(saved);

    const unsub = subscribeTradeEvents(activeTrade.id, (ev) => {
      setActiveTrade(ev.trade);
      onLiveTradeChange?.(ev.trade);
    });
    return unsub;
  }, [activeTrade?.id]);

  const selectedAgent =
    agents.find((a) => a.id === selectedAgentId) ?? rankedAgents[0] ?? FALLBACK_AGENTS[0];
  const activeRate = selectedAgent.fxRates[corridor] ?? 0;
  const displayFiat = formatFiat(Number(amountInput) || 0, activeRate, selectedAgent.feeBps, corridor);

  const handleMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    if (prefersReduced || !cardRef.current) return;
    const rect = cardRef.current.getBoundingClientRect();
    const nx = (e.clientX - rect.left) / rect.width - 0.5;
    const ny = (e.clientY - rect.top) / rect.height - 0.5;
    mouseX.set(nx);
    mouseY.set(ny);
  };

  const handleMouseLeave = () => {
    mouseX.set(0);
    mouseY.set(0);
  };

  const handleCreateAndLock = async () => {
    setErrorMsg(null);
    const units = toBaseUnits(amountInput);
    if (units === "0") {
      setErrorMsg("Enter an amount greater than 0.");
      return;
    }

    setBusyAction("locking");
    try {
      await createSession("customer");

      if (direction === "CASH_OUT") {
        // Generate 32B secret preimage STRICTLY inside browser memory/localStorage.
        const { preimage, paymentHash } = await generatePreimageAndHash();
        const created = await createTrade({
          direction: "CASH_OUT",
          corridor,
          asset,
          amountUnits: units,
          displayAmount: amountInput.trim(),
          fiatAmount: displayFiat.replace(/,/g, ""),
          agentId: selectedAgent.id,
          paymentHash,
          allowMpp,
          allowTrampoline,
        });
        saveLocalPreimage(created.id, preimage);
        setLocalPreimage(preimage);
        setActiveTrade(created);

        // Immediately verify invoice + lock funds via Fiber Hold Invoice (~60ms)
        const locked = await lockTrade(created.id);
        setActiveTrade(locked);
      } else {
        const created = await createTrade({
          direction: "CASH_IN",
          corridor,
          asset,
          amountUnits: units,
          displayAmount: amountInput.trim(),
          fiatAmount: displayFiat.replace(/,/g, ""),
          agentId: selectedAgent.id,
          paymentHash: null,
          allowMpp,
          allowTrampoline,
        });
        setLocalPreimage(null);
        setActiveTrade(created);
      }
    } catch (err) {
      setErrorMsg(
        err instanceof KasaApiError
          ? err.message
          : "Could not reach Kasa API (:4000). Ensure backend and nodes are running."
      );
    } finally {
      setBusyAction(null);
    }
  };

  const handleCustomerRelease = async () => {
    if (!activeTrade) return;
    const secret = localPreimage ?? loadLocalPreimage(activeTrade.id);
    if (!secret) {
      setErrorMsg("Local release key not found in browser storage.");
      return;
    }
    setErrorMsg(null);
    setBusyAction("releasing");
    try {
      const settled = await releaseTrade(activeTrade.id, { preimage: secret });
      setActiveTrade(settled);
    } catch (err) {
      setErrorMsg(err instanceof KasaApiError ? err.message : "Release failed.");
    } finally {
      setBusyAction(null);
    }
  };

  const handleCashInFiatSent = async () => {
    if (!activeTrade) return;
    setErrorMsg(null);
    setBusyAction("fiat");
    try {
      await createSession("customer");
      const updated = await markFiatSent(activeTrade.id, {
        fiatReference: fiatRefInput.trim() || "BANK-CASHIN-01",
      });
      setActiveTrade(updated);
    } catch (err) {
      setErrorMsg(err instanceof KasaApiError ? err.message : "Could not mark cash sent.");
    } finally {
      setBusyAction(null);
    }
  };

  const handleCancel = async () => {
    if (!activeTrade) return;
    setErrorMsg(null);
    setBusyAction("cancelling");
    try {
      const cancelled = await cancelTrade(activeTrade.id, {
        reason: "Customer cancelled",
      });
      setActiveTrade(cancelled);
    } catch (err) {
      setErrorMsg(err instanceof KasaApiError ? err.message : "Cancel failed.");
    } finally {
      setBusyAction(null);
    }
  };

  const handleReset = () => {
    setActiveTrade(null);
    setLocalPreimage(null);
    setErrorMsg(null);
  };

  const isLockedInFlight =
    activeTrade?.status === "LOCKED_IN_FLIGHT" ||
    activeTrade?.status === "FIAT_MARKED_SENT";
  const isSettled = activeTrade?.status === "SETTLED";

  const stepProgress = !activeTrade
    ? 0
    : activeTrade.status === "CREATED" || activeTrade.status === "INVOICE_ISSUED"
      ? 1
      : activeTrade.status === "LOCKED_IN_FLIGHT" || activeTrade.status === "FIAT_MARKED_SENT"
        ? 2
        : 3;

  const statusPillLabel = !activeTrade
    ? `${corridor} · Instant Quote`
    : activeTrade.status === "CREATED"
      ? "Awaiting Desk Acceptance"
      : activeTrade.status === "INVOICE_ISSUED"
        ? "Securing Hold Lock…"
        : activeTrade.status === "LOCKED_IN_FLIGHT"
          ? `${activeTrade.asset} Locked · Step 2 of 3`
          : activeTrade.status === "FIAT_MARKED_SENT"
            ? "Cash Sent · Ready to Release"
            : activeTrade.status === "SETTLED"
              ? `Settled in ${activeTrade.lockLatencyMs ?? 60}ms`
              : activeTrade.status;

  return (
    <div
      ref={cardRef}
      onMouseMove={handleMouseMove}
      onMouseLeave={handleMouseLeave}
      style={{ perspective: "1200px" }}
      className="w-full max-w-[460px] mx-auto"
    >
      <motion.div
        style={
          prefersReduced
            ? undefined
            : {
                rotateX,
                rotateY,
                transformStyle: "preserve-3d",
              }
        }
        className={`relative rounded-[32px] p-[1.5px] transition-shadow duration-300 ${
          isLockedInFlight ? "border-beam-ring" : "bg-white/20"
        }`}
      >
        <div className="smoked-glass-shell rounded-[31px] p-5 sm:p-6 text-[#F3F1EC] relative overflow-hidden">
          {/* Top Bar: Apple HIG ••• handle + Status Pill */}
          <div className="flex items-center justify-between mb-4">
            <span className="inline-flex items-center gap-1 text-white/45 text-xs tracking-widest">
              •••
            </span>
            <span
              className={`inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-[11px] font-medium backdrop-blur-md border ${
                isSettled
                  ? "bg-[#445941]/40 border-[#8DB588]/40 text-[#DEF2DB]"
                  : isLockedInFlight
                    ? "bg-[#E2664B]/25 border-[#E2664B]/50 text-[#FFE7C7]"
                    : "bg-white/10 border-white/15 text-white/85"
              }`}
            >
              <span
                className={`w-1.5 h-1.5 rounded-full ${
                  isSettled
                    ? "bg-[#8DB588]"
                    : isLockedInFlight
                      ? "bg-[#E2664B] animate-pulse"
                      : "bg-[#F3F1EC]/70"
                }`}
              />
              {statusPillLabel}
            </span>
            <button
              type="button"
              onClick={() => setShowRoutingControls((v) => !v)}
              aria-label="Toggle routing preferences"
              className="w-8 h-8 rounded-full bg-white/10 hover:bg-white/20 border border-white/15 flex items-center justify-center transition"
            >
              <SlidersHorizontal className="w-3.5 h-3.5 text-white/80" strokeWidth={1.75} />
            </button>
          </div>

          {/* 3D Spatial Settlement Morph vs Active Desk */}
          <motion.div
            key={isSettled ? "settled-receipt" : activeTrade ? "active-trade" : "quote"}
            initial={prefersReduced ? false : { opacity: 0, rotateX: -14, scale: 0.97 }}
            animate={{ opacity: 1, rotateX: 0, scale: 1 }}
            transition={{ duration: 0.34, ease: [0.22, 1, 0.36, 1] }}
            className="space-y-4"
          >
            {!activeTrade ? (
              <>
                {/* Segmented Direction Pill */}
                <div className="grid grid-cols-2 p-1 rounded-full bg-white/10 border border-white/12">
                  {(["CASH_OUT", "CASH_IN"] as TradeDirection[]).map((dir) => {
                    const active = direction === dir;
                    return (
                      <button
                        key={dir}
                        type="button"
                        onClick={() => setDirection(dir)}
                        className={`relative py-2 rounded-full text-xs font-semibold transition-all ${
                          active
                            ? "bg-[#F3F1EC] text-[#1F1E1C] shadow-sm"
                            : "text-white/75 hover:text-white"
                        }`}
                      >
                        {dir === "CASH_OUT" ? "Cash Out → Fiat" : "Cash In → Crypto"}
                      </button>
                    );
                  })}
                </div>

                {/* Action Header: Primary Pill CTA + Circular Secondary Action */}
                <div className="flex items-center gap-2.5">
                  <button
                    type="button"
                    disabled={busyAction !== null}
                    onClick={handleCreateAndLock}
                    className="flex-1 h-12 px-5 rounded-full bg-[#F3F1EC] text-[#1F1E1C] font-semibold text-sm flex items-center justify-center gap-2 hover:bg-white active:scale-[0.985] transition disabled:opacity-60"
                  >
                    {busyAction === "locking" ? (
                      <>
                        <RefreshCw className="w-4 h-4 animate-spin" />
                        <span>Securing Lock…</span>
                      </>
                    ) : direction === "CASH_OUT" ? (
                      <>
                        <Lock className="w-4 h-4 text-[#E2664B]" strokeWidth={2} />
                        <span>
                          Lock {amountInput || "0"} {asset}
                        </span>
                      </>
                    ) : (
                      <>
                        <Sparkles className="w-4 h-4 text-[#E2664B]" strokeWidth={2} />
                        <span>
                          Request {amountInput || "0"} {asset}
                        </span>
                      </>
                    )}
                  </button>
                  <button
                    type="button"
                    onClick={() => setAmountInput("5")}
                    title="Reset to 5 CKB"
                    className="w-12 h-12 rounded-full bg-white/10 hover:bg-white/20 border border-white/15 flex items-center justify-center transition active:scale-[0.95]"
                  >
                    <RefreshCw className="w-4 h-4 text-white/80" strokeWidth={1.75} />
                  </button>
                </div>

                {/* Concentric 22px Inner Glass Well */}
                <div className="smoked-glass-well rounded-[22px] p-4 space-y-4">
                  {/* Amount + Asset + Corridor Row */}
                  <div className="flex items-end justify-between gap-3">
                    <div className="min-w-0 flex-1">
                      <div className="text-[11px] uppercase tracking-[0.12em] text-white/55 mb-1">
                        {direction === "CASH_OUT" ? "You Lock" : "You Receive"}
                      </div>
                      <div className="flex items-baseline gap-2">
                        <input
                          type="number"
                          min="0.1"
                          max={asset === "CKB" ? 50 : 25}
                          step="0.5"
                          value={amountInput}
                          onChange={(e) => setAmountInput(e.target.value)}
                          aria-label="Trade amount"
                          className="w-28 bg-transparent text-3xl sm:text-4xl font-semibold tracking-tight tabular-nums text-[#F3F1EC] focus:outline-none"
                        />
                        <div className="inline-flex rounded-full bg-white/10 p-0.5 border border-white/12">
                          {(["CKB", "RUSD"] as AssetSymbol[]).map((sym) => (
                            <button
                              key={sym}
                              type="button"
                              onClick={() => setAsset(sym)}
                              className={`px-2.5 py-1 rounded-full text-[11px] font-semibold transition ${
                                asset === sym
                                  ? "bg-[#E2664B] text-white"
                                  : "text-white/65 hover:text-white"
                              }`}
                            >
                              {sym}
                            </button>
                          ))}
                        </div>
                      </div>
                    </div>

                    <div className="text-right shrink-0">
                      <div className="text-[11px] uppercase tracking-[0.12em] text-white/55 mb-1">
                        {direction === "CASH_OUT" ? "You Get" : "You Pay"}
                      </div>
                      <div className="text-2xl font-semibold tabular-nums text-[#F3F1EC]">
                        {displayFiat}{" "}
                        <span className="text-sm font-medium text-[#E2664B]">
                          {corridor}
                        </span>
                      </div>
                    </div>
                  </div>

                  {/* Corridor Pills */}
                  <div className="grid grid-cols-3 gap-2">
                    {CORRIDORS.map((c) => {
                      const active = corridor === c.code;
                      return (
                        <button
                          key={c.code}
                          type="button"
                          onClick={() => setCorridor(c.code)}
                          className={`rounded-xl px-3 py-2 text-left border transition ${
                            active
                              ? "bg-white/15 border-[#E2664B]/70"
                              : "bg-white/5 border-white/10 hover:bg-white/10"
                          }`}
                        >
                          <div className="text-xs font-semibold">{c.code}</div>
                          <div className="text-[10px] text-white/55 truncate">
                            {c.country}
                          </div>
                        </button>
                      );
                    })}
                  </div>

                  {/* Competing Desks List (Tasks Card Pattern) */}
                  <div className="space-y-1.5 pt-1 border-t border-white/10">
                    <div className="flex items-center justify-between text-[11px] text-white/55">
                      <span>Competing Local Desks</span>
                      <span>Smart Liquidity Auto-Match</span>
                    </div>
                    {rankedAgents.map((ag) => {
                      const isSel = ag.id === selectedAgent.id;
                      const rate = ag.fxRates[corridor] ?? 0;
                      return (
                        <button
                          key={ag.id}
                          type="button"
                          onClick={() => setSelectedAgentId(ag.id)}
                          className={`w-full flex items-center justify-between px-3 py-2 rounded-xl border text-left transition ${
                            isSel
                              ? "bg-white/12 border-white/30"
                              : "bg-transparent border-white/10 hover:bg-white/5"
                          }`}
                        >
                          <div>
                            <div className="text-xs font-medium text-[#F3F1EC] flex items-center gap-1.5">
                              <span
                                className={`w-1.5 h-1.5 rounded-full ${
                                  ag.online ? "bg-[#8DB588]" : "bg-[#D95450]"
                                }`}
                              />
                              {ag.displayName}
                            </div>
                            <div className="text-[10px] text-white/55 tabular-nums">
                              {ag.routeHops} hop · {ag.feeBps / 100}% spread
                            </div>
                          </div>
                          <div className="text-right tabular-nums">
                            <div className="text-xs font-semibold">
                              {rate.toLocaleString("en-US")} {corridor}
                            </div>
                            <div className="text-[10px] text-[#8DB588]">
                              {isSel ? "Selected" : "Switch"}
                            </div>
                          </div>
                        </button>
                      );
                    })}
                  </div>

                  {/* Optional Routing Controls */}
                  {showRoutingControls && (
                    <div className="pt-2 border-t border-white/10 space-y-2 text-xs">
                      <label className="flex items-center justify-between cursor-pointer">
                        <span className="text-white/75">Multi-Part Routing (`allow_mpp`)</span>
                        <input
                          type="checkbox"
                          checked={allowMpp}
                          onChange={(e) => setAllowMpp(e.target.checked)}
                          className="accent-[#E2664B]"
                        />
                      </label>
                      <label className="flex items-center justify-between cursor-pointer">
                        <span className="text-white/75">Trampoline Routing</span>
                        <input
                          type="checkbox"
                          checked={allowTrampoline}
                          onChange={(e) => setAllowTrampoline(e.target.checked)}
                          className="accent-[#E2664B]"
                        />
                      </label>
                    </div>
                  )}

                  {/* 3-Column Telemetry Footer */}
                  <div className="grid grid-cols-3 gap-2 pt-2 border-t border-white/10 text-center">
                    <div>
                      <div className="text-[11px] font-semibold tabular-nums">~60ms</div>
                      <div className="text-[10px] text-white/50">LOCK SPEED</div>
                    </div>
                    <div>
                      <div className="text-[11px] font-semibold tabular-nums">
                        {selectedAgent.routeHops} HOP
                      </div>
                      <div className="text-[10px] text-white/50">FIBER PATH</div>
                    </div>
                    <div>
                      <div className="text-[11px] font-semibold tabular-nums text-[#8DB588]">
                        0% CUSTODY
                      </div>
                      <div className="text-[10px] text-white/50">HOLD ESCROW</div>
                    </div>
                  </div>
                </div>
              </>
            ) : isSettled ? (
              /* Settled 3D Flip View */
              <div className="smoked-glass-well rounded-[22px] p-5 space-y-4 text-center">
                <div className="w-12 h-12 rounded-full bg-[#445941]/40 border border-[#8DB588]/50 flex items-center justify-center mx-auto">
                  <Check className="w-6 h-6 text-[#DEF2DB]" strokeWidth={2.25} />
                </div>
                <div className="space-y-1">
                  <div className="text-[11px] uppercase tracking-[0.14em] text-[#8DB588]">
                    Cryptographically Settled
                  </div>
                  <div className="text-3xl font-semibold tabular-nums">
                    {activeTrade.displayAmount} {activeTrade.asset} ↔{" "}
                    {Number(activeTrade.fiatAmount).toLocaleString("en-US")}{" "}
                    {activeTrade.corridor}
                  </div>
                  <p className="text-xs text-white/65">
                    Locked in {activeTrade.lockLatencyMs ?? "—"}ms · Settled in{" "}
                    {activeTrade.settleLatencyMs ?? "—"}ms · Ref:{" "}
                    {activeTrade.fiatReference ?? "Verified"}
                  </p>
                </div>
                <div className="flex flex-col sm:flex-row gap-2 pt-2">
                  <Link
                    href={`/receipts/${activeTrade.id}`}
                    className="flex-1 h-11 rounded-full bg-[#F3F1EC] text-[#1F1E1C] text-xs font-semibold flex items-center justify-center gap-1.5 hover:bg-white transition"
                  >
                    View SHA-256 Receipt <ArrowRight className="w-3.5 h-3.5" />
                  </Link>
                  <button
                    type="button"
                    onClick={handleReset}
                    className="h-11 px-4 rounded-full bg-white/10 hover:bg-white/20 text-xs font-medium transition"
                  >
                    New Trade
                  </button>
                </div>
              </div>
            ) : (
              /* Active In-Flight Trade State */
              <div className="space-y-3">
                <div className="flex items-center gap-2">
                  {activeTrade.direction === "CASH_OUT" &&
                  (activeTrade.status === "LOCKED_IN_FLIGHT" ||
                    activeTrade.status === "FIAT_MARKED_SENT") ? (
                    <button
                      type="button"
                      disabled={busyAction !== null}
                      onClick={handleCustomerRelease}
                      className="flex-1 h-12 px-5 rounded-full bg-[#F3F1EC] text-[#1F1E1C] font-semibold text-sm flex items-center justify-center gap-2 hover:bg-white active:scale-[0.985] transition disabled:opacity-60"
                    >
                      <ShieldCheck className="w-4 h-4 text-[#445941]" strokeWidth={2} />
                      <span>
                        {busyAction === "releasing"
                          ? "Releasing…"
                          : "Confirm Cash & Release Funds"}
                      </span>
                    </button>
                  ) : activeTrade.direction === "CASH_IN" &&
                    activeTrade.status === "LOCKED_IN_FLIGHT" ? (
                    <button
                      type="button"
                      disabled={busyAction !== null}
                      onClick={handleCashInFiatSent}
                      className="flex-1 h-12 px-5 rounded-full bg-[#F3F1EC] text-[#1F1E1C] font-semibold text-sm flex items-center justify-center gap-2 hover:bg-white active:scale-[0.985] transition disabled:opacity-60"
                    >
                      <span>
                        {busyAction === "fiat" ? "Submitting…" : "I Sent the Cash"}
                      </span>
                    </button>
                  ) : (
                    <div className="flex-1 h-12 px-4 rounded-full bg-white/10 border border-white/15 flex items-center justify-center gap-2 text-xs font-medium text-white/85">
                      <RefreshCw className="w-3.5 h-3.5 animate-spin text-[#E2664B]" />
                      <span>Waiting for Desk Operator…</span>
                    </div>
                  )}

                  {(activeTrade.status === "CREATED" ||
                    activeTrade.status === "INVOICE_ISSUED") && (
                    <button
                      type="button"
                      onClick={handleCancel}
                      title="Cancel trade"
                      className="w-12 h-12 rounded-full bg-white/10 hover:bg-[#C23B3B]/35 border border-white/15 flex items-center justify-center transition"
                    >
                      <X className="w-4 h-4" />
                    </button>
                  )}
                </div>

                {/* Concentric Focus Inner Well */}
                <div className="smoked-glass-well rounded-[22px] p-4 space-y-3">
                  <div className="text-center space-y-1">
                    <div className="text-[11px] uppercase tracking-[0.14em] text-white/55">
                      {activeTrade.direction === "CASH_OUT"
                        ? "LOCKED GLASS BOX"
                        : "CASH-IN ESCROW"}
                    </div>
                    <div className="text-3xl font-semibold tabular-nums">
                      {activeTrade.displayAmount} {activeTrade.asset}
                    </div>
                    <div className="text-xs text-white/70 tabular-nums">
                      ↔ {Number(activeTrade.fiatAmount).toLocaleString("en-US")}{" "}
                      {activeTrade.corridor}
                      {activeTrade.fiatReference
                        ? ` · Ref: ${activeTrade.fiatReference}`
                        : ""}
                    </div>
                  </div>

                  {/* 3-Segment Progress Bar */}
                  <div className="grid grid-cols-3 gap-1.5 pt-1">
                    {[1, 2, 3].map((step) => (
                      <div
                        key={step}
                        className={`h-1 rounded-full transition-colors ${
                          step <= stepProgress ? "bg-[#E2664B]" : "bg-white/15"
                        }`}
                      />
                    ))}
                  </div>

                  {activeTrade.direction === "CASH_IN" &&
                    activeTrade.status === "LOCKED_IN_FLIGHT" && (
                      <input
                        type="text"
                        value={fiatRefInput}
                        onChange={(e) => setFiatRefInput(e.target.value)}
                        placeholder="Bank / Cash reference"
                        className="w-full rounded-xl bg-white/10 border border-white/15 px-3 py-2 text-xs text-[#F3F1EC] placeholder:text-white/40 focus:outline-none"
                      />
                    )}

                  {activeTrade.direction === "CASH_OUT" && localPreimage && (
                    <QrDisplay
                      value={localPreimage}
                      label="Customer Release QR"
                      caption="Agent scans this QR at cash handoff — or tap Release above once bank transfer arrives."
                    />
                  )}

                  <div className="grid grid-cols-3 gap-2 pt-2 border-t border-white/10 text-center">
                    <div>
                      <div className="text-[11px] font-semibold tabular-nums">
                        {activeTrade.lockLatencyMs
                          ? `${activeTrade.lockLatencyMs}ms`
                          : "—"}
                      </div>
                      <div className="text-[10px] text-white/50">LOCK MS</div>
                    </div>
                    <div>
                      <div className="text-[11px] font-semibold tabular-nums">
                        {activeTrade.routeHops ?? selectedAgent.routeHops} HOP
                      </div>
                      <div className="text-[10px] text-white/50">FIBER PATH</div>
                    </div>
                    <div>
                      <div className="text-[11px] font-semibold text-[#8DB588]">
                        0% CUSTODY
                      </div>
                      <div className="text-[10px] text-white/50">HOLD PROOF</div>
                    </div>
                  </div>
                </div>

                {activeTrade.status === "CANCELLED" && (
                  <button
                    type="button"
                    onClick={handleReset}
                    className="w-full py-2.5 rounded-full bg-white/10 hover:bg-white/20 text-xs font-medium transition"
                  >
                    Start New Quote
                  </button>
                )}
              </div>
            )}
          </motion.div>

          {errorMsg && (
            <div className="mt-3 rounded-xl px-3 py-2 text-xs bg-[#C23B3B]/25 border border-[#C23B3B]/50 text-[#FFE4E1]">
              {errorMsg}
            </div>
          )}
        </div>
      </motion.div>
    </div>
  );
}
