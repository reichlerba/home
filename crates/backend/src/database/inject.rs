use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;
use worker::{Env, Error, Result};

/// A public injection history record.
///
/// Internal database processing fields are deliberately not included.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjectionRecord {
    pub injection_id: i64,
    pub occurred_at_utc_ms: i64,
    pub local_date: String,
    pub local_time: String,
    pub time_zone: String,
    pub side: String,
    pub created_by_device_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjectionSettingsRecord {
    pub interval_days: u16,
    pub reminder_time: String,
    pub override_date: Option<String>,
    pub override_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjectionInventoryRecord {
    pub pens_remaining: u16,
}

#[derive(Debug)]
pub struct InjectionDatabaseState {
    pub injections: Vec<InjectionRecord>,
    pub settings: InjectionSettingsRecord,
    pub inventory: InjectionInventoryRecord,
}

/// Values required to create an injection history record.
pub struct NewInjectionRecord<'a> {
    pub request_id: &'a str,
    pub occurred_at_utc_ms: i64,
    pub local_date: &'a str,
    pub local_time: &'a str,
    pub time_zone: &'a str,
    pub side: &'a str,
}

/// The outcome of recording an injection.
///
/// RequestIdConflict means the client reused an idempotency key with a
/// different payload. It is not an inventory error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordInjectionResult {
    Recorded {
        injection_id: i64,
        inventory_decremented: bool,
    },
    RequestIdConflict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteInjectionResult {
    Deleted,
    NotFound,
    InventoryLimitReached,
}

#[derive(Debug, Deserialize)]
struct StoredInjectionOutcome {
    injection_id: i64,
    occurred_at_utc_ms: i64,
    local_date: String,
    local_time: String,
    time_zone: String,
    side: String,
    created_by_device_id: i64,
    inventory_decremented: i64,
}

/// Loads shared injection state.
///
/// All reads use one D1 session anchored to the primary. This means the
/// settings, inventory, and history reads are sequentially consistent.
pub async fn load_state(env: &Env) -> Result<InjectionDatabaseState> {
    let db = env.d1("database")?;
    let session = db.with_session(Some("first-primary"))?;

    let settings = session
        .prepare(
            "
            SELECT
                interval_days,
                reminder_time,
                override_date,
                override_time
            FROM injection_settings
            WHERE id = 1
            ",
        )
        .first::<InjectionSettingsRecord>(None)
        .await?
        .ok_or_else(|| Error::RustError("Injection settings singleton is missing".to_string()))?;

    let inventory = session
        .prepare(
            "
            SELECT pens_remaining
            FROM injection_inventory
            WHERE id = 1
            ",
        )
        .first::<InjectionInventoryRecord>(None)
        .await?
        .ok_or_else(|| Error::RustError("Injection inventory singleton is missing".to_string()))?;

    let query_result = session
        .prepare(
            "
            SELECT
                injection_id,
                occurred_at_utc_ms,
                local_date,
                local_time,
                time_zone,
                side,
                created_by_device_id
            FROM injections
            ORDER BY
                occurred_at_utc_ms DESC,
                injection_id DESC
            LIMIT 100
            ",
        )
        .all()
        .await?;

    let injections = query_result.results::<InjectionRecord>()?;

    Ok(InjectionDatabaseState {
        injections,
        settings,
        inventory,
    })
}

