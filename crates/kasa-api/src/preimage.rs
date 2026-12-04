use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PreimageError {
    #[error("value must be a 0x-prefixed 32-byte hex string")]
    InvalidHexFormat,
    #[error("preimage SHA-256 hash does not match payment_hash")]
    HashMismatch,
}

/// Parses a `0x`-prefixed 32-byte hex string into a `[u8; 32]`.
pub fn parse_hex32(input: &str) -> Result<[u8; 32], PreimageError> {
    let hex_body = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .ok_or(PreimageError::InvalidHexFormat)?;

    if hex_body.len() != 64 {
        return Err(PreimageError::InvalidHexFormat);
    }

    let bytes = hex::decode(hex_body).map_err(|_| PreimageError::InvalidHexFormat)?;
    let arr: [u8; 32] = bytes
        .try_into()
        .map_err(|_| PreimageError::InvalidHexFormat)?;
    Ok(arr)
}

/// Normalizes a `0x`-prefixed 32-byte hex string to lowercase `0x...`.
pub fn normalize_hex32(input: &str) -> Result<String, PreimageError> {
    let bytes = parse_hex32(input)?;
    Ok(format!("0x{}", hex::encode(bytes)))
}

/// Computes `0x`-prefixed lowercase SHA-256 digest of a `0x`-prefixed 32-byte hex `preimage`.
pub fn compute_payment_hash(preimage: &str) -> Result<String, PreimageError> {
    let preimage_bytes = parse_hex32(preimage)?;
    let digest = Sha256::digest(preimage_bytes);
    Ok(format!("0x{}", hex::encode(digest)))
}

/// Verifies that `Sha256(preimage) == expected_payment_hash`.
/// Both arguments must be `0x`-prefixed 32-byte hex strings.
pub fn verify_preimage(preimage: &str, expected_payment_hash: &str) -> Result<(), PreimageError> {
    let preimage_bytes = parse_hex32(preimage)?;
    let expected_bytes = parse_hex32(expected_payment_hash)?;
    let actual_digest: [u8; 32] = Sha256::digest(preimage_bytes).into();

    if actual_digest != expected_bytes {
        return Err(PreimageError::HashMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_valid_preimage_case_insensitive_hex() {
        let preimage = "0x0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20";
        let hash = compute_payment_hash(preimage).expect("valid preimage");
        assert!(verify_preimage(preimage, &hash).is_ok());
        assert!(verify_preimage(&preimage.to_uppercase(), &hash.to_uppercase()).is_ok());
    }

    #[test]
    fn reject_wrong_preimage_and_bad_format() {
        let preimage = "0x0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20";
        let wrong_hash = "0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
        assert_eq!(
            verify_preimage(preimage, wrong_hash),
            Err(PreimageError::HashMismatch)
        );
        assert_eq!(
            verify_preimage("010203", wrong_hash),
            Err(PreimageError::InvalidHexFormat)
        );
        assert_eq!(
            verify_preimage("0xabcd", wrong_hash),
            Err(PreimageError::InvalidHexFormat)
        );
    }
}
