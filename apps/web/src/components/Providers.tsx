"use client";

import { ccc } from "@ckb-ccc/connector-react";
import Lenis from "lenis";
import React, {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useState,
} from "react";

type ThemeMode = "light" | "dark";

interface ThemeContextValue {
  theme: ThemeMode;
  toggleTheme: () => void;
  cccReady: boolean;
}

const ThemeContext = createContext<ThemeContextValue>({
  theme: "light",
  toggleTheme: () => {},
  cccReady: false,
});

export function useKasaTheme() {
  return useContext(ThemeContext);
}

function ClientCccProvider({ children }: { children: React.ReactNode }) {
  const defaultClient = useMemo(() => new ccc.ClientPublicTestnet(), []);
  return (
    <ccc.Provider
      defaultClient={defaultClient}
      name="Kasa"
      icon="/images/logo-light-mark.png"
      preferredNetworks={[
        {
          addressPrefix: "ckt",
          signerType: ccc.SignerType.CKB,
          network: "testnet",
        },
      ]}
    >
      {children}
    </ccc.Provider>
  );
}

export function Providers({ children }: { children: React.ReactNode }) {
  const [theme, setTheme] = useState<ThemeMode>("light");
  const [mounted, setMounted] = useState(false);

  useEffect(() => {
    setMounted(true);
    const saved = window.localStorage.getItem("kasa:theme");
    if (saved === "dark" || saved === "light") {
      setTheme(saved);
      document.documentElement.setAttribute("data-theme", saved);
    } else {
      document.documentElement.setAttribute("data-theme", "light");
    }
  }, []);

  useEffect(() => {
    if (!mounted) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }
    const lenis = new Lenis({
      duration: 1.05,
      easing: (t) => 1 - Math.pow(1 - t, 3),
      smoothWheel: true,
    });
    let rafId = 0;
    const raf = (time: number) => {
      lenis.raf(time);
      rafId = window.requestAnimationFrame(raf);
    };
    rafId = window.requestAnimationFrame(raf);
    return () => {
      window.cancelAnimationFrame(rafId);
      lenis.destroy();
    };
  }, [mounted]);

  const toggleTheme = () => {
    const next: ThemeMode = theme === "light" ? "dark" : "light";
    setTheme(next);
    document.documentElement.setAttribute("data-theme", next);
    window.localStorage.setItem("kasa:theme", next);
  };

  return (
    <ThemeContext.Provider value={{ theme, toggleTheme, cccReady: mounted }}>
      {mounted ? <ClientCccProvider>{children}</ClientCccProvider> : children}
    </ThemeContext.Provider>
  );
}
