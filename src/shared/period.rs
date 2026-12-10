use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

/// A billing period `YYYY-MM` (wire format), e.g. `2026-12`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Period {
    pub year: i16,
    pub month: u8,
}

impl FromStr for Period {
    type Err = PeriodError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (year, month) = value.split_once('-').ok_or(PeriodError::Format)?;
        if year.len() != 4 || month.len() != 2 {
            return Err(PeriodError::Format);
        }

        let year: i16 = year.parse().map_err(|_| PeriodError::Format)?;
        let month: u8 = month.parse().map_err(|_| PeriodError::Format)?;

        if year <= 0 {
            return Err(PeriodError::Year);
        }
        if !(1..=12).contains(&month) {
            return Err(PeriodError::Month);
        }

        Ok(Self { year, month })
    }
}

impl fmt::Display for Period {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

impl TryFrom<String> for Period {
    type Error = PeriodError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Period> for String {
    fn from(period: Period) -> Self {
        period.to_string()
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PeriodError {
    #[error("period must use the YYYY-MM format")]
    Format,
    #[error("month must be between 01 and 12")]
    Month,
    #[error("year must be positive")]
    Year,
}

#[cfg(test)]
mod tests {
    use super::{Period, PeriodError};

    #[test]
    fn parses_and_renders() {
        let period: Period = "2026-12".parse().expect("valid period");
        assert_eq!(period.year, 2026);
        assert_eq!(period.month, 12);
        assert_eq!(period.to_string(), "2026-12");
    }

    #[test]
    fn rejects_invalid_values() {
        assert_eq!(
            "2026-13".parse::<Period>().expect_err("month"),
            PeriodError::Month
        );
        assert_eq!(
            "0000-12".parse::<Period>().expect_err("year"),
            PeriodError::Year
        );
        assert_eq!(
            "2026-1".parse::<Period>().expect_err("format"),
            PeriodError::Format
        );
        assert_eq!(
            "2026".parse::<Period>().expect_err("format"),
            PeriodError::Format
        );
    }

    #[test]
    fn serde_uses_the_string_wire_format() {
        let json = serde_json::to_string(&"2026-12".parse::<Period>().expect("period"))
            .expect("serialize");
        assert_eq!(json, "\"2026-12\"");

        let period: Period = serde_json::from_str("\"2026-12\"").expect("deserialize");
        assert_eq!(period.month, 12);
    }
}
