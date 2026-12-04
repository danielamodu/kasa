import type {
  AcceptTradeRequest,
  AgentId,
  AgentListing,
  ApiErrorResponse,
  CancelTradeRequest,
  CreateTradeRequest,
  FiatSentRequest,
  NetworkGraphSnapshot,
  ProbeUnauthorizedSettleResponse,
  ProofMetrics,
  ReleaseTradeRequest,
  TradeEvent,
  TradeRecord,
} from "./api-types.generated";

export interface HealthResponse {
  status: string;
  nodes: Array<{
    role: string;
    online: boolean;
    pubkey: string | null;
    channelCount: number;
  }>;
  timestamp: number;
}

export interface SessionResponse {
  role: "customer" | "agent" | "demo";
  authenticated: boolean;
}

export interface RebalanceResponse {
  agentId: AgentId;
  paymentHash: string;
  feeUnits: string;
  amountUnits: string;
}

export class KasaApiError extends Error {
  readonly code: string;
  readonly status: number;

  constructor(code: string, message: string, status: number) {
    super(message);
    this.name = "KasaApiError";
    this.code = code;
    this.status = status;
  }
}

async function requestJson<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    credentials: "include",
    headers: {
      "Content-Type": "application/json",
      ...(init?.headers ?? {}),
    },
    ...init,
  });

  if (!res.ok) {
    let errBody: ApiErrorResponse | null = null;
    try {
      errBody = (await res.json()) as ApiErrorResponse;
    } catch {
      // Fall back to HTTP status text.
    }
    throw new KasaApiError(
      errBody?.code ?? `HTTP_${res.status}`,
      errBody?.error ?? res.statusText,
      res.status
    );
  }

  return (await res.json()) as T;
}

export function getHealth(): Promise<HealthResponse> {
  return requestJson<HealthResponse>("/api/health");
}

export function createSession(
  role: "customer" | "agent" | "demo"
): Promise<SessionResponse> {
  return requestJson<SessionResponse>("/api/session", {
    method: "POST",
    body: JSON.stringify({ role }),
  });
}

export function getAgents(): Promise<AgentListing[]> {
  return requestJson<AgentListing[]>("/api/agents");
}

export function rebalanceAgent(
  agentId: AgentId,
  amountUnits?: string,
  adminSecret?: string
): Promise<RebalanceResponse> {
  const headers: Record<string, string> = {};
  if (adminSecret) {
    headers["X-Admin-Secret"] = adminSecret;
  }
  return requestJson<RebalanceResponse>(`/api/agents/${agentId}/rebalance`, {
    method: "POST",
    headers,
    body: JSON.stringify(amountUnits ? { amountUnits } : {}),
  });
}

export function getNetworkGraph(): Promise<NetworkGraphSnapshot> {
  return requestJson<NetworkGraphSnapshot>("/api/network/graph");
}

export function getProofMetrics(): Promise<ProofMetrics> {
  return requestJson<ProofMetrics>("/api/metrics/proofs");
}

export function listTrades(): Promise<TradeRecord[]> {
  return requestJson<TradeRecord[]>("/api/trades");
}

export function getTrade(tradeId: string): Promise<TradeRecord> {
  return requestJson<TradeRecord>(`/api/trades/${encodeURIComponent(tradeId)}`);
}

export function createTrade(payload: CreateTradeRequest): Promise<TradeRecord> {
  return requestJson<TradeRecord>("/api/trades", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export function acceptTrade(
  tradeId: string,
  payload: AcceptTradeRequest
): Promise<TradeRecord> {
  return requestJson<TradeRecord>(
    `/api/trades/${encodeURIComponent(tradeId)}/accept`,
    {
      method: "POST",
      body: JSON.stringify(payload),
    }
  );
}

export function lockTrade(tradeId: string): Promise<TradeRecord> {
  return requestJson<TradeRecord>(
    `/api/trades/${encodeURIComponent(tradeId)}/lock`,
    { method: "POST", body: "{}" }
  );
}

export function markFiatSent(
  tradeId: string,
  payload: FiatSentRequest
): Promise<TradeRecord> {
  return requestJson<TradeRecord>(
    `/api/trades/${encodeURIComponent(tradeId)}/fiat-sent`,
    {
      method: "POST",
      body: JSON.stringify(payload),
    }
  );
}

export function releaseTrade(
  tradeId: string,
  payload: ReleaseTradeRequest
): Promise<TradeRecord> {
  return requestJson<TradeRecord>(
    `/api/trades/${encodeURIComponent(tradeId)}/release`,
    {
      method: "POST",
      body: JSON.stringify(payload),
    }
  );
}

export function cancelTrade(
  tradeId: string,
  payload: CancelTradeRequest = {}
): Promise<TradeRecord> {
  return requestJson<TradeRecord>(
    `/api/trades/${encodeURIComponent(tradeId)}/cancel`,
    {
      method: "POST",
      body: JSON.stringify(payload),
    }
  );
}

export function probeUnauthorizedSettle(
  tradeId: string
): Promise<ProbeUnauthorizedSettleResponse> {
  return requestJson<ProbeUnauthorizedSettleResponse>(
    `/api/trades/${encodeURIComponent(tradeId)}/probe-unauthorized-settle`,
    { method: "POST", body: "{}" }
  );
}

export function subscribeTradeEvents(
  tradeId: string,
  onEvent: (event: TradeEvent) => void,
  onError?: (err: Event) => void
): () => void {
  const es = new EventSource(
    `/api/trades/${encodeURIComponent(tradeId)}/events`,
    { withCredentials: true }
  );

  const handleMessage = (ev: MessageEvent<string>) => {
    try {
      const parsed = JSON.parse(ev.data) as TradeEvent;
      onEvent(parsed);
    } catch {
      // Ignore non-JSON keepalive payloads.
    }
  };

  es.onmessage = handleMessage;
  es.addEventListener("trade", handleMessage as EventListener);

  if (onError) {
    es.onerror = onError;
  }

  return () => {
    es.close();
  };
}
