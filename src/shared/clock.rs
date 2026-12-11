use chrono::{DateTime, FixedOffset, NaiveDate, Utc};

/// WIB (Asia/Jakarta) is UTC+7 all year; no daylight saving.
pub const WIB_OFFSET_SECONDS: i32 = 7 * 60 * 60;

pub fn wib_offset() -> FixedOffset {
    FixedOffset::east_opt(WIB_OFFSET_SECONDS).expect("WIB offset is always valid")
}

pub fn to_wib(value: DateTime<Utc>) -> DateTime<FixedOffset> {
    value.with_timezone(&wib_offset())
}

/// Time source injected into services so date rules (H-1, today filters) are testable.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;

    fn today_wib(&self) -> NaiveDate {
        self.now().with_timezone(&wib_offset()).date_naive()
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

#[derive(Debug, Clone)]
pub struct FixedClock {
    now: DateTime<Utc>,
}

impl FixedClock {
    pub fn new(now: DateTime<Utc>) -> Self {
        Self { now }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.now
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDate, Utc};

    use super::{Clock as _, FixedClock};

    #[test]
    fn today_wib_uses_the_jakarta_date_not_utc() {
        let now = DateTime::parse_from_rfc3339("2026-12-10T18:30:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let clock = FixedClock::new(now);

        // 18:30 UTC is 01:30 WIB on the next day.
        assert_eq!(
            clock.today_wib(),
            NaiveDate::from_ymd_opt(2026, 12, 11).expect("date")
        );
    }
}
