//! Calendar date of a scan. Core has no clock: callers pass the date in.

use serde::{Deserialize, Serialize};

use crate::BreachDate;

/// A full calendar date (the day a scan ran).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CalendarDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    /// Validates month (1–12) and day (1–31).
    #[must_use]
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some(Self { year, month, day })
    }

    /// Whole months from `date` to `self`, at month precision, never negative.
    /// A breach date without a month is treated as mid-year (July).
    #[must_use]
    pub fn months_since(self, date: BreachDate) -> u32 {
        let now = i64::from(self.year) * 12 + i64::from(self.month) - 1;
        let then = i64::from(date.year) * 12 + i64::from(date.month.unwrap_or(7)) - 1;
        u32::try_from((now - then).max(0)).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_since() {
        let today = CalendarDate::new(2026, 11, 15).unwrap();
        assert_eq!(
            today.months_since(BreachDate::parse("2026-11-01").unwrap()),
            0
        );
        assert_eq!(
            today.months_since(BreachDate::parse("2025-03").unwrap()),
            20
        );
        // Year only → July.
        assert_eq!(today.months_since(BreachDate::parse("2019").unwrap()), 88);
        // Future dates (wrong clock, bad data) clamp to 0.
        assert_eq!(today.months_since(BreachDate::parse("2027-01").unwrap()), 0);
    }

    #[test]
    fn validates() {
        assert!(CalendarDate::new(2026, 13, 1).is_none());
        assert!(CalendarDate::new(2026, 2, 0).is_none());
    }
}
