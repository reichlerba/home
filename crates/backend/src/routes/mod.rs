use serde::Deserialize;
use worker::{Cors, Env, Method, Request, Response, Result, console_error};

use crate::{auth, database, services};

mod grocery;
mod inject;
mod push;

fn cors(req: &Request) -> Cors {
    let allowed_origins = ["http://localhost:5173", "https://reichlerba.github.io"];

    let origin = req.headers().get("Origin").ok().flatten();

    let selected_origin = origin.filter(|o| allowed_origins.contains(&o.as_str()));

    match selected_origin {
        Some(origin) => Cors::default()
            .with_origins([origin])
            .with_methods([
                Method::Get,
                Method::Post,
                Method::Put,
                Method::Patch,
                Method::Delete,
                Method::Options,
            ])
            .with_allowed_headers(["Content-Type", "Authorization"])
            .with_max_age(86400),

        None => Cors::default(),
    }
}

#[derive(Deserialize)]
struct EnrollmentRequest {
    enrollment_secret: String,
    device_name: String,
}

#[derive(Deserialize)]
struct RevokeDeviceRequest {
    device_id: i64,
}

pub(super) async fn authenticated_device_id(request: &Request, env: &Env) -> Result<Option<i64>> {
    let Some(token) = auth::bearer_token(request)? else {
        return Ok(None);
    };

    auth::authenticate_device(env, &token).await
}

pub(super) fn json_error(message: &str, status: u16) -> Result<Response> {
    Response::from_json(&serde_json::json!({
        "error": message
    }))
    .map(|response| response.with_status(status))
}

async fn handle_enrollment(request: &mut Request, env: &Env) -> Result<Response> {
    let body = match request.json::<EnrollmentRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    let outcome = match services::device::enroll_device(
        env,
        &body.enrollment_secret,
        &body.device_name,
    )
    .await
    {
        Ok(outcome) => outcome,
        Err(error) => {
            console_error!("Device enrollment failed: {:?}", error);
            return json_error("Device enrollment failed", 500);
        }
    };

    match outcome {
        services::device::EnrollmentOutcome::InvalidSecret => {
            json_error("Invalid enrollment secret", 403)
        }

        services::device::EnrollmentOutcome::InvalidDeviceName => {
            json_error("Device name must contain 1 to 40 characters", 400)
        }

        services::device::EnrollmentOutcome::DeviceLimitReached => {
            json_error("Maximum active device limit reached", 409)
        }

        services::device::EnrollmentOutcome::Created {
            device_id,
            device_name,
            token,
        } => Response::from_json(&serde_json::json!({
            "device_id": device_id,
            "device_name": device_name,
            "token": token
        })),
    }
}

async fn handle_device_list(request: &Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    match services::device::list_devices(env).await {
        Ok(devices) => Response::from_json(&serde_json::json!({
            "devices": devices
        })),

        Err(error) => {
            console_error!("Device listing failed: {:?}", error);
            json_error("Unable to list devices", 500)
        }
    }
}

async fn handle_device_revocation(request: &mut Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    let body = match request.json::<RevokeDeviceRequest>().await {
        Ok(body) => body,
        Err(_) => {
            return json_error("Invalid JSON request body", 400);
        }
    };

    if body.device_id <= 0 {
        return json_error("Invalid device ID", 400);
    }

    match services::device::revoke_device(env, body.device_id).await {
        Ok(true) => Response::from_json(&serde_json::json!({
            "revoked": true,
            "device_id": body.device_id
        })),

        Ok(false) => json_error("Device not found or already revoked", 404),

        Err(error) => {
            console_error!("Device revocation failed: {:?}", error);
            json_error("Unable to revoke device", 500)
        }
    }
}

async fn handle_db_test(request: &Request, env: &Env) -> Result<Response> {
    let Some(_device_id) = authenticated_device_id(request, env).await? else {
        return json_error("Authentication required", 401);
    };

    match database::connection_probe(env).await {
        Ok(Some(1)) => Response::from_json(&serde_json::json!({
            "status": "ok",
            "database": "connected",
            "result": 1
        })),

        Ok(_) => json_error("Unexpected database query result", 500),

        Err(error) => {
            console_error!("D1 connection probe failed: {:?}", error);
            json_error("Database query failed", 500)
        }
    }
}

