use serde::Serialize;
use worker::{Env, Error};

use domain::grocery::{GroceryCategory, GroceryError, GroceryItemInput};

use crate::database::grocery::{
    self, DeleteResult, GroceryItemRecord, GrocerySuggestionRecord, SetCheckedResult,
};

#[derive(Debug)]
pub enum GroceryServiceError {
    InvalidInput(&'static str),
    NotFound,
    SuggestionNotFound,
    Database(Error),
}

impl From<Error> for GroceryServiceError {
    fn from(error: Error) -> Self {
        Self::Database(error)
    }
}

impl From<GroceryError> for GroceryServiceError {
    fn from(error: GroceryError) -> Self {
        match error {
            GroceryError::InvalidName => {
                Self::InvalidInput("Item name must be between 1 and 120 characters")
            }
            GroceryError::InvalidQuantity => {
                Self::InvalidInput("Quantity must be at most 40 characters")
            }
            GroceryError::InvalidCategory => Self::InvalidInput("Invalid grocery category"),
            GroceryError::InvalidNotes => {
                Self::InvalidInput("Notes must be at most 500 characters")
            }
            GroceryError::InvalidItemId => Self::InvalidInput("Invalid grocery item ID"),
        }
    }
}

impl From<GroceryServiceError> for worker::Error {
    fn from(err: GroceryServiceError) -> Self {
        worker::Error::RustError(format!("{err:?}"))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct GroceryItem {
    pub item_id: i64,
    pub name: String,
    pub quantity: Option<String>,
    pub category: Option<String>,
    pub notes: Option<String>,
    pub checked: bool,
    pub checked_at_ms: Option<i64>,
    pub created_by_device_id: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GrocerySuggestion {
    pub name: String,
    pub purchase_count: i64,
}

#[derive(Debug, Serialize)]
pub struct GroceryState {
    pub items: Vec<GroceryItem>,
    pub suggestions: Vec<GrocerySuggestion>,
}

#[derive(Debug, Serialize)]
pub struct AddItemResponse {
    pub item_id: i64,
}

#[derive(Debug, Serialize)]
pub struct UpdatedResponse {
    pub updated: bool,
}

#[derive(Debug, Serialize)]
pub struct DeletedResponse {
    pub deleted: bool,
}

#[derive(Debug, Serialize)]
pub struct ClearedResponse {
    pub cleared: bool,
}

pub struct GroceryItemInputData {
    pub name: String,
    pub quantity: Option<String>,
    pub category: Option<String>,
    pub notes: Option<String>,
}

fn validate_input(input: GroceryItemInputData) -> Result<GroceryItemInput, GroceryServiceError> {
    let category = match input.category {
        Some(value) => Some(GroceryCategory::parse(&value)?),
        None => None,
    };

    Ok(GroceryItemInput {
        name: input.name,
        quantity: input.quantity,
        category,
        notes: input.notes,
    }
    .validate()?)
}

fn to_item(record: GroceryItemRecord) -> GroceryItem {
    GroceryItem {
        item_id: record.item_id,
        name: record.name,
        quantity: record.quantity,
        category: record.category,
        notes: record.notes,
        checked: record.checked != 0,
        checked_at_ms: record.checked_at_ms,
        created_by_device_id: record.created_by_device_id,
        updated_at_ms: record.updated_at_ms,
    }
}

fn to_suggestion(record: GrocerySuggestionRecord) -> GrocerySuggestion {
    GrocerySuggestion {
        name: record.name,
        purchase_count: record.purchase_count,
    }
}

pub async fn get_state(env: &Env) -> Result<GroceryState, GroceryServiceError> {
    let state = grocery::load_state(env).await?;

    Ok(GroceryState {
        items: state.items.into_iter().map(to_item).collect(),
        suggestions: state.suggestions.into_iter().map(to_suggestion).collect(),
    })
}

pub async fn add_item(
    env: &Env,
    device_id: i64,
    input: GroceryItemInputData,
) -> Result<i64, GroceryServiceError> {
    if device_id <= 0 {
        return Err(GroceryServiceError::InvalidInput(
            "Invalid authenticated device",
        ));
    }

    let input = validate_input(input)?;
    let now_ms = js_sys::Date::now() as i64;

    Ok(grocery::add_item(
        env,
        device_id,
        &input.name,
        input.quantity.as_deref(),
        input.category.map(GroceryCategory::as_str),
        input.notes.as_deref(),
        now_ms,
    )
    .await?)
}

pub async fn update_item(
    env: &Env,
    item_id: i64,
    input: GroceryItemInputData,
) -> Result<(), GroceryServiceError> {
    if item_id <= 0 {
        return Err(GroceryServiceError::InvalidInput("Invalid item ID"));
    }

    let input = validate_input(input)?;
    let now_ms = js_sys::Date::now() as i64;

    let updated = grocery::update_item(
        env,
        item_id,
        &input.name,
        input.quantity.as_deref(),
        input.category.map(GroceryCategory::as_str),
        input.notes.as_deref(),
        now_ms,
    )
    .await?;

    if !updated {
        return Err(GroceryServiceError::NotFound);
    }

    Ok(())
}

pub async fn set_checked(
    env: &Env,
    item_id: i64,
    checked: bool,
) -> Result<(), GroceryServiceError> {
    if item_id <= 0 {
        return Err(GroceryServiceError::InvalidInput("Invalid item ID"));
    }

    let now_ms = js_sys::Date::now() as i64;

    match grocery::set_checked(env, item_id, checked, now_ms).await? {
        SetCheckedResult::Updated => Ok(()),
        SetCheckedResult::NotFound => Err(GroceryServiceError::NotFound),
    }
}

pub async fn delete_item(env: &Env, item_id: i64) -> Result<(), GroceryServiceError> {
    if item_id <= 0 {
        return Err(GroceryServiceError::InvalidInput("Invalid item ID"));
    }

    match grocery::delete_item(env, item_id).await? {
        DeleteResult::Deleted => Ok(()),
        DeleteResult::NotFound => Err(GroceryServiceError::NotFound),
    }
}

pub async fn clear_purchased(env: &Env) -> Result<(), GroceryServiceError> {
    grocery::clear_purchased(env).await?;
    Ok(())
}

pub async fn cleanup_expired(env: &Env) -> Result<(), GroceryServiceError> {
    let now_ms = js_sys::Date::now() as i64;
    grocery::delete_expired_items(env, now_ms).await?;
    Ok(())
}

pub async fn decrement_suggestion(env: &Env, name: &str) -> Result<(), GroceryServiceError> {
    let name = name.trim();

    if name.is_empty() || name.chars().count() > 120 {
        return Err(GroceryServiceError::InvalidInput(
            "Suggestion name must be between 1 and 120 characters",
        ));
    }

    let updated = grocery::decrement_suggestion(env, name).await?;

    if !updated {
        return Err(GroceryServiceError::SuggestionNotFound);
    }

    Ok(())
}

pub async fn delete_suggestion(env: &Env, name: &str) -> Result<(), GroceryServiceError> {
    let name = name.trim();

    if name.is_empty() || name.chars().count() > 120 {
        return Err(GroceryServiceError::InvalidInput(
            "Suggestion name must be between 1 and 120 characters",
        ));
    }

    let deleted = grocery::delete_suggestion(env, name).await?;

    if !deleted {
        return Err(GroceryServiceError::SuggestionNotFound);
    }

    Ok(())
}
