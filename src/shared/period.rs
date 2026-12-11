use std::{fmt, str::FromStr};

use chrono::NaiveDate;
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

impl Period {
    /// Shifts by whole months (negative allowed). Only used with validated periods.
    pub fn add_months(self, months: i32) -> Self {
        let total = i32::from(self.year) * 12 + i32::from(self.month) - 1 + months;
        let year = i16::try_from(total.div_euclid(12)).expect("year fits in i16");
        let month = u8::try_from(total.rem_euclid(12) + 1).expect("month fits in u8");

        Self { year, month }
    }

    pub fn start_date(self) -> NaiveDate {
        NaiveDate::from_ymd_opt(i32::from(self.year), u32::from(self.month), 1)
            .expect("validated period maps to a date")
    }

    pub fn end_date_exclusive(self) -> NaiveDate {
        self.add_months(1).start_date()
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

    #[test]
    fn month_boundaries_wrap_across_years() {
        let period: Period = "2026-12".parse().expect("period");
        assert_eq!(period.start_date().to_string(), "2026-12-01");
        assert_eq!(period.end_date_exclusive().to_string(), "2027-01-01");
        assert_eq!(period.add_months(-11).to_string(), "2026-01");
    }
}
