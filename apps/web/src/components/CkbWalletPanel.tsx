"use client";

import { ccc } from "@ckb-ccc/connector-react";
import { ExternalLink, ShieldCheck, Wallet } from "lucide-react";
import React, { useEffect, useState } from "react";
import { useKasaTheme } from "./Providers";

function InnerWalletInspector() {
  const { open, disconnect, wallet } = ccc.useCcc();
  const signer = ccc.useSigner();
  const [address, setAddress] = useState<string | null>(null);
  const [balanceCkb, setBalanceCkb] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    let active = true;
    if (!signer) {
      setAddress(null);
      setBalanceCkb(null);
      return;
    }

    setLoading(true);
    Promise.all([signer.getRecommendedAddress(), signer.getBalance()])
      .then(([addr, shannons]) => {
        if (!active) return;
        setAddress(addr);
        const ckb = Number(shannons) / 1e8;
        setBalanceCkb(ckb.toLocaleString("en-US", { maximumFractionDigits: 2 }));
      })
      .catch(() => {
        if (!active) return;
        setAddress(null);
        setBalanceCkb(null);
      })
      .finally(() => {
        if (active) setLoading(false);
      });

    return () => {
      active = false;
    };
  }, [signer]);

  return (
    <div className="rounded-[24px] border border-[var(--border-subtle)] bg-[var(--surface-primary)] p-5 sm:p-6 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div className="space-y-1.5">
        <div className="flex items-center gap-2 text-xs font-medium uppercase tracking-[0.12em] text-[var(--ink-secondary)]">
          <Wallet className="w-3.5 h-3.5 text-[#E2664B]" strokeWidth={1.75} />
          <span>Optional CKB Pudge Wallet Inspector (JoyID / CCC)</span>
        </div>
        {address ? (
          <div className="flex flex-wrap items-center gap-3 text-sm">
            <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-medium bg-[var(--status-settled-bg)] text-[var(--status-settled-ink)]">
              <ShieldCheck className="w-3.5 h-3.5" strokeWidth={1.75} />
              {wallet?.name ?? "Connected"}
            </span>
            <span className="font-mono-telemetry text-xs text-[var(--ink-secondary)]">
              {address.slice(0, 12)}…{address.slice(-8)}
            </span>
            <span className="font-semibold tabular-nums text-[var(--ink-primary)]">
              {loading ? "Loading…" : `${balanceCkb ?? "0"} CKB`}
            </span>
            <a
              href={`https://pudge.explorer.nervos.org/address/${address}`}
              target="_blank"
              rel="noreferrer"
              className="inline-flex items-center gap-1 text-xs text-[var(--telemetry-info-ink)] hover:underline"
            >
              Explorer <ExternalLink className="w-3 h-3" strokeWidth={1.75} />
            </a>
          </div>
        ) : (
          <p className="text-sm text-[var(--ink-secondary)]">
            Connect JoyID or any CKB wallet to inspect on-chain Pudge balances alongside live Fiber liquidity.
          </p>
        )}
      </div>

      <div className="shrink-0">
        {address ? (
          <button
            type="button"
            onClick={() => disconnect()}
            className="px-4 py-2 rounded-full text-xs font-medium border border-[var(--border-subtle)] bg-[var(--surface-secondary)] text-[var(--ink-primary)] hover:opacity-85 transition"
          >
            Disconnect Wallet
          </button>
        ) : (
          <button
            type="button"
            onClick={() => open()}
            className="px-5 py-2.5 rounded-full text-xs font-semibold bg-[var(--cta-primary-bg)] text-[var(--cta-primary-ink)] hover:opacity-90 active:scale-[0.985] transition"
          >
            Connect JoyID / CKB
          </button>
        )}
      </div>
    </div>
  );
}

export function CkbWalletPanel() {
  const { cccReady } = useKasaTheme();

  if (!cccReady) {
    return (
      <div className="rounded-[24px] border border-[var(--border-subtle)] bg-[var(--surface-primary)] p-5 sm:p-6 flex items-center justify-between">
        <div className="space-y-1">
          <div className="text-xs font-medium uppercase tracking-[0.12em] text-[var(--ink-secondary)]">
            Optional CKB Pudge Wallet Inspector (JoyID / CCC)
          </div>
          <p className="text-sm text-[var(--ink-secondary)]">
            Initializing CKB Pudge wallet connector…
          </p>
        </div>
      </div>
    );
  }

  return <InnerWalletInspector />;
}
