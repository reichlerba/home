
use serde::Deserialize;
use wasm_bindgen::JsValue;
use worker::{Env, Result};

/// A stored subscription belonging to an active device.
#[derive(Debug, Deserialize)]
pub struct PushSubscriptionRecord {
    pub device_id: i64,
    pub subscription_json: String,
    pub time_zone: String,
}

/// Saves or replaces the push subscription for one device.
///
/// The device ID must come from authenticated request handling,
/// never from a client-supplied JSON field.
pub async fn save_subscription(
    env: &Env,
    device_id: i64,
    subscription_json: &str,
    time_zone: &str,
) -> Result<()> {
    let db = env.d1("database")?;

    db.prepare(
        "
        INSERT INTO push_subscriptions (
            device_id,
            subscription_json,
            time_zone
        )
        VALUES (?1, ?2, ?3)
        ON CONFLICT(device_id) DO UPDATE SET
            subscription_json = excluded.subscription_json,
            time_zone = excluded.time_zone,
            updated_at = CURRENT_TIMESTAMP
        ",
    )
    .bind(&[
        JsValue::from_f64(device_id as f64),
        JsValue::from_str(subscription_json),
        JsValue::from_str(time_zone),
    ])?
    .run()
    .await?;

    Ok(())
}

/// Updates the timezone of an existing subscription.
///
/// If notifications are not enabled on this device, no row is updated.
pub async fn update_time_zone(
    env: &Env,
    device_id: i64,
    time_zone: &str,
) -> Result<bool> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            UPDATE push_subscriptions
            SET
                time_zone = ?1,
                updated_at = CURRENT_TIMESTAMP
            WHERE device_id = ?2
            RETURNING device_id
            ",
        )
        .bind(&[
            JsValue::from_str(time_zone),
            JsValue::from_f64(device_id as f64),
        ])?
        .first::<i64>(Some("device_id"))
        .await?;

    Ok(result.is_some())
}

/// Removes a device's push subscription.
pub async fn delete_subscription(
    env: &Env,
    device_id: i64,
) -> Result<()> {
    let db = env.d1("database")?;

    db.prepare(
        "
        DELETE FROM push_subscriptions
        WHERE device_id = ?1
        ",
    )
    .bind(&[JsValue::from_f64(device_id as f64)])?
    .run()
    .await?;

    Ok(())
}

/// Lists subscriptions belonging only to active devices.
///
/// Revoked devices are deliberately excluded.
pub async fn list_active_subscriptions(
    env: &Env,
) -> Result<Vec<PushSubscriptionRecord>> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            SELECT
                ps.device_id,
                ps.subscription_json,
                ps.time_zone
            FROM push_subscriptions AS ps
            INNER JOIN devices AS d
                ON d.device_id = ps.device_id
            WHERE d.revoked_at IS NULL
            ORDER BY ps.device_id
            ",
        )
        .all()
        .await?;

    result.results::<PushSubscriptionRecord>()
}

/// Checks whether a reminder was already accepted by the push service.
pub async fn has_delivery(
    env: &Env,
    device_id: i64,
    reminder_key: &str,
) -> Result<bool> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            SELECT 1 AS found
            FROM push_deliveries
            WHERE device_id = ?1
              AND reminder_key = ?2
            ",
        )
        .bind(&[
            JsValue::from_f64(device_id as f64),
            JsValue::from_str(reminder_key),
        ])?
        .first::<i64>(Some("found"))
        .await?;

    Ok(result.is_some())
}

/// Records that the push service accepted a notification.
pub async fn record_delivery(
    env: &Env,
    device_id: i64,
    reminder_key: &str,
) -> Result<()> {
    let db = env.d1("database")?;

    db.prepare(
        "
        INSERT OR IGNORE INTO push_deliveries (
            device_id,
            reminder_key
        )
        VALUES (?1, ?2)
        ",
    )
    .bind(&[
        JsValue::from_f64(device_id as f64),
        JsValue::from_str(reminder_key),
    ])?
    .run()
    .await?;

    Ok(())
}
