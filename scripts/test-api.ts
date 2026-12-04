import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";

const BASE = process.env.KASA_API_URL ?? "http://127.0.0.1:4000";

function genSecretPair(): { preimage: string; paymentHash: string } {
  const buf = randomBytes(32);
  const hash = createHash("sha256").update(buf).digest();
  return {
    preimage: `0x${buf.toString("hex")}`,
    paymentHash: `0x${hash.toString("hex")}`,
  };
}

async function api<T>(
  path: string,
  init: RequestInit & { cookie?: string } = {}
): Promise<{ status: number; data: T; setCookie?: string }> {
  const headers: Record<string, string> = {
    "Content-Type": "application/json",
    ...(init.headers as Record<string, string> | undefined),
  };
  if (init.cookie) {
    headers["Cookie"] = init.cookie;
  }
  const res = await fetch(`${BASE}${path}`, { ...init, headers });
  const text = await res.text();
  let data: T;
  try {
    data = JSON.parse(text) as T;
  } catch {
    throw new Error(`Non-JSON response from ${path} (${res.status}): ${text}`);
  }
  const setCookie = res.headers.get("set-cookie")?.split(";")[0];
  return { status: res.status, data, setCookie };
}

async function collectSseStatuses(
  tradeId: string,
  targetStatus: string,
  timeoutMs = 15_000
): Promise<{ statuses: string[]; stop: () => void }> {
  const controller = new AbortController();
  const statuses: string[] = [];

  const done = (async () => {
    const res = await fetch(`${BASE}/api/trades/${tradeId}/events`, {
      signal: controller.signal,
    });
    assert.equal(res.status, 200, "SSE endpoint must return 200");
    assert.match(
      res.headers.get("cache-control") ?? "",
      /no-cache/,
      "SSE Cache-Control must include no-cache"
    );
    assert.equal(
      res.headers.get("x-accel-buffering"),
      "no",
      "SSE X-Accel-Buffering must be no"
    );
    if (!res.body) throw new Error("Missing SSE body");
    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    let buf = "";

    while (true) {
      const { value, done: streamDone } = await reader.read();
      if (streamDone) break;
      buf += decoder.decode(value, { stream: true });
      const frames = buf.split("\n\n");
      buf = frames.pop() ?? "";
      for (const frame of frames) {
        for (const line of frame.split("\n")) {
          if (line.startsWith("data:")) {
            const payload = JSON.parse(line.slice(5).trim()) as {
              trade?: { status: string };
            };
            if (payload.trade?.status) {
              statuses.push(payload.trade.status);
              if (payload.trade.status === targetStatus) {
                return;
              }
            }
          }
        }
      }
    }
  })();

  const timer = setTimeout(() => controller.abort(), timeoutMs);
  void done
    .catch((err) => {
      if ((err as Error).name !== "AbortError") throw err;
    })
    .finally(() => clearTimeout(timer));

  return {
    statuses,
    stop: () => controller.abort(),
  };
}

