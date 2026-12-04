-- Kasa initial SQLite schema (WAL mode configured on connection pool)

CREATE TABLE IF NOT EXISTS trades (
    id TEXT PRIMARY KEY NOT NULL,
    direction TEXT NOT NULL CHECK (direction IN ('CASH_OUT', 'CASH_IN')),
    corridor TEXT NOT NULL CHECK (corridor IN ('IDR', 'NGN', 'PHP')),
    asset TEXT NOT NULL CHECK (asset IN ('RUSD', 'CKB')),
    amount_units TEXT NOT NULL,
    display_amount TEXT NOT NULL,
    fiat_amount TEXT NOT NULL,
    agent_id TEXT NOT NULL CHECK (agent_id IN ('agent-jakarta', 'agent-lagos')),
    payment_hash TEXT,
    invoice_address TEXT,
    allow_mpp INTEGER NOT NULL DEFAULT 0,
    allow_trampoline INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL CHECK (status IN (
        'CREATED',
        'INVOICE_ISSUED',
        'LOCKED_IN_FLIGHT',
        'FIAT_MARKED_SENT',
        'SETTLED',
        'CANCELLED',
        'EXPIRED',
        'FAILED'
    )),
    fiat_reference TEXT,
    preimage TEXT,
    lock_latency_ms INTEGER,
    settle_latency_ms INTEGER,
    route_hops INTEGER,
    channel_outpoint TEXT,
    error_message TEXT,
    expires_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_trades_status_expires ON trades (status, expires_at);
CREATE INDEX IF NOT EXISTS idx_trades_created_at ON trades (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_trades_agent_status ON trades (agent_id, status);
