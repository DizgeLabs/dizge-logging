//! The levels of a record.

use std::env;
use std::str::FromStr;

/// Least severe first. `WARNING` is read as `WARN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    /// The level that the variable `LOG_LEVEL` names, INFO if it is absent or blank.
    pub fn from_env() -> Result<Self, InvalidLogLevel> {
        let name = env::var_os("LOG_LEVEL").unwrap_or_default();
        match name.to_string_lossy().trim() {
            "" => Ok(Self::Info),
            name => name.parse(),
        }
    }

    #[must_use]
    pub const fn severity_text(self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }

    /// The number OpenTelemetry gives the level.
    #[must_use]
    pub const fn severity_number(self) -> u8 {
        match self {
            Self::Trace => 1,
            Self::Debug => 5,
            Self::Info => 9,
            Self::Warn => 13,
            Self::Error => 17,
        }
    }
}

impl FromStr for LogLevel {
    type Err = InvalidLogLevel;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name.trim().to_ascii_uppercase().as_str() {
            "TRACE" => Ok(Self::Trace),
            "DEBUG" => Ok(Self::Debug),
            "INFO" => Ok(Self::Info),
            "WARN" | "WARNING" => Ok(Self::Warn),
            "ERROR" => Ok(Self::Error),
            // Never a default: a typo read as INFO would hide the DEBUG output asked for.
            _ => Err(InvalidLogLevel {
                name: name.to_owned(),
            }),
        }
    }
}

/// The text is not the name of a level.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid log level {name:?}; expected one of TRACE, DEBUG, INFO, WARN, ERROR")]
pub struct InvalidLogLevel {
    name: String,
}