async function main() {
  console.log("=== [1] Health, Session, Agents, Graph, Proof Metrics ===");
  const health = await api<{
    status: string;
    nodes: Array<{ role: string; online: boolean; channelCount: number }>;
  }>("/api/health");
  assert.equal(health.status, 200);
  assert.equal(health.data.status, "ok", "All 3 fnn nodes must be online");
  assert.equal(health.data.nodes.length, 3);
  for (const n of health.data.nodes) {
    assert.equal(n.online, true, `Node ${n.role} must be online`);
  }
  console.log("  /api/health ok:", health.data.nodes.map((n) => `${n.role}:${n.channelCount}`).join(", "));

  const sess = await api<{ role: string; authenticated: boolean }>("/api/session", {
    method: "POST",
    body: JSON.stringify({ role: "demo" }),
  });
  assert.equal(sess.status, 200);
  assert.ok(sess.setCookie, "Must receive signed HttpOnly kasa_session cookie");
  const demoCookie = sess.setCookie!;
  console.log("  /api/session issued signed demo cookie");

  const agents = await api<Array<{ id: string; online: boolean; availableInbound: string }>>("/api/agents");
  assert.equal(agents.status, 200);
  assert.equal(agents.data.length, 2);
  assert.ok(agents.data.every((a) => a.online), "Both agents must be online");
  console.log("  /api/agents ok:", agents.data.map((a) => a.id).join(", "));

  const graph = await api<{ nodes: unknown[]; channels: unknown[] }>("/api/network/graph");
  assert.equal(graph.status, 200);
  assert.ok(graph.data.nodes.length >= 3);
  assert.ok(graph.data.channels.length >= 3);
  console.log(`  /api/network/graph ok: ${graph.data.nodes.length} nodes, ${graph.data.channels.length} channels`);

  const metrics = await api<{ source: string; avgLockLatencyMs: number }>("/api/metrics/proofs");
  assert.equal(metrics.status, 200);
  assert.ok(metrics.data.avgLockLatencyMs > 0);
  console.log(`  /api/metrics/proofs ok: source=${metrics.data.source}`);

  console.log("\n=== [2] Live CASH_OUT Lifecycle + SSE + Unauthorized Settle Probe (2 CKB) ===");
  const cashOutSecrets = genSecretPair();
  const prematureRes = await api<{ code: string }>("/api/trades", {
    method: "POST",
    body: JSON.stringify({
      direction: "CASH_OUT",
      corridor: "IDR",
      asset: "CKB",
      amountUnits: "200000000",
      displayAmount: "2",
      fiatAmount: "32500",
      agentId: "agent-jakarta",
      paymentHash: cashOutSecrets.paymentHash,
      allowMpp: false,
      allowTrampoline: false,
      preimage: cashOutSecrets.preimage,
    }),
  });
  assert.equal(prematureRes.status, 400);
  assert.equal(prematureRes.data.code, "PREMATURE_PREIMAGE");
  console.log("  premature preimage on POST /api/trades rejected (400)");

  const createdOut = await api<{ id: string; status: string; invoiceAddress: string }>("/api/trades", {
    method: "POST",
    body: JSON.stringify({
      direction: "CASH_OUT",
      corridor: "IDR",
      asset: "CKB",
      amountUnits: "200000000",
      displayAmount: "2",
      fiatAmount: "32500",
      agentId: "agent-jakarta",
      paymentHash: cashOutSecrets.paymentHash,
      allowMpp: false,
      allowTrampoline: false,
    }),
  });
  assert.equal(createdOut.status, 201);
  assert.equal(createdOut.data.status, "INVOICE_ISSUED");
  const outId = createdOut.data.id;

  const sse = await collectSseStatuses(outId, "SETTLED");
  await new Promise((r) => setTimeout(r, 150));

  const lockedOut = await api<{ status: string; lockLatencyMs: number }>(`/api/trades/${outId}/lock`, {
    method: "POST",
    body: "{}",
  });
  assert.equal(lockedOut.status, 200);
  assert.equal(lockedOut.data.status, "LOCKED_IN_FLIGHT");
  console.log(`  CASH_OUT locked in ${lockedOut.data.lockLatencyMs}ms`);

  const probe = await api<{ rejected: boolean; error: string }>(
    `/api/trades/${outId}/probe-unauthorized-settle`,
    { method: "POST", cookie: demoCookie, body: "{}" }
  );
  assert.equal(probe.status, 200);
  assert.equal(probe.data.rejected, true);
  console.log(`  unauthorized settle probe rejected by live fnn: ${probe.data.error}`);

  const fiatOut = await api<{ status: string }>(`/api/trades/${outId}/fiat-sent`, {
    method: "POST",
    cookie: demoCookie,
    body: JSON.stringify({ fiatReference: "BRI-M23-TEST-001" }),
  });
  assert.equal(fiatOut.status, 200);
  assert.equal(fiatOut.data.status, "FIAT_MARKED_SENT");

  const settledOut = await api<{ status: string; settleLatencyMs: number }>(
    `/api/trades/${outId}/release`,
    {
      method: "POST",
      body: JSON.stringify({ preimage: cashOutSecrets.preimage }),
    }
  );
  assert.equal(settledOut.status, 200);
  assert.equal(settledOut.data.status, "SETTLED");
  await new Promise((r) => setTimeout(r, 250));
  sse.stop();
  console.log(`  CASH_OUT settled in ${settledOut.data.settleLatencyMs}ms; SSE statuses=[${sse.statuses.join(" -> ")}]`);
  assert.ok(sse.statuses.includes("LOCKED_IN_FLIGHT"));
  assert.ok(sse.statuses.includes("SETTLED"));

  console.log("\n=== [3] Live CASH_IN Lifecycle (2 CKB: agent-lagos -> customer) ===");
  const cashInSecrets = genSecretPair();
  const createdIn = await api<{ id: string; status: string; paymentHash: string | null }>("/api/trades", {
    method: "POST",
    body: JSON.stringify({
      direction: "CASH_IN",
      corridor: "NGN",
      asset: "CKB",
      amountUnits: "200000000",
      displayAmount: "2",
      fiatAmount: "3220",
      agentId: "agent-lagos",
      paymentHash: null,
      allowMpp: false,
      allowTrampoline: false,
    }),
  });
  assert.equal(createdIn.status, 201);
  assert.equal(createdIn.data.status, "CREATED");
  assert.equal(createdIn.data.paymentHash, null);
  const inId = createdIn.data.id;

  const acceptedIn = await api<{ status: string; invoiceAddress: string }>(`/api/trades/${inId}/accept`, {
    method: "POST",
    body: JSON.stringify({ paymentHash: cashInSecrets.paymentHash }),
  });
  assert.equal(acceptedIn.status, 200);
  assert.equal(acceptedIn.data.status, "INVOICE_ISSUED");

  const lockedIn = await api<{ status: string; lockLatencyMs: number }>(`/api/trades/${inId}/lock`, {
    method: "POST",
    body: "{}",
  });
  assert.equal(lockedIn.status, 200);
  assert.equal(lockedIn.data.status, "LOCKED_IN_FLIGHT");

  const fiatIn = await api<{ status: string }>(`/api/trades/${inId}/fiat-sent`, {
    method: "POST",
    cookie: demoCookie,
    body: JSON.stringify({ fiatReference: "GTB-CASHIN-002" }),
  });
  assert.equal(fiatIn.status, 200);
  assert.equal(fiatIn.data.status, "FIAT_MARKED_SENT");

  const settledIn = await api<{ status: string; settleLatencyMs: number }>(
    `/api/trades/${inId}/release`,
    {
      method: "POST",
      body: JSON.stringify({ preimage: cashInSecrets.preimage }),
    }
  );
  assert.equal(settledIn.status, 200);
  assert.equal(settledIn.data.status, "SETTLED");
  console.log(`  CASH_IN lock=${lockedIn.data.lockLatencyMs}ms, settle=${settledIn.data.settleLatencyMs}ms -> SETTLED`);

  console.log("\n=== [4] Live Circular Rebalance (agent-jakarta) ===");
  const reb = await api<{ agentId: string; paymentHash: string; feeUnits: string }>(
    "/api/agents/agent-jakarta/rebalance",
    {
      method: "POST",
      cookie: demoCookie,
      body: JSON.stringify({ amountUnits: "200000000" }),
    }
  );
  assert.equal(reb.status, 200);
  assert.ok(reb.data.paymentHash.startsWith("0x"));
  console.log(`  rebalance ok: paymentHash=${reb.data.paymentHash} fee=${reb.data.feeUnits}`);

  console.log("\nALL M2.3 LIVE API + SSE INTEGRATION CHECKS PASSED!");
}

main().catch((err) => {
  console.error("M2.3 integration test failed:", err);
  process.exit(1);
});
