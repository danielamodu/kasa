use crate::errors::FiberError;
use crate::types::Script;

/// Number of decimal places for both CKB (Shannons) and RUSD UDT base units.
pub const DECIMALS: u32 = 8;

/// Base units per 1 whole RUSD or 1 whole CKB (`10^8`).
pub const UNITS_PER_WHOLE: u128 = 100_000_000;

/// Minimum channel reserve per side on CKB Pudge Testnet (`99 CKB` = `9,900,000,000` Shannons).
pub const MIN_CHANNEL_RESERVE_UNITS: u128 = 99 * UNITS_PER_WHOLE;

/// Verified CKB Pudge Testnet whitelisted RUSD UDT type script `code_hash`.
pub const RUSD_CODE_HASH: &str =
    "0x1142755a044bf2ee358cba9f2da187ce928c91cd4dc8692ded0337efa677d21a";

/// Verified CKB Pudge Testnet whitelisted RUSD UDT type script `hash_type`.
pub const RUSD_HASH_TYPE: &str = "type";

/// Verified CKB Pudge Testnet whitelisted RUSD UDT type script `args`.
pub const RUSD_ARGS: &str =
    "0x878fcc6f1f08d48e87bb1c3b3d5083f23f8a39c5d5c764f253b55b998526439b";

/// Returns the canonical CKB Pudge Testnet `RUSD` UDT type script.
pub fn rusd_udt_type_script() -> Script {
    Script {
        code_hash: RUSD_CODE_HASH.to_string(),
        hash_type: RUSD_HASH_TYPE.to_string(),
        args: RUSD_ARGS.to_string(),
    }
}

/// Checks whether a `Script` matches the canonical Testnet `RUSD` UDT type script.
pub fn is_rusd_script(script: &Script) -> bool {
    script.code_hash.eq_ignore_ascii_case(RUSD_CODE_HASH)
        && script.hash_type.eq_ignore_ascii_case(RUSD_HASH_TYPE)
        && script.args.eq_ignore_ascii_case(RUSD_ARGS)
}

/// Formats a `u128` base-unit amount (`10^8` = `1.0`) as an exact decimal string with zero float rounding.
pub fn format_units(units: u128) -> String {
    let whole = units / UNITS_PER_WHOLE;
    let frac = units % UNITS_PER_WHOLE;
    if frac == 0 {
        return whole.to_string();
    }
    let frac_padded = format!("{frac:08}");
    let trimmed = frac_padded.trim_end_matches('0');
    format!("{whole}.{trimmed}")
}

/// Parses an integer or decimal string (up to 8 decimal places) into exact `u128` base units (`10^8` = `1.0`).
pub fn parse_units(input: &str) -> Result<u128, FiberError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(FiberError::InvalidAmount("empty amount string".to_string()));
    }
    if trimmed.starts_with('-') {
        return Err(FiberError::InvalidAmount(format!(
            "negative amount is not allowed: {trimmed}"
        )));
    }

    let (whole_str, frac_str) = match trimmed.split_once('.') {
        Some((w, f)) => {
            if f.contains('.') {
                return Err(FiberError::InvalidAmount(format!(
                    "multiple decimal points in amount: {trimmed}"
                )));
            }
            (w, f)
        }
        None => (trimmed, ""),
    };

    if whole_str.is_empty() && frac_str.is_empty() {
        return Err(FiberError::InvalidAmount(format!("invalid amount: {trimmed}")));
    }
    if !whole_str.chars().all(|c| c.is_ascii_digit())
        || !frac_str.chars().all(|c| c.is_ascii_digit())
    {
        return Err(FiberError::InvalidAmount(format!(
            "non-digit character in amount: {trimmed}"
        )));
    }
    if frac_str.len() > DECIMALS as usize {
        return Err(FiberError::InvalidAmount(format!(
            "precision exceeds {DECIMALS} decimals: {trimmed}"
        )));
    }

    let whole: u128 = if whole_str.is_empty() {
        0
    } else {
        whole_str
            .parse::<u128>()
            .map_err(|e| FiberError::InvalidAmount(format!("amount overflow: {e}")))?
    };

    let frac: u128 = if frac_str.is_empty() {
        0
    } else {
        let padded = format!("{frac_str:0<8}");
        padded
            .parse::<u128>()
            .map_err(|e| FiberError::InvalidAmount(format!("fraction parse error: {e}")))?
    };

    whole
        .checked_mul(UNITS_PER_WHOLE)
        .and_then(|w| w.checked_add(frac))
        .ok_or_else(|| FiberError::InvalidAmount(format!("u128 overflow for amount: {trimmed}")))
}

