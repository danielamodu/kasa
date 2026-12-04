use crate::models::{AgentId, AssetSymbol, CorridorCode, TradeDirection, TradeRecord, TradeStatus};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("corrupt database row: {0}")]
    CorruptRow(String),
}

#[derive(Debug, Clone, FromRow)]
struct TradeRow {
    id: String,
    direction: String,
    corridor: String,
    asset: String,
    amount_units: String,
    display_amount: String,
    fiat_amount: String,
    agent_id: String,
    payment_hash: Option<String>,
    invoice_address: Option<String>,
    allow_mpp: i64,
    allow_trampoline: i64,
    status: String,
    fiat_reference: Option<String>,
    preimage: Option<String>,
    lock_latency_ms: Option<i64>,
    settle_latency_ms: Option<i64>,
    route_hops: Option<i64>,
    channel_outpoint: Option<String>,
    error_message: Option<String>,
    expires_at: i64,
    created_at: i64,
    updated_at: i64,
}

impl TryFrom<TradeRow> for TradeRecord {
    type Error = DbError;

    fn try_from(row: TradeRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            direction: TradeDirection::from_db(&row.direction).map_err(DbError::CorruptRow)?,
            corridor: CorridorCode::from_db(&row.corridor).map_err(DbError::CorruptRow)?,
            asset: AssetSymbol::from_db(&row.asset).map_err(DbError::CorruptRow)?,
            amount_units: row.amount_units,
            display_amount: row.display_amount,
            fiat_amount: row.fiat_amount,
            agent_id: AgentId::from_db(&row.agent_id).map_err(DbError::CorruptRow)?,
            payment_hash: row.payment_hash,
            invoice_address: row.invoice_address,
            allow_mpp: row.allow_mpp != 0,
            allow_trampoline: row.allow_trampoline != 0,
            status: TradeStatus::from_db(&row.status).map_err(DbError::CorruptRow)?,
            fiat_reference: row.fiat_reference,
            preimage: row.preimage,
            lock_latency_ms: row.lock_latency_ms,
            settle_latency_ms: row.settle_latency_ms,
            route_hops: row.route_hops,
            channel_outpoint: row.channel_outpoint,
            error_message: row.error_message,
            expires_at: row.expires_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

#[derive(Debug, Clone)]
pub struct TradeStore {
    pool: SqlitePool,
}

impl TradeStore {
    /// Connects to SQLite with WAL mode + 5000ms busy_timeout and runs embedded migrations.
    pub async fn connect(database_url: &str) -> Result<Self, DbError> {
        let options = SqliteConnectOptions::from_str(database_url)?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_millis(5000))
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(8)
            .connect_with(options)
            .await?;

        sqlx::query("PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 5000;")
            .execute(&pool)
            .await?;

        sqlx::migrate!("./migrations").run(&pool).await?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn insert_trade(&self, trade: &TradeRecord) -> Result<(), DbError> {
        sqlx::query(
            r#"
            INSERT INTO trades (
                id, direction, corridor, asset, amount_units, display_amount, fiat_amount,
                agent_id, payment_hash, invoice_address, allow_mpp, allow_trampoline,
                status, fiat_reference, preimage, lock_latency_ms, settle_latency_ms,
                route_hops, channel_outpoint, error_message, expires_at, created_at, updated_at
            ) VALUES (
                ?, ?, ?, ?, ?, ?, ?,
                ?, ?, ?, ?, ?,
                ?, ?, ?, ?, ?,
                ?, ?, ?, ?, ?, ?
            )
            "#,
        )
        .bind(&trade.id)
        .bind(trade.direction.as_str())
        .bind(trade.corridor.as_str())
        .bind(trade.asset.as_str())
        .bind(&trade.amount_units)
        .bind(&trade.display_amount)
        .bind(&trade.fiat_amount)
        .bind(trade.agent_id.as_str())
        .bind(&trade.payment_hash)
        .bind(&trade.invoice_address)
        .bind(if trade.allow_mpp { 1_i64 } else { 0_i64 })
        .bind(if trade.allow_trampoline { 1_i64 } else { 0_i64 })
        .bind(trade.status.as_str())
        .bind(&trade.fiat_reference)
        .bind(&trade.preimage)
        .bind(trade.lock_latency_ms)
        .bind(trade.settle_latency_ms)
        .bind(trade.route_hops)
        .bind(&trade.channel_outpoint)
        .bind(&trade.error_message)
        .bind(trade.expires_at)
        .bind(trade.created_at)
        .bind(trade.updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_trade(&self, id: &str) -> Result<Option<TradeRecord>, DbError> {
        let row: Option<TradeRow> = sqlx::query_as("SELECT * FROM trades WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        row.map(TradeRecord::try_from).transpose()
    }

    pub async fn update_trade(&self, trade: &TradeRecord) -> Result<(), DbError> {
        sqlx::query(
            r#"
            UPDATE trades SET
                payment_hash = ?,
                invoice_address = ?,
                status = ?,
                fiat_reference = ?,
                preimage = ?,
                lock_latency_ms = ?,
                settle_latency_ms = ?,
                route_hops = ?,
                channel_outpoint = ?,
                error_message = ?,
                updated_at = ?
            WHERE id = ?
            "#,
        )
        .bind(&trade.payment_hash)
        .bind(&trade.invoice_address)
        .bind(trade.status.as_str())
        .bind(&trade.fiat_reference)
        .bind(&trade.preimage)
        .bind(trade.lock_latency_ms)
        .bind(trade.settle_latency_ms)
        .bind(trade.route_hops)
        .bind(&trade.channel_outpoint)
        .bind(&trade.error_message)
        .bind(trade.updated_at)
        .bind(&trade.id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_trades(
        &self,
        status: Option<TradeStatus>,
        agent_id: Option<AgentId>,
    ) -> Result<Vec<TradeRecord>, DbError> {
        let rows: Vec<TradeRow> = match (status, agent_id) {
            (Some(s), Some(a)) => {
                sqlx::query_as(
                    "SELECT * FROM trades WHERE status = ? AND agent_id = ? ORDER BY created_at DESC",
                )
                .bind(s.as_str())
                .bind(a.as_str())
                .fetch_all(&self.pool)
                .await?
            }
            (Some(s), None) => {
                sqlx::query_as("SELECT * FROM trades WHERE status = ? ORDER BY created_at DESC")
                    .bind(s.as_str())
                    .fetch_all(&self.pool)
                    .await?
            }
            (None, Some(a)) => {
                sqlx::query_as("SELECT * FROM trades WHERE agent_id = ? ORDER BY created_at DESC")
                    .bind(a.as_str())
                    .fetch_all(&self.pool)
                    .await?
            }
            (None, None) => {
                sqlx::query_as("SELECT * FROM trades ORDER BY created_at DESC")
                    .fetch_all(&self.pool)
                    .await?
            }
        };

        rows.into_iter().map(TradeRecord::try_from).collect()
    }

    pub async fn list_active_trades(&self) -> Result<Vec<TradeRecord>, DbError> {
        let rows: Vec<TradeRow> = sqlx::query_as(
            "SELECT * FROM trades WHERE status IN ('CREATED', 'INVOICE_ISSUED', 'LOCKED_IN_FLIGHT', 'FIAT_MARKED_SENT') ORDER BY created_at ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TradeRecord::try_from).collect()
    }

    pub async fn list_expirable_trades(&self, now_ms: i64) -> Result<Vec<TradeRecord>, DbError> {
        let rows: Vec<TradeRow> = sqlx::query_as(
            "SELECT * FROM trades WHERE status IN ('CREATED', 'INVOICE_ISSUED') AND expires_at <= ? ORDER BY expires_at ASC",
        )
        .bind(now_ms)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TradeRecord::try_from).collect()
    }
}
