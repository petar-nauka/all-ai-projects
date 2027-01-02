//! The hour of a board: `2026-12-28 16:55`, by the clock of this computer.

use std::fmt;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Time {
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
}

impl Time {
    pub fn now() -> Self {
        // SAFETY: the structure holds numbers only, and Windows writes the whole of it.
        let now = unsafe {
            let mut now = std::mem::zeroed();
            GetLocalTime(&mut now);
            now
        };
        Self {
            year: now.wYear.into(),
            month: now.wMonth.into(),
            day: now.wDay.into(),
            hour: now.wHour.into(),
            minute: now.wMinute.into(),
        }
    }

    pub fn read(text: &str) -> Option<Self> {
        let (date, hour) = text.trim().split_once(' ')?;
        let numbers = |text: &str, sign: char| {
            text.split(sign)
                .map(|one| one.parse().ok().filter(|_| one.bytes().all(|b| b.is_ascii_digit())))
                .collect::<Option<Vec<i64>>>()
        };
        let (date, hour) = (numbers(date, '-')?, numbers(hour.trim(), ':')?);
        let (&[year, month, day], &[hour, minute]) = (&date[..], &hour[..]) else { return None };
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            2 => 28 + i64::from(leap),
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        let is =
            (1000..=9999).contains(&year) && (1..=days).contains(&day) && hour < 24 && minute < 60;
        is.then_some(Self { year, month, day, hour, minute })
    }

    /// Since some day long ago: only for what lies between two of them. The one hour of summer is not counted.
    pub fn minutes(self) -> i64 {
        // March is the first month here, so the day of a leap year is the last of one.
        let (year, month) = if self.month > 2 {
            (self.year, self.month - 3)
        } else {
            (self.year - 1, self.month + 9)
        };
        let days =
            365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + self.day;
        (days * 24 + self.hour) * 60 + self.minute
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { year, month, day, hour, minute } = self;
        write!(f, "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_is_read_as_it_is_written_and_the_days_are_counted() {
        let of = |text: &str| Time::read(text).unwrap();
        assert_eq!(of("2026-12-28 16:55").to_string(), "2026-12-28 16:55");
        for bad in [
            "28 декември",
            "2026-13-01 10:00",
            "2026-02-29 10:00",
            "2026-01-01",
            "2026-01-01 24:00",
            "",
            "сега",
        ] {
            assert_eq!(Time::read(bad), None, "{bad}");
        }
        let between = |a: &str, b: &str| of(b).minutes() - of(a).minutes();
        assert_eq!(between("2026-12-31 23:59", "2027-01-01 00:00"), 1);
        assert_eq!(between("2028-02-28 10:00", "2028-03-01 10:00"), 2 * 24 * 60);
        assert_eq!(between("2026-01-01 00:00", "2027-01-01 00:00"), 365 * 24 * 60);
        assert!(Time::read(&Time::now().to_string()).is_some());
    }
}
