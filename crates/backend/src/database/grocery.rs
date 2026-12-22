use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;
use worker::{Env, Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroceryItemRecord {
    pub item_id: i64,
    pub name: String,
    pub quantity: Option<String>,
    pub category: Option<String>,
    pub notes: Option<String>,
    pub checked: i64,
    pub checked_at_ms: Option<i64>,
    pub created_by_device_id: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrocerySuggestionRecord {
    pub name: String,
    pub purchase_count: i64,
}

#[derive(Debug, Deserialize)]
struct InsertedItem {
    item_id: i64,
}

#[derive(Debug, Deserialize)]
struct UpdatedItem {
    item_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetCheckedResult {
    Updated,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteResult {
    Deleted,
    NotFound,
}

#[derive(Debug)]
pub struct GroceryState {
    pub items: Vec<GroceryItemRecord>,
    pub suggestions: Vec<GrocerySuggestionRecord>,
}

pub async fn load_state(env: &Env) -> Result<GroceryState> {
    let db = env.d1("database")?;
    let session = db.with_session(Some("first-primary"))?;

    let items = session
        .prepare(
            "
            SELECT
                item_id,
                name,
                quantity,
                category,
                notes,
                checked,
                checked_at_ms,
                created_by_device_id,
                updated_at_ms
            FROM grocery_items
            ORDER BY
                CASE WHEN category IS NULL THEN 1 ELSE 0 END,
                CASE category
                    WHEN 'Produce' THEN 1
                    WHEN 'Meat' THEN 2
                    WHEN 'Dairy' THEN 3
                    WHEN 'Frozen' THEN 4
                    WHEN 'Bakery' THEN 5
                    WHEN 'Canned & Dry Goods' THEN 6
                    WHEN 'Beverages' THEN 7
                    WHEN 'Household' THEN 8
                    WHEN 'Other' THEN 9
                    ELSE 10
                END,
                checked ASC,
                name COLLATE NOCASE ASC,
                item_id ASC
            ",
        )
        .all()
        .await?
        .results::<GroceryItemRecord>()?;

    let suggestions = session
        .prepare(
            "
            SELECT
                display_name AS name,
                purchase_count
            FROM grocery_suggestions
            ORDER BY
                purchase_count DESC,
                last_purchased_at_ms DESC,
                display_name COLLATE NOCASE ASC
            LIMIT 8
            ",
        )
        .all()
        .await?
        .results::<GrocerySuggestionRecord>()?;

    Ok(GroceryState { items, suggestions })
}

pub async fn add_item(
    env: &Env,
    device_id: i64,
    name: &str,
    quantity: Option<&str>,
    category: Option<&str>,
    notes: Option<&str>,
    now_ms: i64,
) -> Result<i64> {
    let db = env.d1("database")?;

    let inserted = db
        .prepare(
            "
            INSERT INTO grocery_items (
                name,
                quantity,
                category,
                notes,
                checked,
                checked_at_ms,
                created_by_device_id,
                updated_at_ms
            )
            VALUES (?1, ?2, ?3, ?4, 0, NULL, ?5, ?6)
            RETURNING item_id
            ",
        )
        .bind(&[
            JsValue::from_str(name),
            quantity.map(JsValue::from_str).unwrap_or(JsValue::NULL),
            category.map(JsValue::from_str).unwrap_or(JsValue::NULL),
            notes.map(JsValue::from_str).unwrap_or(JsValue::NULL),
            JsValue::from_f64(device_id as f64),
            JsValue::from_f64(now_ms as f64),
        ])?
        .first::<InsertedItem>(None)
        .await?
        .ok_or_else(|| Error::RustError("Grocery item insert returned no ID".to_string()))?;

    Ok(inserted.item_id)
}

pub async fn update_item(
    env: &Env,
    item_id: i64,
    name: &str,
    quantity: Option<&str>,
    category: Option<&str>,
    notes: Option<&str>,
    now_ms: i64,
) -> Result<bool> {
    let db = env.d1("database")?;

    let updated = db
        .prepare(
            "
            UPDATE grocery_items
            SET
                name = ?2,
                quantity = ?3,
                category = ?4,
                notes = ?5,
                updated_at_ms = ?6
            WHERE item_id = ?1
            RETURNING item_id
            ",
        )
        .bind(&[
            JsValue::from_f64(item_id as f64),
            JsValue::from_str(name),
            quantity.map(JsValue::from_str).unwrap_or(JsValue::NULL),
            category.map(JsValue::from_str).unwrap_or(JsValue::NULL),
            notes.map(JsValue::from_str).unwrap_or(JsValue::NULL),
            JsValue::from_f64(now_ms as f64),
        ])?
        .first::<UpdatedItem>(None)
        .await?;

    Ok(updated.is_some())
}

/// Changes checked status and updates purchase suggestions in the same
/// D1 batch. A suggestion is incremented only when an unchecked item
/// transitions to checked.
pub async fn set_checked(
    env: &Env,
    item_id: i64,
    checked: bool,
    now_ms: i64,
) -> Result<SetCheckedResult> {
    let db = env.d1("database")?;

    let checked_value = if checked { 1 } else { 0 };

    let update = db
        .prepare(
            "
            UPDATE grocery_items
            SET
                checked = ?2,
                checked_at_ms = CASE WHEN ?2 = 1 THEN ?3 ELSE NULL END,
                updated_at_ms = ?3
            WHERE item_id = ?1
              AND checked != ?2
            ",
        )
        .bind(&[
            JsValue::from_f64(item_id as f64),
            JsValue::from_f64(checked_value as f64),
            JsValue::from_f64(now_ms as f64),
        ])?;

    let update_suggestion = db
        .prepare(
            "
            INSERT INTO grocery_suggestions (
                normalized_name,
                display_name,
                purchase_count,
                last_purchased_at_ms
            )
            SELECT
                lower(trim(name)),
                name,
                1,
                ?2
            FROM grocery_items
            WHERE item_id = ?1
              AND checked = 1
              AND changes() > 0
            ON CONFLICT(normalized_name) DO UPDATE SET
                display_name = excluded.display_name,
                purchase_count = grocery_suggestions.purchase_count + 1,
                last_purchased_at_ms = excluded.last_purchased_at_ms
            ",
        )
        .bind(&[
            JsValue::from_f64(item_id as f64),
            JsValue::from_f64(now_ms as f64),
        ])?;

    db.batch(vec![update, update_suggestion]).await?;

    let item = db
        .prepare("SELECT item_id FROM grocery_items WHERE item_id = ?1")
        .bind(&[JsValue::from_f64(item_id as f64)])?
        .first::<UpdatedItem>(None)
        .await?;

    if item.is_none() {
        return Ok(SetCheckedResult::NotFound);
    }

    Ok(SetCheckedResult::Updated)
}

pub async fn delete_item(env: &Env, item_id: i64) -> Result<DeleteResult> {
    let db = env.d1("database")?;

    let deleted = db
        .prepare("DELETE FROM grocery_items WHERE item_id = ?1 RETURNING item_id")
        .bind(&[JsValue::from_f64(item_id as f64)])?
        .first::<UpdatedItem>(None)
        .await?;

    Ok(if deleted.is_some() {
        DeleteResult::Deleted
    } else {
        DeleteResult::NotFound
    })
}

pub async fn clear_purchased(env: &Env) -> Result<()> {
    let db = env.d1("database")?;

    db.prepare("DELETE FROM grocery_items WHERE checked = 1")
        .run()
        .await?;

    Ok(())
}

/// Deletes items that have remained checked for at least eight hours.
pub async fn delete_expired_items(env: &Env, now_ms: i64) -> Result<()> {
    let db = env.d1("database")?;

    let cutoff_ms = now_ms.saturating_sub(8 * 60 * 60 * 1000);

    db.prepare(
        "
        DELETE FROM grocery_items
        WHERE checked = 1
          AND checked_at_ms IS NOT NULL
          AND checked_at_ms <= ?1
        ",
    )
    .bind(&[JsValue::from_f64(cutoff_ms as f64)])?
    .run()
    .await?;

    Ok(())
}

/// Decreases a suggestion's purchase count by one, without going below zero.
pub async fn decrement_suggestion(env: &Env, name: &str) -> Result<bool> {
    let db = env.d1("database")?;

    let updated = db
        .prepare(
            "
            UPDATE grocery_suggestions
            SET purchase_count = MAX(0, purchase_count - 1)
            WHERE normalized_name = lower(trim(?1))
            RETURNING normalized_name
            ",
        )
        .bind(&[JsValue::from_str(name)])?
        .first::<serde_json::Value>(None)
        .await?;

    Ok(updated.is_some())
}

/// Permanently removes a frequently purchased suggestion.
/// This does not delete or modify any grocery-list items.
pub async fn delete_suggestion(env: &Env, name: &str) -> Result<bool> {
    let db = env.d1("database")?;

    let deleted = db
        .prepare(
            "
            DELETE FROM grocery_suggestions
            WHERE normalized_name = lower(trim(?1))
            RETURNING normalized_name
            ",
        )
        .bind(&[JsValue::from_str(name)])?
        .first::<serde_json::Value>(None)
        .await?;

    Ok(deleted.is_some())
}
