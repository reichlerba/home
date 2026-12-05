use worker::{Env, Result};

use crate::{auth, database};

/// Maximum number of simultaneously active devices.
///
/// Change this value if the application needs a different limit.
pub const MAX_ACTIVE_DEVICES: u32 = 12;

pub enum EnrollmentOutcome {
    InvalidSecret,
    InvalidDeviceName,
    DeviceLimitReached,
    Created {
        device_id: i64,
        device_name: String,
        token: String,
    },
}

/// Enrolls a device after validating the enrollment secret.
pub async fn enroll_device(
    env: &Env,
    enrollment_secret: &str,
    device_name: &str,
) -> Result<EnrollmentOutcome> {
    if !auth::validate_enrollment_secret(env, enrollment_secret)? {
        return Ok(EnrollmentOutcome::InvalidSecret);
    }

    let device_name = device_name.trim();

    if device_name.is_empty() || device_name.chars().count() > 40 {
        return Ok(EnrollmentOutcome::InvalidDeviceName);
    }

    let token = auth::generate_device_token()?;
    let token_hash = auth::hash_device_token(&token);

    let device_id =
        database::create_device(env, device_name, &token_hash, MAX_ACTIVE_DEVICES).await?;

    match device_id {
        Some(device_id) => Ok(EnrollmentOutcome::Created {
            device_id,
            device_name: device_name.to_string(),
            token,
        }),

        None => Ok(EnrollmentOutcome::DeviceLimitReached),
    }
}

/// Lists all enrolled devices.
pub async fn list_devices(env: &Env) -> Result<Vec<database::DeviceRecord>> {
    database::list_devices(env).await
}

/// Revokes an active device.
pub async fn revoke_device(env: &Env, device_id: i64) -> Result<bool> {
    database::revoke_device(env, device_id).await
}
