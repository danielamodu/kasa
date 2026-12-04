const STORAGE_PREFIX = "kasa:preimage:";

function bytesToHex(bytes: Uint8Array): string {
  return (
    "0x" +
    Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("")
  );
}

export function hexToBytes(hex: string): Uint8Array {
  const clean = hex.trim().toLowerCase().replace(/^0x/, "");
  if (!/^[0-9a-f]{64}$/.test(clean)) {
    throw new Error("Expected 32-byte 0x-prefixed hex value");
  }
  const out = new Uint8Array(32);
  for (let i = 0; i < 32; i++) {
    out[i] = Number.parseInt(clean.slice(i * 2, i * 2 + 2), 16);
  }
  return out;
}

export function normalizeHex32(hex: string): string {
  return bytesToHex(hexToBytes(hex));
}

export async function sha256Hex(preimageHex: string): Promise<string> {
  const bytes = hexToBytes(preimageHex);
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  const digest = await crypto.subtle.digest("SHA-256", copy.buffer);
  return bytesToHex(new Uint8Array(digest));
}

export async function generatePreimageAndHash(): Promise<{
  preimage: string;
  paymentHash: string;
}> {
  const secret = new Uint8Array(32);
  crypto.getRandomValues(secret);
  const preimage = bytesToHex(secret);
  const paymentHash = await sha256Hex(preimage);
  return { preimage, paymentHash };
}

export async function verifyPreimageLocally(
  preimageHex: string,
  paymentHashHex: string
): Promise<{ valid: boolean; computedHash: string }> {
  const computedHash = await sha256Hex(preimageHex);
  const expected = normalizeHex32(paymentHashHex);
  return { valid: computedHash === expected, computedHash };
}

export function saveLocalPreimage(tradeId: string, preimage: string): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(`${STORAGE_PREFIX}${tradeId}`, preimage);
  } catch {
    // Ignore storage quota errors in restricted browsing modes.
  }
}

export function loadLocalPreimage(tradeId: string): string | null {
  if (typeof window === "undefined") return null;
  try {
    return window.localStorage.getItem(`${STORAGE_PREFIX}${tradeId}`);
  } catch {
    return null;
  }
}

export function clearLocalPreimage(tradeId: string): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.removeItem(`${STORAGE_PREFIX}${tradeId}`);
  } catch {
    // Ignore storage errors.
  }
}