pub async fn handle(request: &mut Request, env: &Env) -> Result<Response> {
    let method = request.method().to_string();
    let path = request.path();

    let response = match (method.as_str(), path.as_str()) {
        ("OPTIONS", _) => Response::empty().map(|response| response.with_status(204)),

        // Public endpoint: does not expose private application data.
        ("GET", "/api/health") => Response::from_json(&serde_json::json!({
            "status": "ok"
        })),

        // Enrollment requires the server-side enrollment secret.
        ("POST", "/api/devices/enroll") => handle_enrollment(request, env).await,

        // These endpoints require a valid device token.
        ("GET", "/api/devices") => handle_device_list(request, env).await,

        ("POST", "/api/devices/revoke") => handle_device_revocation(request, env).await,

        // Injection API.
        ("GET", "/api/injections") => inject::handle_get(request, env).await,

        ("POST", "/api/injections") => inject::handle_record(request, env).await,

        ("PUT", "/api/injections/settings") => inject::handle_update_settings(request, env).await,

        ("PUT", "/api/injections/reminder") => inject::handle_set_reminder(request, env).await,

        ("DELETE", "/api/injections/reminder") => inject::handle_clear_reminder(request, env).await,

        ("POST", "/api/injections/inventory/adjust") => {
            inject::handle_adjust_inventory(request, env).await
        }

        ("DELETE", path) if path.starts_with("/api/injections/") => {
            let id_part = path.strip_prefix("/api/injections/").unwrap_or("");

            match id_part.parse::<i64>() {
                Ok(injection_id) if injection_id > 0 => {
                    inject::handle_delete(request, env, injection_id).await
                }

                _ => json_error("Invalid injection ID", 400),
            }
        }

        // Push notifications.
        ("GET", "/api/push/public-key") => push::handle_public_key(env).await,

        ("POST", "/api/push/subscribe") => push::handle_subscribe(request, env).await,

        ("PUT", "/api/push/timezone") => push::handle_time_zone(request, env).await,

        ("DELETE", "/api/push/subscribe") => push::handle_unsubscribe(request, env).await,

        ("GET", "/api/grocery") => grocery::handle_get(request, env).await,

        ("POST", "/api/grocery") => grocery::handle_add(request, env).await,

        ("DELETE", "/api/grocery/purchased") => grocery::handle_clear_purchased(request, env).await,

        // Frequently purchased suggestion management.
        ("POST", "/api/grocery/suggestions/decrement") => {
            grocery::handle_decrement_suggestion(request, env).await
        }

        ("POST", "/api/grocery/suggestions/remove") => {
            grocery::handle_remove_suggestion(request, env).await
        }

        ("PUT", path) if path.starts_with("/api/grocery/") => {
            let id_text = path.trim_start_matches("/api/grocery/");

            match id_text.parse::<i64>() {
                Ok(item_id) => grocery::handle_update(request, env, item_id).await,
                Err(_) => json_error("Invalid grocery item ID", 400),
            }
        }

        ("PATCH", path) if path.starts_with("/api/grocery/") => {
            let suffix = path.trim_start_matches("/api/grocery/");

            match suffix.strip_suffix("/checked") {
                Some(id_text) => match id_text.parse::<i64>() {
                    Ok(item_id) => grocery::handle_checked(request, env, item_id).await,
                    Err(_) => json_error("Invalid grocery item ID", 400),
                },
                None => json_error("Unknown grocery endpoint", 404),
            }
        }

        ("DELETE", path) if path.starts_with("/api/grocery/") => {
            let id_text = path.trim_start_matches("/api/grocery/");

            match id_text.parse::<i64>() {
                Ok(item_id) => grocery::handle_delete(request, env, item_id).await,
                Err(_) => json_error("Invalid grocery item ID", 400),
            }
        }

        // Temporary protected database diagnostic endpoint.
        ("GET", "/api/db-test") => handle_db_test(request, env).await,

        ("GET", _) => json_error("Not found", 404),

        _ => json_error("Method not allowed", 405),
    }?;

    response.with_cors(&cors(request))
}
