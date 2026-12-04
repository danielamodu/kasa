use thiserror::Error;

/// Normalized error taxonomy for Fiber Network (`fnn v0.10.1`) RPC operations.
#[derive(Debug, Error)]
pub enum FiberError {
    #[error("insufficient channel liquidity: {0}")]
    InsufficientLiquidity(String),

    #[error("invoice failed anti-tamper verification: {0}")]
    InvoiceTampered(String),

    #[error("invoice expired: {0}")]
    InvoiceExpired(String),

    #[error("payment preimage mismatch: {0}")]
    PreimageMismatch(String),

    #[error("channel unavailable: {0}")]
    ChannelUnavailable(String),

    #[error("concurrent state modification: {0}")]
    ConcurrentModification(String),

    #[error("fiber node unreachable: {0}")]
    NodeUnreachable(String),

    #[error("fiber rpc error ({code}): {message}")]
    RpcError { code: i64, message: String },

    #[error("invalid amount format: {0}")]
    InvalidAmount(String),
}

impl FiberError {
    /// Maps raw JSON-RPC error codes and messages from `fnn v0.10.1` into semantic variants.
    pub fn from_rpc_error(code: i64, message: impl Into<String>) -> Self {
        let msg = message.into();
        let lower = msg.to_ascii_lowercase();

        if lower.contains("hash mismatch") || lower.contains("preimage") {
            return Self::PreimageMismatch(msg);
        }
        if lower.contains("invoiceexpired") || lower.contains("invoice expired") || lower.contains("expired") {
            return Self::InvoiceExpired(msg);
        }
        if lower.contains("insufficient")
            || lower.contains("no path found")
            || lower.contains("failed to build route")
            || lower.contains("balance not enough")
        {
            return Self::InsufficientLiquidity(msg);
        }
        if lower.contains("channel")
            && (lower.contains("not ready")
                || lower.contains("unavailable")
                || lower.contains("closed")
                || lower.contains("not found"))
        {
            return Self::ChannelUnavailable(msg);
        }
        if lower.contains("already") || lower.contains("concurrent") || lower.contains("invoicecancelled") {
            return Self::ConcurrentModification(msg);
        }

        Self::RpcError { code, message: msg }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_fnn_rpc_errors_to_semantic_variants() {
        assert!(matches!(
            FiberError::from_rpc_error(-32000, "Hash mismatch"),
            FiberError::PreimageMismatch(_)
        ));
        assert!(matches!(
            FiberError::from_rpc_error(-32000, "InvoiceExpired"),
            FiberError::InvoiceExpired(_)
        ));
        assert!(matches!(
            FiberError::from_rpc_error(-32000, "Failed to build route: no path found"),
            FiberError::InsufficientLiquidity(_)
        ));
        assert!(matches!(
            FiberError::from_rpc_error(-32000, "Channel not ready"),
            FiberError::ChannelUnavailable(_)
        ));
        assert!(matches!(
            FiberError::from_rpc_error(-32000, "Invoice already settled"),
            FiberError::ConcurrentModification(_)
        ));
        assert!(matches!(
            FiberError::from_rpc_error(-32601, "Method not found"),
            FiberError::RpcError { code: -32601, .. }
        ));
    }
}
