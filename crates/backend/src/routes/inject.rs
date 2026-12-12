use serde::Deserialize;
use worker::{Env, Request, Response, Result, console_error};

use domain::inject::state::LocalDate;

use crate::database::inject::DeleteInjectionResult;
use crate::services::inject::{self, InjectServiceError, RecordInjectionInput};

use super::{authenticated_device_id, json_error};

#[derive(Debug, Deserialize)]
struct RecordInjectionRequest {
    request_id: String,
    occurred_at_utc_ms: i64,
    local_date: String,
    local_time: String,
    time_zone: String,
    side: String,
}

#[derive(Debug, Deserialize)]
struct UpdateSettingsRequest {
    interval_days: u16,
    reminder_time: String,
}

#[derive(Debug, Deserialize)]
struct SetReminderRequest {
    date: String,
    time: String,
}

#[derive(Debug, Deserialize)]
struct AdjustInventoryRequest {
    delta: i64,
}

/// Converts service errors into the documented HTTP error responses.
fn service_error_response(error: InjectServiceError) -> Result<Response> {
    match error {
        InjectServiceError::InvalidInput(message) => json_error(message, 400),

        InjectServiceError::Conflict(message) => json_error(message, 409),

        InjectServiceError::Database(error) => {
            console_error!("Injection database/service error: {:?}", error);
            json_error("Injection operation failed", 500)
        }
    }
}

/// GET /api/injections?today=YYYY-MM-DD
///
/// Returns shared injection history, settings, inventory, and recommendation.
pub(super) async fn handle_get(request: &Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let url = request.url()?;

    let mut today_value: Option<String> = None;

    for (key, value) in url.query_pairs() {
        if key == "today" {
            if today_value.is_some() {
                return json_error("The today query parameter must appear exactly once", 400);
            }

            today_value = Some(value.into_owned());
        }
    }

    let Some(today_value) = today_value else {
        return json_error("Missing required today query parameter", 400);
    };

    let today = match LocalDate::parse(&today_value) {
        Ok(today) => today,
        Err(_) => {
            return json_error("Invalid today date", 400);
        }
    };

    match inject::get_state(env, today).await {
        Ok(state) => Response::from_json(&state),
        Err(error) => service_error_response(error),
    }
}

/// POST /api/injections
///
/// Records an actual injection and returns the refreshed shared state.
pub(super) async fn handle_record(request: &mut Request, env: &Env) -> Result<Response> {
    let Some(device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<RecordInjectionRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    let input = RecordInjectionInput {
        request_id: body.request_id,
        occurred_at_utc_ms: body.occurred_at_utc_ms,
        local_date: body.local_date,
        local_time: body.local_time,
        time_zone: body.time_zone,
        side: body.side,
    };

    match inject::record_injection(env, device_id, input).await {
        Ok(state) => Response::from_json(&state),
        Err(error) => service_error_response(error),
    }
}

/// PUT /api/injections/settings
///
/// Updates the shared interval and configured reminder time.
/// Any manual reminder override is preserved.
pub(super) async fn handle_update_settings(request: &mut Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<UpdateSettingsRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    match inject::update_settings(env, body.interval_days, &body.reminder_time).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "updated": true
        })),

        Err(error) => service_error_response(error),
    }
}

/// PUT /api/injections/reminder
///
/// Sets the shared manual reminder override.
pub(super) async fn handle_set_reminder(request: &mut Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<SetReminderRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    match inject::set_reminder(env, &body.date, &body.time).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "updated": true
        })),

        Err(error) => service_error_response(error),
    }
}

/// DELETE /api/injections/reminder
///
/// Clears the manual reminder override. The scheduled reminder will then
/// follow the calculated recommendation.
pub(super) async fn handle_clear_reminder(request: &Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    match inject::reset_reminder(env).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "updated": true
        })),

        Err(error) => service_error_response(error),
    }
}

/// POST /api/injections/inventory/adjust
///
/// Adjusts the shared pen inventory by a signed delta.
pub(super) async fn handle_adjust_inventory(request: &mut Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<AdjustInventoryRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    match inject::adjust_inventory(env, body.delta).await {
        Ok(pens_remaining) => Response::from_json(&serde_json::json!({
            "pens_remaining": pens_remaining
        })),

        Err(error) => service_error_response(error),
    }
}

/// DELETE /api/injections/{injection_id}
///
/// Deletes an injection from shared history. If that injection decremented
/// inventory when it was recorded, the corresponding pen is restored.
pub(super) async fn handle_delete(
    request: &Request,
    env: &Env,
    injection_id: i64,
) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    match inject::delete_injection(env, injection_id).await {
        Ok(DeleteInjectionResult::Deleted) => Response::from_json(&serde_json::json!({
            "deleted": true,
            "injection_id": injection_id
        })),

        Ok(DeleteInjectionResult::NotFound) => json_error("Injection not found", 404),

        Ok(DeleteInjectionResult::InventoryLimitReached) => json_error(
            "Cannot delete this injection because its pen cannot be restored within the inventory limit",
            409,
        ),

        Err(error) => service_error_response(error),
    }
}
