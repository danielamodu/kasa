"use client";

import { Check, Copy, QrCode } from "lucide-react";
import QRCode from "qrcode";
import React, { useEffect, useState } from "react";

interface QrDisplayProps {
  value: string;
  label?: string;
  caption?: string;
  darkSurface?: boolean;
}

export function QrDisplay({
  value,
  label = "In-person Release QR",
  caption = "Show this to the desk operator to complete cash handoff.",
  darkSurface = true,
}: QrDisplayProps) {
  const [dataUrl, setDataUrl] = useState<string>("");
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    let active = true;
    QRCode.toDataURL(value, {
      width: 220,
      margin: 2,
      color: {
        dark: "#1F1E1C",
        light: "#F3F1EC",
      },
    })
      .then((url) => {
        if (active) setDataUrl(url);
      })
      .catch(() => {
        if (active) setDataUrl("");
      });
    return () => {
      active = false;
    };
  }, [value]);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(value);
      setCopied(true);
      setTimeout(() => setCopied(false), 1800);
    } catch {
      // Ignore clipboard failures in restricted contexts.
    }
  };

  return (
    <div
      className={`rounded-[22px] p-4 border ${
        darkSurface
          ? "bg-white/5 border-white/15 text-[#F3F1EC]"
          : "bg-[var(--surface-primary)] border-[var(--border-subtle)] text-[var(--ink-primary)]"
      }`}
    >
      <div className="flex items-center justify-between mb-3">
        <div className="flex items-center gap-2 text-xs font-medium uppercase tracking-[0.12em] opacity-80">
          <QrCode className="w-3.5 h-3.5 text-[#E2664B]" strokeWidth={1.75} />
          <span>{label}</span>
        </div>
        <button
          type="button"
          onClick={handleCopy}
          className={`inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-medium transition-transform active:scale-[0.97] ${
            darkSurface
              ? "bg-white/10 hover:bg-white/20 text-[#F3F1EC]"
              : "bg-[var(--surface-secondary)] hover:opacity-85 text-[var(--ink-primary)]"
          }`}
        >
          {copied ? (
            <>
              <Check className="w-3 h-3 text-[#6E8A6A]" strokeWidth={2} />
              <span>Copied</span>
            </>
          ) : (
            <>
              <Copy className="w-3 h-3" strokeWidth={1.75} />
              <span>Copy Recovery Key</span>
            </>
          )}
        </button>
      </div>

      <div className="flex flex-col sm:flex-row items-center gap-4">
        <div className="rounded-xl bg-[#F3F1EC] p-2 shrink-0 shadow-inner">
          {dataUrl ? (
            <img
              src={dataUrl}
              alt="Kasa release QR code"
              className="w-28 h-28 rounded-lg block"
            />
          ) : (
            <div className="w-28 h-28 rounded-lg bg-[#EFEBE2] animate-pulse" />
          )}
        </div>
        <div className="space-y-1.5 text-center sm:text-left min-w-0">
          <p className="text-xs leading-relaxed opacity-85">{caption}</p>
          <p className="font-mono-telemetry text-[11px] opacity-60 truncate">
            {value.slice(0, 14)}…{value.slice(-10)}
          </p>
        </div>
      </div>
    </div>
  );
}
