
use serde::Deserialize;
use serde_json::Value;
use worker::{Env, Request, Response, Result};

use crate::services::push;

use super::{authenticated_device_id, json_error};

#[derive(Deserialize)]
struct SubscribeRequest {
    subscription: Value,
    time_zone: String,
}

#[derive(Deserialize)]
struct TimeZoneRequest {
    time_zone: String,
}

/// GET /api/push/public-key
///
/// Public endpoint. The VAPID public key is not a secret.
pub(super) async fn handle_public_key(
    env: &Env,
) -> Result<Response> {
    match push::public_vapid_key(env) {
        Ok(public_key) => Response::from_json(&serde_json::json!({
            "public_key": public_key
        })),

        Err(error) => {
            worker::console_error!(
                "Unable to load VAPID public key: {:?}",
                error
            );

            json_error("Push notifications are not configured", 503)
        }
    }
}

/// POST /api/push/subscribe
///
/// Saves the subscription for the authenticated device.
pub(super) async fn handle_subscribe(
    request: &mut Request,
    env: &Env,
) -> Result<Response> {
    let Some(device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<SubscribeRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    match push::save_device_subscription(
        env,
        device_id,
        &body.subscription,
        &body.time_zone,
    )
    .await
    {
        Ok(()) => Response::from_json(&serde_json::json!({
            "subscribed": true
        })),

        Err(error) => {
            worker::console_error!(
                "Unable to save push subscription for device {}: {:?}",
                device_id,
                error
            );

            json_error("Unable to save push subscription", 400)
        }
    }
}

/// PUT /api/push/timezone
///
/// Updates the last-known timezone for the authenticated device.
pub(super) async fn handle_time_zone(
    request: &mut Request,
    env: &Env,
) -> Result<Response> {
    let Some(device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<TimeZoneRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    match push::update_device_time_zone(
        env,
        device_id,
        &body.time_zone,
    )
    .await
    {
        Ok(()) => Response::from_json(&serde_json::json!({
            "updated": true
        })),

        Err(error) => {
            worker::console_error!(
                "Unable to update device timezone: {:?}",
                error
            );

            json_error("Invalid timezone", 400)
        }
    }
}

/// DELETE /api/push/subscribe
///
/// Disables notifications for the authenticated device only.
pub(super) async fn handle_unsubscribe(
    request: &Request,
    env: &Env,
) -> Result<Response> {
    let Some(device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    match push::delete_device_subscription(env, device_id).await {
        Ok(()) => Response::from_json(&serde_json::json!({
            "subscribed": false
        })),

        Err(error) => {
            worker::console_error!(
                "Unable to delete push subscription: {:?}",
                error
            );

            json_error("Unable to disable notifications", 500)
        }
    }
}
