pub mod grocery;
pub mod inject;
pub mod push;

use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;
use worker::{Env, Result};

/// A device record safe to return through the API.
///
/// The token hash is deliberately excluded.
#[derive(Debug, Serialize, Deserialize)]
pub struct DeviceRecord {
    pub device_id: i64,
    pub device_name: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub revoked_at: Option<String>,
}

/// Executes a minimal query to verify that the D1 binding is accessible.
pub async fn connection_probe(env: &Env) -> Result<Option<i32>> {
    let db = env.d1("database")?;

    db.prepare("SELECT 1 AS value")
        .first::<i32>(Some("value"))
        .await
}

/// Creates a device only if the active-device limit has not been reached.
///
/// The limit check and insert happen in one SQL statement, avoiding a
/// separate COUNT-then-INSERT race.
pub async fn create_device(
    env: &Env,
    device_name: &str,
    token_hash: &str,
    max_active_devices: u32,
) -> Result<Option<i64>> {
    let db = env.d1("database")?;

    db.prepare(
        "
        INSERT INTO devices (device_name, token_hash)
        SELECT ?1, ?2
        WHERE (
            SELECT COUNT(*)
            FROM devices
            WHERE revoked_at IS NULL
        ) < ?3
        RETURNING device_id
        ",
    )
    .bind(&[
        JsValue::from_str(device_name),
        JsValue::from_str(token_hash),
        JsValue::from_f64(max_active_devices as f64),
    ])?
    .first::<i64>(Some("device_id"))
    .await
}

/// Validates a token hash and updates the device's last-used timestamp.
///
/// Revoked devices cannot authenticate.
pub async fn find_active_device(env: &Env, token_hash: &str) -> Result<Option<i64>> {
    let db = env.d1("database")?;

    db.prepare(
        "
        UPDATE devices
        SET last_used_at = CURRENT_TIMESTAMP
        WHERE token_hash = ?1
          AND revoked_at IS NULL
        RETURNING device_id
        ",
    )
    .bind(&[JsValue::from_str(token_hash)])?
    .first::<i64>(Some("device_id"))
    .await
}

/// Returns device records, including revoked devices.
///
/// This lets the settings interface show which devices have been revoked.
pub async fn list_devices(env: &Env) -> Result<Vec<DeviceRecord>> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            SELECT
                device_id,
                device_name,
                created_at,
                last_used_at,
                revoked_at
            FROM devices
            ORDER BY
                revoked_at IS NOT NULL ASC,
                created_at DESC
            ",
        )
        .all()
        .await?;

    result.results::<DeviceRecord>()
}

/// Revokes an active device.
///
/// Returns false if the device does not exist or was already revoked.
pub async fn revoke_device(env: &Env, device_id: i64) -> Result<bool> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            UPDATE devices
            SET revoked_at = CURRENT_TIMESTAMP
            WHERE device_id = ?1
              AND revoked_at IS NULL
            RETURNING device_id
            ",
        )
        .bind(&[JsValue::from_f64(device_id as f64)])?
        .first::<i64>(Some("device_id"))
        .await?;

    Ok(result.is_some())
}
