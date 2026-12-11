use std::fmt;

use crate::common::errors::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub fn parse(value: &str) -> Result<Self, DomainError> {
        match value {
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            _ => Err(DomainError::InvalidSide),
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocalDate {
    year: u16,
    month: u8,
    day: u8,
}

impl LocalDate {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, DomainError> {
        if !(1..=9999).contains(&year) {
            return Err(DomainError::InvalidDate);
        }

        if !(1..=12).contains(&month) {
            return Err(DomainError::InvalidDate);
        }

        let max_day = Self::days_in_month(year, month);

        if day == 0 || day > max_day {
            return Err(DomainError::InvalidDate);
        }

        Ok(Self { year, month, day })
    }

    pub fn parse(value: &str) -> Result<Self, DomainError> {
        let bytes = value.as_bytes();

        if bytes.len() != 10
            || bytes[4] != b'-'
            || bytes[7] != b'-'
            || !bytes
                .iter()
                .enumerate()
                .all(|(i, byte)| matches!(i, 4 | 7) || byte.is_ascii_digit())
        {
            return Err(DomainError::InvalidDate);
        }

        let year = value[0..4]
            .parse::<u16>()
            .map_err(|_| DomainError::InvalidDate)?;

        let month = value[5..7]
            .parse::<u8>()
            .map_err(|_| DomainError::InvalidDate)?;

        let day = value[8..10]
            .parse::<u8>()
            .map_err(|_| DomainError::InvalidDate)?;

        Self::new(year, month, day)
    }

    pub const fn year(self) -> u16 {
        self.year
    }

    pub const fn month(self) -> u8 {
        self.month
    }

    pub const fn day(self) -> u8 {
        self.day
    }

    pub fn previous_day(self) -> Result<Self, DomainError> {
        if self.day > 1 {
            return Self::new(self.year, self.month, self.day - 1);
        }

        if self.month > 1 {
            let previous_month = self.month - 1;
            let previous_day = Self::days_in_month(self.year, previous_month);

            return Self::new(self.year, previous_month, previous_day);
        }

        if self.year > 1 {
            return Self::new(self.year - 1, 12, 31);
        }

        Err(DomainError::DateOverflow)
    }

    pub fn checked_add_days(self, days: u16) -> Result<Self, DomainError> {
        let mut result = self;

        for _ in 0..days {
            result = result.next_day()?;
        }

        Ok(result)
    }

    fn next_day(self) -> Result<Self, DomainError> {
        let max_day = Self::days_in_month(self.year, self.month);

        if self.day < max_day {
            return Self::new(self.year, self.month, self.day + 1);
        }

        if self.month < 12 {
            return Self::new(self.year, self.month + 1, 1);
        }

        if self.year < 9999 {
            return Self::new(self.year + 1, 1, 1);
        }

        Err(DomainError::DateOverflow)
    }

    fn days_in_month(year: u16, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 0,
        }
    }

    fn is_leap_year(year: u16) -> bool {
        year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
    }
}

impl fmt::Display for LocalDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LocalTime {
    hour: u8,
    minute: u8,
}

impl LocalTime {
    pub fn new(hour: u8, minute: u8) -> Result<Self, DomainError> {
        if hour > 23 || minute > 59 {
            return Err(DomainError::InvalidTime);
        }

        Ok(Self { hour, minute })
    }

    pub fn parse(value: &str) -> Result<Self, DomainError> {
        let bytes = value.as_bytes();

        if bytes.len() != 5
            || bytes[2] != b':'
            || !bytes
                .iter()
                .enumerate()
                .all(|(i, byte)| i == 2 || byte.is_ascii_digit())
        {
            return Err(DomainError::InvalidTime);
        }

        let hour = value[0..2]
            .parse::<u8>()
            .map_err(|_| DomainError::InvalidTime)?;

        let minute = value[3..5]
            .parse::<u8>()
            .map_err(|_| DomainError::InvalidTime)?;

        Self::new(hour, minute)
    }

    pub const fn hour(self) -> u8 {
        self.hour
    }

    pub const fn minute(self) -> u8 {
        self.minute
    }

    pub const fn minutes_since_midnight(self) -> u16 {
        self.hour as u16 * 60 + self.minute as u16
    }
}

impl fmt::Display for LocalTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Injection {
    pub occurred_at_utc_ms: i64,
    pub local_date: LocalDate,
    pub local_time: LocalTime,
    pub side: Side,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InjectionSettings {
    pub interval_days: u16,
    pub reminder_time: LocalTime,
}

impl InjectionSettings {
    pub fn new(interval_days: u16, reminder_time: LocalTime) -> Result<Self, DomainError> {
        if !(1..=365).contains(&interval_days) {
            return Err(DomainError::InvalidInterval);
        }

        Ok(Self {
            interval_days,
            reminder_time,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recommendation {
    pub date: LocalDate,
    pub time: LocalTime,
    pub side: Side,
}
