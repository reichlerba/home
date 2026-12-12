use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serde::Serialize;
use worker::{Env, Error};

use domain::inject::{
    operations,
    state::{Injection, InjectionSettings, LocalDate, LocalTime, Side},
};

use crate::database;
use crate::database::inject::{InjectionRecord, NewInjectionRecord, RecordInjectionResult};

/// Errors that the route layer can translate into HTTP responses.
#[derive(Debug)]
pub enum InjectServiceError {
    InvalidInput(&'static str),
    Conflict(&'static str),
    Database(Error),
}

impl From<Error> for InjectServiceError {
    fn from(error: Error) -> Self {
        Self::Database(error)
    }
}

/// Request data for recording an injection.
pub struct RecordInjectionInput {
    pub request_id: String,
    pub occurred_at_utc_ms: i64,
    pub local_date: String,
    pub local_time: String,
    pub time_zone: String,
    pub side: String,
}

#[derive(Debug, Serialize)]
pub struct InjectionSettingsResponse {
    pub interval_days: u16,
    pub reminder_time: String,
}

#[derive(Debug, Serialize)]
pub struct InjectionInventoryResponse {
    pub pens_remaining: u16,
}

#[derive(Debug, Clone, Serialize)]
pub struct InjectionHistoryItem {
    pub injection_id: i64,
    pub occurred_at_utc_ms: i64,
    pub local_date: String,
    pub local_time: String,
    pub time_zone: String,
    pub side: String,
    pub created_by_device_id: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct InjectionRecommendationResponse {
    pub date: String,
    pub time: String,
    pub side: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScheduledReminderResponse {
    pub date: String,
    pub time: String,
    pub side: String,
    pub source: String,
}

/// Shared feature state returned by GET /api/injections and
/// POST /api/injections.
///
/// inventory_warning is false for ordinary state reads. It is set by the
/// recording operation when that specific event did not decrement inventory.
#[derive(Debug, Serialize)]
pub struct InjectionStateResponse {
    pub injections: Vec<InjectionHistoryItem>,
    pub settings: InjectionSettingsResponse,
    pub inventory: InjectionInventoryResponse,
    pub last_injection: Option<InjectionHistoryItem>,
    pub recommended_next: InjectionRecommendationResponse,
    pub scheduled_reminder: ScheduledReminderResponse,
    pub inventory_warning: bool,
}

/// Loads shared injection data and calculates its recommendation.
///
/// `today` must come from the requesting phone's local calendar date.
/// The Worker does not use its own date or timezone.
pub async fn get_state(
    env: &Env,
    today: LocalDate,
) -> std::result::Result<InjectionStateResponse, InjectServiceError> {
    let db_state = database::inject::load_state(env).await?;

    let reminder_time = LocalTime::parse(&db_state.settings.reminder_time).map_err(|_| {
        InjectServiceError::Database(Error::RustError(
            "Stored reminder time is invalid".to_string(),
        ))
    })?;

    let settings =
        InjectionSettings::new(db_state.settings.interval_days, reminder_time).map_err(|_| {
            InjectServiceError::Database(Error::RustError(
                "Stored injection settings are invalid".to_string(),
            ))
        })?;

    let last_domain_injection = db_state
        .injections
        .first()
        .map(to_domain_injection)
        .transpose()
        .map_err(|_| {
            InjectServiceError::Database(Error::RustError(
                "Stored injection record is invalid".to_string(),
            ))
        })?;

    let recommendation =
        operations::calculate_recommendation(last_domain_injection.as_ref(), today, settings)
            .map_err(|_| {
                InjectServiceError::Database(Error::RustError(
                    "Unable to calculate next injection recommendation".to_string(),
                ))
            })?;

    let recommended_next = InjectionRecommendationResponse {
        date: recommendation.date.to_string(),
        time: recommendation.time.to_string(),
        side: recommendation.side.as_str().to_string(),
    };

    let (scheduled_date, scheduled_time, reminder_source) = match (
        db_state.settings.override_date.as_deref(),
        db_state.settings.override_time.as_deref(),
    ) {
        (Some(date), Some(time)) => {
            // Validate persisted override data before returning it.
            LocalDate::parse(date).map_err(|_| {
                InjectServiceError::Database(Error::RustError(
                    "Stored reminder override date is invalid".to_string(),
                ))
            })?;

            LocalTime::parse(time).map_err(|_| {
                InjectServiceError::Database(Error::RustError(
                    "Stored reminder override time is invalid".to_string(),
                ))
            })?;

            (date.to_string(), time.to_string(), "manual")
        }

        (None, None) => (
            recommended_next.date.clone(),
            recommended_next.time.clone(),
            "recommended",
        ),

        _ => {
            return Err(InjectServiceError::Database(Error::RustError(
                "Stored reminder override is incomplete".to_string(),
            )));
        }
    };

    let scheduled_reminder = ScheduledReminderResponse {
        date: scheduled_date,
        time: scheduled_time,
        side: recommended_next.side.clone(),
        source: reminder_source.to_string(),
    };

    let injections: Vec<InjectionHistoryItem> =
        db_state.injections.iter().map(to_history_item).collect();

    let last_injection = injections.first().cloned();

    Ok(InjectionStateResponse {
        injections,
        settings: InjectionSettingsResponse {
            interval_days: db_state.settings.interval_days,
            reminder_time: db_state.settings.reminder_time,
        },
        inventory: InjectionInventoryResponse {
            pens_remaining: db_state.inventory.pens_remaining,
        },
        last_injection,
        recommended_next,
        scheduled_reminder,
        inventory_warning: false,
    })
}

/// Records an actual injection, then returns the refreshed shared state.
///
/// The database operation owns the atomic inventory decrement. The domain
/// operation is only responsible for calculating the recommendation.
pub async fn record_injection(
    env: &Env,
    device_id: i64,
    input: RecordInjectionInput,
) -> std::result::Result<InjectionStateResponse, InjectServiceError> {
    if device_id <= 0 {
        return Err(InjectServiceError::InvalidInput(
            "Invalid authenticated device",
        ));
    }

    validate_request_id(&input.request_id)?;

    let local_date = LocalDate::parse(&input.local_date)
        .map_err(|_| InjectServiceError::InvalidInput("Invalid local date"))?;

    LocalTime::parse(&input.local_time)
        .map_err(|_| InjectServiceError::InvalidInput("Invalid local time"))?;

    let side = Side::parse(&input.side)
        .map_err(|_| InjectServiceError::InvalidInput("Side must be 'left' or 'right'"))?;

    validate_timestamp_and_timezone(
        input.occurred_at_utc_ms,
        &input.local_date,
        &input.local_time,
        &input.time_zone,
    )?;

    let database_input = NewInjectionRecord {
        request_id: &input.request_id,
        occurred_at_utc_ms: input.occurred_at_utc_ms,
        local_date: &input.local_date,
        local_time: &input.local_time,
        time_zone: &input.time_zone,
        side: side.as_str(),
    };

    let result = database::inject::record_injection(env, device_id, &database_input).await?;

    let inventory_decremented = match result {
        RecordInjectionResult::Recorded {
            injection_id: _,
            inventory_decremented,
        } => inventory_decremented,

        RecordInjectionResult::RequestIdConflict => {
            return Err(InjectServiceError::Conflict(
                "Request ID was already used for a different injection",
            ));
        }
    };

    // Use the injection's local date as the calculation's reference date.
    // With history present, the recommendation is based on the latest
    // injection event, not on the Worker clock.
    let mut state = get_state(env, local_date).await?;

    state.inventory_warning = !inventory_decremented;

    Ok(state)
}

/// Removes an injection from shared history.
///
/// If recording the injection decremented inventory, deletion restores
/// the corresponding pen atomically in the database layer.
pub async fn delete_injection(
    env: &Env,
    injection_id: i64,
) -> std::result::Result<database::inject::DeleteInjectionResult, InjectServiceError> {
    if injection_id <= 0 {
        return Err(InjectServiceError::InvalidInput("Invalid injection ID"));
    }

    Ok(database::inject::delete_injection(env, injection_id).await?)
}

/// Adds or removes pens from the shared inventory.
///
/// A negative delta is permitted only when the resulting count remains
/// nonnegative. The database performs the check and update atomically.
pub async fn adjust_inventory(
    env: &Env,
    delta: i64,
) -> std::result::Result<u16, InjectServiceError> {
    if delta == 0 || !(-65535..=65535).contains(&delta) {
        return Err(InjectServiceError::InvalidInput(
            "Inventory adjustment must be between -65535 and 65535 and cannot be zero",
        ));
    }

    database::inject::adjust_inventory(env, delta)
        .await?
        .ok_or(InjectServiceError::Conflict(
            "Inventory adjustment would result in an invalid pen count",
        ))
}

/// Updates the interval and configured reminder time.
///
/// A manual reminder override is preserved.
pub async fn update_settings(
    env: &Env,
    interval_days: u16,
    reminder_time: &str,
) -> std::result::Result<(), InjectServiceError> {
    let parsed_time = LocalTime::parse(reminder_time)
        .map_err(|_| InjectServiceError::InvalidInput("Invalid reminder time"))?;

    InjectionSettings::new(interval_days, parsed_time)
        .map_err(|_| InjectServiceError::InvalidInput("Interval must be between 1 and 365 days"))?;

    let updated = database::inject::update_settings(env, interval_days, reminder_time).await?;

    if !updated {
        return Err(InjectServiceError::Database(Error::RustError(
            "Injection settings singleton is missing".to_string(),
        )));
    }

    Ok(())
}

/// Sets the manual reminder date/time override.
pub async fn set_reminder(
    env: &Env,
    date: &str,
    time: &str,
) -> std::result::Result<(), InjectServiceError> {
    LocalDate::parse(date)
        .map_err(|_| InjectServiceError::InvalidInput("Invalid reminder date"))?;

    LocalTime::parse(time)
        .map_err(|_| InjectServiceError::InvalidInput("Invalid reminder time"))?;

    let updated = database::inject::set_reminder_override(env, date, time).await?;

    if !updated {
        return Err(InjectServiceError::Database(Error::RustError(
            "Injection settings singleton is missing".to_string(),
        )));
    }

    Ok(())
}

/// Clears the manual reminder override.
pub async fn reset_reminder(env: &Env) -> std::result::Result<(), InjectServiceError> {
    let updated = database::inject::clear_reminder_override(env).await?;

    if !updated {
        return Err(InjectServiceError::Database(Error::RustError(
            "Injection settings singleton is missing".to_string(),
        )));
    }

    Ok(())
}

fn to_domain_injection(
    record: &InjectionRecord,
) -> Result<Injection, domain::common::errors::DomainError> {
    Ok(Injection {
        occurred_at_utc_ms: record.occurred_at_utc_ms,
        local_date: LocalDate::parse(&record.local_date)?,
        local_time: LocalTime::parse(&record.local_time)?,
        side: Side::parse(&record.side)?,
    })
}

fn to_history_item(record: &InjectionRecord) -> InjectionHistoryItem {
    InjectionHistoryItem {
        injection_id: record.injection_id,
        occurred_at_utc_ms: record.occurred_at_utc_ms,
        local_date: record.local_date.clone(),
        local_time: record.local_time.clone(),
        time_zone: record.time_zone.clone(),
        side: record.side.clone(),
        created_by_device_id: record.created_by_device_id,
    }
}

/// The frontend uses crypto.randomUUID(), which produces a 36-character
/// UUID. Validate its shape before using it as an idempotency key.
fn validate_request_id(value: &str) -> std::result::Result<(), InjectServiceError> {
    let bytes = value.as_bytes();

    if bytes.len() != 36
        || bytes[8] != b'-'
        || bytes[13] != b'-'
        || bytes[18] != b'-'
        || bytes[23] != b'-'
        || !bytes
            .iter()
            .enumerate()
            .all(|(i, byte)| matches!(i, 8 | 13 | 18 | 23) || byte.is_ascii_hexdigit())
    {
        return Err(InjectServiceError::InvalidInput(
            "request_id must be a UUID",
        ));
    }

    Ok(())
}

/// Confirms that the submitted local date/time is the representation of
/// the submitted UTC instant in the supplied IANA timezone.
///
/// This prevents inconsistent combinations such as a UTC timestamp for
/// 17:00 Phoenix time paired with local_time = "09:00".
fn validate_timestamp_and_timezone(
    occurred_at_utc_ms: i64,
    local_date: &str,
    local_time: &str,
    time_zone: &str,
) -> std::result::Result<(), InjectServiceError> {
    if time_zone.is_empty() || time_zone.len() > 64 {
        return Err(InjectServiceError::InvalidInput("Invalid time zone"));
    }

    let timezone: Tz = time_zone.parse().map_err(|_| {
        InjectServiceError::InvalidInput("time_zone must be a valid IANA time-zone identifier")
    })?;

    let utc = DateTime::<Utc>::from_timestamp_millis(occurred_at_utc_ms)
        .ok_or(InjectServiceError::InvalidInput("Invalid UTC timestamp"))?;

    let local = utc.with_timezone(&timezone);

    if local.format("%Y-%m-%d").to_string() != local_date
        || local.format("%H:%M").to_string() != local_time
    {
        return Err(InjectServiceError::InvalidInput(
            "UTC timestamp does not match the supplied local date/time and time zone",
        ));
    }

    Ok(())
}