/// Records an injection and performs all associated persistence changes
/// atomically.
///
/// This operation:
/// 1. Inserts the history event if its request ID has not been used.
/// 2. Decrements inventory if it is currently greater than zero.
/// 3. Records whether this event actually decremented inventory.
/// 4. Clears the manual reminder override for a newly inserted event.
/// 5. Marks the event's internal post-processing as complete.
///
/// If inventory is zero, the event is still recorded and inventory remains
/// zero. There is intentionally no InsufficientPens rejection.
///
/// Repeating an identical request is safe: the existing event is returned
/// and inventory is not decremented again.
pub async fn record_injection(
    env: &Env,
    device_id: i64,
    input: &NewInjectionRecord<'_>,
) -> Result<RecordInjectionResult> {
    let db = env.d1("database")?;

    let statements = vec![
        // 1. Insert a new event. A duplicate request ID does nothing.
        db.prepare(
            "
            INSERT INTO injections (
                request_id,
                occurred_at_utc_ms,
                local_date,
                local_time,
                time_zone,
                side,
                created_by_device_id,
                post_process_pending,
                inventory_decremented
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, 0)
            ON CONFLICT(request_id) DO NOTHING
            ",
        )
        .bind(&[
            JsValue::from_str(input.request_id),
            JsValue::from_f64(input.occurred_at_utc_ms as f64),
            JsValue::from_str(input.local_date),
            JsValue::from_str(input.local_time),
            JsValue::from_str(input.time_zone),
            JsValue::from_str(input.side),
            JsValue::from_f64(device_id as f64),
        ])?,
        // 2. Decrement inventory only for this newly inserted event.
        //
        // If pens_remaining is already zero, this updates no rows.
        db.prepare(
            "
            UPDATE injection_inventory
            SET pens_remaining = pens_remaining - 1
            WHERE id = 1
              AND pens_remaining > 0
              AND EXISTS (
                  SELECT 1
                  FROM injections
                  WHERE request_id = ?1
                    AND post_process_pending = 1
              )
            ",
        )
        .bind(&[JsValue::from_str(input.request_id)])?,
        // 3. Record whether statement 2 actually changed inventory.
        //
        // SQLite changes() refers to the immediately preceding DML
        // statement. If inventory was zero, this remains zero.
        db.prepare(
            "
            UPDATE injections
            SET inventory_decremented = 1
            WHERE request_id = ?1
              AND post_process_pending = 1
              AND changes() > 0
            ",
        )
        .bind(&[JsValue::from_str(input.request_id)])?,
        // 4. Clear the manual reminder override for a newly inserted event.
        db.prepare(
            "
            UPDATE injection_settings
            SET
                override_date = NULL,
                override_time = NULL
            WHERE id = 1
              AND EXISTS (
                  SELECT 1
                  FROM injections
                  WHERE request_id = ?1
                    AND post_process_pending = 1
              )
            ",
        )
        .bind(&[JsValue::from_str(input.request_id)])?,
        // 5. Mark the event's post-processing complete.
        db.prepare(
            "
            UPDATE injections
            SET post_process_pending = 0
            WHERE request_id = ?1
              AND post_process_pending = 1
            ",
        )
        .bind(&[JsValue::from_str(input.request_id)])?,
    ];

    // D1 executes these statements in order in one transaction.
    // If any statement fails, the complete batch is rolled back.
    db.batch(statements).await?;

    // Fetch the event after the batch. This also handles a retry where the
    // event already existed and the INSERT above did nothing.
    let stored = db
        .prepare(
            "
            SELECT
                injection_id,
                occurred_at_utc_ms,
                local_date,
                local_time,
                time_zone,
                side,
                created_by_device_id,
                inventory_decremented
            FROM injections
            WHERE request_id = ?1
            ",
        )
        .bind(&[JsValue::from_str(input.request_id)])?
        .first::<StoredInjectionOutcome>(None)
        .await?
        .ok_or_else(|| {
            Error::RustError("Injection event was not found after recording".to_string())
        })?;

    // A request ID must never be reused for a different event.
    // created_by_device_id is deliberately not compared: a retry from the
    // other authorized phone should still be idempotent.
    let same_payload = stored.occurred_at_utc_ms == input.occurred_at_utc_ms
        && stored.local_date == input.local_date
        && stored.local_time == input.local_time
        && stored.time_zone == input.time_zone
        && stored.side == input.side;

    if !same_payload {
        return Ok(RecordInjectionResult::RequestIdConflict);
    }

    Ok(RecordInjectionResult::Recorded {
        injection_id: stored.injection_id,
        inventory_decremented: stored.inventory_decremented != 0,
    })
}

