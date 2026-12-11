use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    InvalidDate,
    InvalidTime,
    InvalidSide,
    InvalidInterval,
    DateOverflow,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDate => write!(f, "Invalid calendar date"),
            Self::InvalidTime => write!(f, "Invalid local time"),
            Self::InvalidSide => write!(f, "Invalid injection side"),
            Self::InvalidInterval => write!(f, "Invalid injection interval"),
            Self::DateOverflow => write!(f, "Calendar date is outside the supported range"),
        }
    }
}

impl std::error::Error for DomainError {}
