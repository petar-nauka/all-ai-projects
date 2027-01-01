//! The clock and the calendar of the user. A day goes from midnight to midnight on the wall; it
//! can have 23 or 25 hours.

use crate::Time;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::System::Time::{
    FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx,
    TzSpecificLocalTimeToSystemTimeEx,
};

/// `2026-12-31`, in this order also as a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Date {
    year: i64,
    month: i64,
    day: i64,
}

impl Date {
    /// Nothing when there is no such day.
    pub fn new(year: i64, month: i64, day: i64) -> Option<Self> {
        let date = Self { year, month, day };
        let known = (1970..=9999).contains(&year) && (1..=12).contains(&month) && day >= 1;
        (known && Self::from_number(date.number()) == date).then_some(date)
    }

    pub fn read(text: &str) -> Option<Self> {
        let number = |part: &str| {
            let digits = part.bytes().all(|b| b.is_ascii_digit());
            digits.then(|| part.parse().ok()).flatten()
        };
        let mut parts = text.split('-');
        let [year, month, day] = [parts.next()?, parts.next()?, parts.next()?];
        let whole = [year.len(), month.len(), day.len()] == [4, 2, 2] && parts.next().is_none();
        Self::new(number(year)?, number(month)?, number(day)?).filter(|_| whole)
    }

    pub fn plus(self, days: i64) -> Self {
        Self::from_number(self.number() + days)
    }

    /// The days since 1970-01-01, by the calendar of Gregory.
    fn number(self) -> i64 {
        let year = self.year - i64::from(self.month <= 2);
        let of_era = year.rem_euclid(400);
        let of_year = (153 * ((self.month + 9) % 12) + 2) / 5 + self.day - 1;
        year.div_euclid(400) * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year
            - 719_468
    }

    fn from_number(days: i64) -> Self {
        let days = days + 719_468;
        let of_era = days.rem_euclid(146_097);
        let years = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * years + years / 4 - years / 100);
        let part = (5 * of_year + 2) / 153;
        let month = if part < 10 { part + 3 } else { part - 9 };
        Self {
            year: years + days.div_euclid(146_097) * 400 + i64::from(month <= 2),
            month,
            day: of_year - (153 * part + 2) / 5 + 1,
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl From<Date> for String {
    fn from(date: Date) -> Self {
        date.to_string()
    }
}

impl TryFrom<String> for Date {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::read(&text).ok_or("not a date")
    }
}

/// Given from outside, so that a day can be tried in a moment.
pub trait Clock: Send + Sync {
    fn now(&self) -> Time;
    fn date(&self, at: Time) -> Date;
    /// The midnight with which it begins.
    fn begins(&self, date: Date) -> Time;
}

impl<C: Clock + ?Sized> Clock for std::sync::Arc<C> {
    fn now(&self) -> Time {
        (**self).now()
    }

    fn date(&self, at: Time) -> Date {
        (**self).date(at)
    }

    fn begins(&self, date: Date) -> Time {
        (**self).begins(date)
    }
}

/// By the settings of Windows, with the summer time of the year in question.
pub struct Windows;

/// Between 1601, from which Windows counts, and 1970.
const FROM_1601: i64 = 11_644_473_600_000;

fn of_windows(at: Time) -> SYSTEMTIME {
    let ticks = ((at + FROM_1601).max(0) as u64) * 10_000;
    let file = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let mut time = SYSTEMTIME::default();
    // SAFETY: both live until the call returns. A time that it does not take leaves zeros.
    unsafe { FileTimeToSystemTime(&file, &mut time) };
    time
}

impl Clock for Windows {
    fn now(&self) -> Time {
        let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        Time::try_from(since.as_millis()).unwrap_or(Time::MAX)
    }

    fn date(&self, at: Time) -> Date {
        let (time, mut here) = (of_windows(at), SYSTEMTIME::default());
        // SAFETY: both live until the call returns; without a zone it is that of the user.
        let done = unsafe { SystemTimeToTzSpecificLocalTimeEx(std::ptr::null(), &time, &mut here) };
        let day = if done != 0 { here } else { time };
        Date { year: day.wYear.into(), month: day.wMonth.into(), day: day.wDay.into() }
    }

    fn begins(&self, date: Date) -> Time {
        let midnight = SYSTEMTIME {
            wYear: date.year as u16,
            wMonth: date.month as u16,
            wDay: date.day as u16,
            ..SYSTEMTIME::default()
        };
        let (mut time, mut file) = (SYSTEMTIME::default(), FILETIME::default());
        // SAFETY: all of them live until the calls return.
        unsafe {
            if TzSpecificLocalTimeToSystemTimeEx(std::ptr::null(), &midnight, &mut time) == 0 {
                time = midnight;
            }
            SystemTimeToFileTime(&time, &mut file);
        }
        let ticks = (u64::from(file.dwHighDateTime) << 32) | u64::from(file.dwLowDateTime);
        (ticks / 10_000) as i64 - FROM_1601
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_calendar() {
        let day = |text: &str| Date::read(text).unwrap();
        assert_eq!((day("1970-01-01").number(), day("2000-03-01").number()), (0, 11_017));
        for (date, next) in [
            ("2026-12-31", "2027-01-01"),
            ("2028-02-28", "2028-02-29"),
            ("2100-02-28", "2100-03-01"),
        ] {
            assert_eq!(day(date).plus(1).to_string(), next);
            assert_eq!(day(next).plus(-1).to_string(), date);
        }
        for number in 0..60_000 {
            assert_eq!(Date::from_number(number).number(), number);
        }
        for not in [
            "",
            "2026-13-01",
            "2026-02-29",
            "2026-1-1",
            "2026-01-01-01",
            "+026-01-01",
            "off",
            "2026-00-10",
        ] {
            assert_eq!(Date::read(not), None, "{not}");
        }
    }

    /// In whatever zone this computer is: the midnight of a day belongs to it, and the moment
    /// before does not.
    #[test]
    fn the_midnights_of_windows() {
        let mut date = Date::read("2025-01-01").unwrap();
        for _ in 0..800 {
            let (from, to) = (Windows.begins(date), Windows.begins(date.plus(1)));
            assert_eq!((Windows.date(from), Windows.date(to - 1)), (date, date));
            let hours = (to - from) / 3_600_000;
            assert!((23..=25).contains(&hours), "{date}: {hours}");
            date = date.plus(1);
        }
    }
}