/// Deletes an injection and restores inventory if that event consumed a pen.
///
/// The inventory update and deletion run in one D1 batch. The DELETE checks
/// whether the preceding UPDATE actually restored inventory before allowing
/// removal of an event that had decremented inventory.
pub async fn delete_injection(env: &Env, injection_id: i64) -> Result<DeleteInjectionResult> {
    let db = env.d1("database")?;

    // Distinguish an unknown ID from a deletion blocked by the inventory cap.
    let existing = db
        .prepare(
            "
            SELECT injection_id
            FROM injections
            WHERE injection_id = ?1
            ",
        )
        .bind(&[JsValue::from_f64(injection_id as f64)])?
        .first::<i64>(Some("injection_id"))
        .await?;

    if existing.is_none() {
        return Ok(DeleteInjectionResult::NotFound);
    }

    let statements = vec![
        // Restore a pen only if this injection originally decremented inventory.
        // Do not exceed the supported u16 inventory range.
        db.prepare(
            "
            UPDATE injection_inventory
            SET pens_remaining = pens_remaining + 1
            WHERE id = 1
              AND pens_remaining < 65535
              AND EXISTS (
                  SELECT 1
                  FROM injections
                  WHERE injection_id = ?1
                    AND inventory_decremented = 1
              )
            ",
        )
        .bind(&[JsValue::from_f64(injection_id as f64)])?,
        // If inventory was decremented, only delete if the previous UPDATE
        // actually restored it. If it was not decremented, delete normally.
        db.prepare(
            "
            DELETE FROM injections
            WHERE injection_id = ?1
              AND (
                  inventory_decremented = 0
                  OR changes() > 0
              )
            ",
        )
        .bind(&[JsValue::from_f64(injection_id as f64)])?,
    ];

    // Both statements execute atomically. A failure rolls back both.
    db.batch(statements).await?;

    // If the record remains, inventory could not be restored safely.
    let remaining = db
        .prepare(
            "
            SELECT injection_id
            FROM injections
            WHERE injection_id = ?1
            ",
        )
        .bind(&[JsValue::from_f64(injection_id as f64)])?
        .first::<i64>(Some("injection_id"))
        .await?;

    if remaining.is_some() {
        return Ok(DeleteInjectionResult::InventoryLimitReached);
    }

    Ok(DeleteInjectionResult::Deleted)
}

/// Adjusts the shared inventory by a signed delta.
///
/// Positive values add pens. Negative values remove pens.
///
/// Returns None if the adjustment would make the inventory negative or
/// exceed the supported u16 range.
pub async fn adjust_inventory(env: &Env, delta: i64) -> Result<Option<u16>> {
    let db = env.d1("database")?;

    db.prepare(
        "
        UPDATE injection_inventory
        SET pens_remaining = pens_remaining + ?1
        WHERE id = 1
          AND pens_remaining + ?1 BETWEEN 0 AND 65535
        RETURNING pens_remaining
        ",
    )
    .bind(&[JsValue::from_f64(delta as f64)])?
    .first::<u16>(Some("pens_remaining"))
    .await
}

/// Updates the shared injection interval and configured reminder time.
///
/// This deliberately preserves any manual reminder override.
pub async fn update_settings(env: &Env, interval_days: u16, reminder_time: &str) -> Result<bool> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            UPDATE injection_settings
            SET
                interval_days = ?1,
                reminder_time = ?2
            WHERE id = 1
            RETURNING id
            ",
        )
        .bind(&[
            JsValue::from_f64(interval_days as f64),
            JsValue::from_str(reminder_time),
        ])?
        .first::<i64>(Some("id"))
        .await?;

    Ok(result.is_some())
}

/// Sets the shared manual reminder date/time override.
pub async fn set_reminder_override(env: &Env, date: &str, time: &str) -> Result<bool> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            UPDATE injection_settings
            SET
                override_date = ?1,
                override_time = ?2
            WHERE id = 1
            RETURNING id
            ",
        )
        .bind(&[JsValue::from_str(date), JsValue::from_str(time)])?
        .first::<i64>(Some("id"))
        .await?;

    Ok(result.is_some())
}

/// Clears the manual reminder override.
pub async fn clear_reminder_override(env: &Env) -> Result<bool> {
    let db = env.d1("database")?;

    let result = db
        .prepare(
            "
            UPDATE injection_settings
            SET
                override_date = NULL,
                override_time = NULL
            WHERE id = 1
            RETURNING id
            ",
        )
        .first::<i64>(Some("id"))
        .await?;

    Ok(result.is_some())
}
