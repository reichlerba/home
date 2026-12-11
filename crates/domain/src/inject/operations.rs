use crate::common::errors::DomainError;

use super::state::{Injection, InjectionSettings, LocalDate, Recommendation, Side};

/// Calculates the recommended next injection.
///
/// If there is no history, the recommendation is tomorrow at the configured
/// reminder time, using the left side.
///
/// Otherwise, the recommendation is based on the most recent actual
/// injection. Injections before 04:00 local time use the preceding calendar
/// date as the scheduling base. Exactly 04:00 does not use this adjustment.
pub fn calculate_recommendation(
    last_injection: Option<&Injection>,
    today: LocalDate,
    settings: InjectionSettings,
) -> Result<Recommendation, DomainError> {
    match last_injection {
        None => {
            let date = today.checked_add_days(1)?;

            Ok(Recommendation {
                date,
                time: settings.reminder_time,
                side: Side::Left,
            })
        }

        Some(injection) => {
            let mut base_date = injection.local_date;

            if injection.local_time.minutes_since_midnight() < 4 * 60 {
                base_date = base_date.previous_day()?;
            }

            let date = base_date.checked_add_days(settings.interval_days)?;

            Ok(Recommendation {
                date,
                time: settings.reminder_time,
                side: injection.side.opposite(),
            })
        }
    }
}

/// Convenience operation when a new injection has just been recorded.
///
/// Inventory is deliberately not part of this operation. Inventory
/// decrementing belongs to the backend database transaction.
pub fn calculate_after_injection(
    injection: &Injection,
    settings: InjectionSettings,
) -> Result<Recommendation, DomainError> {
    calculate_recommendation(Some(injection), injection.local_date, settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inject::state::LocalTime;

    fn date(value: &str) -> LocalDate {
        LocalDate::parse(value).expect("valid test date")
    }

    fn time(value: &str) -> LocalTime {
        LocalTime::parse(value).expect("valid test time")
    }

    fn settings() -> InjectionSettings {
        InjectionSettings::new(14, time("16:00")).expect("valid settings")
    }

    fn injection(date_value: &str, time_value: &str, side: Side) -> Injection {
        Injection {
            occurred_at_utc_ms: 0,
            local_date: date(date_value),
            local_time: time(time_value),
            side,
        }
    }

    #[test]
    fn no_history_defaults_to_tomorrow_left_at_four_pm() {
        let result = calculate_recommendation(None, date("2026-12-10"), settings()).unwrap();

        assert_eq!(result.date, date("2026-12-11"));
        assert_eq!(result.time, time("16:00"));
        assert_eq!(result.side, Side::Left);
    }

    #[test]
    fn normal_injection_uses_interval_and_opposite_side() {
        let last = injection("2026-12-01", "21:00", Side::Left);

        let result = calculate_after_injection(&last, settings()).unwrap();

        assert_eq!(result.date, date("2026-12-15"));
        assert_eq!(result.side, Side::Right);
    }

    #[test]
    fn five_am_injection_uses_its_actual_date() {
        let last = injection("2026-12-09", "05:00", Side::Right);

        let result = calculate_after_injection(&last, settings()).unwrap();

        assert_eq!(result.date, date("2026-12-23"));
        assert_eq!(result.side, Side::Left);
    }

    #[test]
    fn three_fifty_nine_am_uses_previous_date() {
        let last = injection("2026-12-09", "03:59", Side::Left);

        let result = calculate_after_injection(&last, settings()).unwrap();

        assert_eq!(result.date, date("2026-12-22"));
    }

    #[test]
    fn exactly_four_am_uses_actual_date() {
        let last = injection("2026-12-09", "04:00", Side::Left);

        let result = calculate_after_injection(&last, settings()).unwrap();

        assert_eq!(result.date, date("2026-12-23"));
    }

    #[test]
    fn month_boundary_is_handled() {
        let last = injection("2026-01-25", "12:00", Side::Left);

        let result = calculate_after_injection(&last, settings()).unwrap();

        assert_eq!(result.date, date("2026-02-08"));
    }

    #[test]
    fn leap_day_is_handled() {
        let last = injection("2024-02-20", "12:00", Side::Left);

        let result = calculate_after_injection(&last, settings()).unwrap();

        assert_eq!(result.date, date("2024-03-05"));
    }

    #[test]
    fn leap_year_century_rule_is_correct() {
        assert!(LocalDate::parse("2000-02-29").is_ok());
        assert!(LocalDate::parse("1900-02-29").is_err());
    }

    #[test]
    fn invalid_dates_and_times_are_rejected() {
        assert!(LocalDate::parse("2026-02-30").is_err());
        assert!(LocalDate::parse("2026-2-03").is_err());
        assert!(LocalTime::parse("24:00").is_err());
        assert!(LocalTime::parse("12:60").is_err());
    }

    #[test]
    fn invalid_intervals_are_rejected() {
        assert!(InjectionSettings::new(0, time("16:00")).is_err());
        assert!(InjectionSettings::new(366, time("16:00")).is_err());
    }

    #[test]
    fn date_overflow_is_reported() {
        let last = injection("9999-12-31", "12:00", Side::Left);

        assert_eq!(
            calculate_after_injection(&last, settings()),
            Err(DomainError::DateOverflow)
        );
    }
}