/// Encodes a `u128` base-unit value as a lowercase `0x`-prefixed hex string for `fnn` JSON-RPC.
pub fn u128_to_hex(value: u128) -> String {
    format!("0x{value:x}")
}

/// Decodes a `0x`-prefixed (or bare) hex string from `fnn` JSON-RPC into `u128`.
pub fn hex_to_u128(hex_str: &str) -> Result<u128, FiberError> {
    let stripped = hex_str
        .trim()
        .strip_prefix("0x")
        .or_else(|| hex_str.trim().strip_prefix("0X"))
        .unwrap_or_else(|| hex_str.trim());

    if stripped.is_empty() {
        return Err(FiberError::InvalidAmount("empty hex amount".to_string()));
    }

    u128::from_str_radix(stripped, 16)
        .map_err(|e| FiberError::InvalidAmount(format!("invalid hex '{hex_str}': {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rusd_script_constants_match_testnet() {
        let script = rusd_udt_type_script();
        assert_eq!(
            script.code_hash,
            "0x1142755a044bf2ee358cba9f2da187ce928c91cd4dc8692ded0337efa677d21a"
        );
        assert_eq!(script.hash_type, "type");
        assert_eq!(
            script.args,
            "0x878fcc6f1f08d48e87bb1c3b3d5083f23f8a39c5d5c764f253b55b998526439b"
        );
        assert!(is_rusd_script(&script));

        let mut upper = script.clone();
        upper.code_hash = upper.code_hash.to_uppercase();
        assert!(is_rusd_script(&upper));
    }

    #[test]
    fn exact_u128_format_and_parse_zero_float_rounding() {
        assert_eq!(format_units(0), "0");
        assert_eq!(format_units(1), "0.00000001");
        assert_eq!(format_units(10_000_000), "0.1");
        assert_eq!(format_units(100_000_000), "1");
        assert_eq!(format_units(150_000_000), "1.5");
        assert_eq!(format_units(1_234_567_890), "12.3456789");
        assert_eq!(format_units(1_000_000_001), "10.00000001");

        assert_eq!(parse_units("0").unwrap(), 0);
        assert_eq!(parse_units("0.00000001").unwrap(), 1);
        assert_eq!(parse_units(".5").unwrap(), 50_000_000);
        assert_eq!(parse_units("1").unwrap(), 100_000_000);
        assert_eq!(parse_units("12.3456789").unwrap(), 1_234_567_890);
        assert_eq!(parse_units("1000000000.00000001").unwrap(), 100_000_000_000_000_001);

        assert!(parse_units("").is_err());
        assert!(parse_units("-1").is_err());
        assert!(parse_units("1.123456789").is_err());
        assert!(parse_units("1.2.3").is_err());
        assert!(parse_units("12abc").is_err());
    }

    #[test]
    fn hex_roundtrip() {
        assert_eq!(u128_to_hex(1_000_000_000), "0x3b9aca00");
        assert_eq!(hex_to_u128("0x3b9aca00").unwrap(), 1_000_000_000);
        assert_eq!(hex_to_u128("0x927c00").unwrap(), 9_600_000);
        assert_eq!(hex_to_u128("0X0").unwrap(), 0);
        assert!(hex_to_u128("0x").is_err());
    }
}
