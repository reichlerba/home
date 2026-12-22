use serde::Deserialize;
use worker::{Env, Request, Response, Result};

use crate::services::grocery::{self, GroceryItemInputData, GroceryServiceError};

use super::{authenticated_device_id, json_error};

#[derive(Deserialize)]
struct ItemRequest {
    name: String,
    quantity: Option<String>,
    category: Option<String>,
    notes: Option<String>,
}

impl From<ItemRequest> for GroceryItemInputData {
    fn from(body: ItemRequest) -> Self {
        Self {
            name: body.name,
            quantity: body.quantity,
            category: body.category,
            notes: body.notes,
        }
    }
}

#[derive(Deserialize)]
struct CheckedRequest {
    checked: bool,
}

#[derive(Deserialize)]
struct SuggestionRequest {
    name: String,
}

fn service_error(error: GroceryServiceError) -> Result<Response> {
    match error {
        GroceryServiceError::InvalidInput(message) => json_error(message, 400),
        GroceryServiceError::NotFound => json_error("Grocery item not found", 404),
        GroceryServiceError::SuggestionNotFound => json_error("Grocery suggestion not found", 404),
        GroceryServiceError::Database(error) => {
            worker::console_error!("Grocery database error: {:?}", error);
            json_error("Grocery operation failed", 500)
        }
    }
}

/// GET /api/grocery
pub(super) async fn handle_get(request: &Request, env: &Env) -> Result<Response> {
    if authenticated_device_id(request, env).await?.is_none() {
        return json_error("Authentication required", 401);
    }

    match grocery::get_state(env).await {
        Ok(state) => Response::from_json(&state),
        Err(error) => service_error(error),
    }
}

/// POST /api/grocery
pub(super) async fn handle_add(request: &mut Request, env: &Env) -> Result<Response> {
    let Some(device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<ItemRequest>().await {
        Ok(body) => body,
        Err(_) => return json_error("Invalid JSON request body", 400),
    };

    match grocery::add_item(env, device_id, body.into()).await {
        Ok(item_id) => Response::from_json(&serde_json::json!({
            "item_id": item_id
        })),
        Err(error) => service_error(error),
    }
}

/// PUT /api/grocery/:id
pub(super) async fn handle_update(
    request: &mut Request,
    env: &Env,
    item_id: i64,
) -> Result<Response> {
    if authenticated_device_id(request, env).await?.is_none() {
        return json_error("Authentication required", 401);
    }

    let body = match request.json::<ItemRequest>().await {
        Ok(body) => body,
        Err(_) => return json_error("Invalid JSON request body", 400),
    };

    match grocery::update_item(env, item_id, body.into()).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "updated": true
        })),
        Err(error) => service_error(error),
    }
}

/// PATCH /api/grocery/:id/checked
pub(super) async fn handle_checked(
    request: &mut Request,
    env: &Env,
    item_id: i64,
) -> Result<Response> {
    if authenticated_device_id(request, env).await?.is_none() {
        return json_error("Authentication required", 401);
    }

    let body = match request.json::<CheckedRequest>().await {
        Ok(body) => body,
        Err(_) => return json_error("Invalid JSON request body", 400),
    };

    match grocery::set_checked(env, item_id, body.checked).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "updated": true
        })),
        Err(error) => service_error(error),
    }
}

/// DELETE /api/grocery/:id
pub(super) async fn handle_delete(request: &Request, env: &Env, item_id: i64) -> Result<Response> {
    if authenticated_device_id(request, env).await?.is_none() {
        return json_error("Authentication required", 401);
    }

    match grocery::delete_item(env, item_id).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "deleted": true
        })),
        Err(error) => service_error(error),
    }
}

/// DELETE /api/grocery/purchased
pub(super) async fn handle_clear_purchased(request: &Request, env: &Env) -> Result<Response> {
    if authenticated_device_id(request, env).await?.is_none() {
        return json_error("Authentication required", 401);
    }

    match grocery::clear_purchased(env).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "cleared": true
        })),
        Err(error) => service_error(error),
    }
}

/// POST /api/grocery/suggestions/decrement
pub(super) async fn handle_decrement_suggestion(
    request: &mut Request,
    env: &Env,
) -> Result<Response> {
    if authenticated_device_id(request, env).await?.is_none() {
        return json_error("Authentication required", 401);
    }

    let body = match request.json::<SuggestionRequest>().await {
        Ok(body) => body,
        Err(_) => return json_error("Invalid JSON request body", 400),
    };

    match grocery::decrement_suggestion(env, &body.name).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "updated": true
        })),
        Err(error) => service_error(error),
    }
}

/// POST /api/grocery/suggestions/remove
pub(super) async fn handle_remove_suggestion(request: &mut Request, env: &Env) -> Result<Response> {
    if authenticated_device_id(request, env).await?.is_none() {
        return json_error("Authentication required", 401);
    }

    let body = match request.json::<SuggestionRequest>().await {
        Ok(body) => body,
        Err(_) => return json_error("Invalid JSON request body", 400),
    };

    match grocery::delete_suggestion(env, &body.name).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "deleted": true
        })),
        Err(error) => service_error(error),
    }
}
