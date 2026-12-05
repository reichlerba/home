use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use worker::{Env, Error, Request, Result};

use crate::database;

/// Validates the enrollment secret against the Worker secret.
///
/// The secret is never stored in D1 or sent to the frontend as configuration.
pub fn validate_enrollment_secret(env: &Env, supplied_secret: &str) -> Result<bool> {
    let expected_secret = env.secret("DEVICE_ENROLLMENT_SECRET")?;
    let expected_secret = expected_secret.to_string();

    if expected_secret.len() != supplied_secret.len() {
        return Ok(false);
    }

    Ok(bool::from(
        expected_secret.as_bytes().ct_eq(supplied_secret.as_bytes()),
    ))
}

/// Generates a cryptographically secure 256-bit device token.
///
/// The returned token is 64 hexadecimal characters.
pub fn generate_device_token() -> Result<String> {
    let mut bytes = [0_u8; 32];

    getrandom::fill(&mut bytes)
        .map_err(|_| Error::RustError("Secure token generation failed".to_string()))?;

    Ok(hex::encode(bytes))
}

/// Hashes a device token using SHA-256.
///
/// Only this hash is stored in the database.
pub(crate) fn hash_device_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}

/// Extracts a Bearer token from the Authorization header.
pub fn bearer_token(request: &Request) -> Result<Option<String>> {
    let Some(header) = request.headers().get("Authorization")? else {
        return Ok(None);
    };

    let Some(token) = header.strip_prefix("Bearer ") else {
        return Ok(None);
    };

    if token.is_empty() {
        return Ok(None);
    }

    Ok(Some(token.to_string()))
}

/// Authenticates a device token and returns its device ID.
///
/// Malformed, unknown, and revoked tokens all return None.
pub async fn authenticate_device(env: &Env, token: &str) -> Result<Option<i64>> {
    // Generated tokens are exactly 32 bytes encoded as 64 hex characters.
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Ok(None);
    }

    let token_hash = hash_device_token(token);

    database::find_active_device(env, &token_hash).await
}
