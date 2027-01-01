//! When to ask again. The hours are given, in milliseconds since 1970.

use crate::{Answer, Release, read};
use serde::{Deserialize, Serialize};

const HOUR: i64 = 60 * 60 * 1000;
pub const FOUR_HOURS: i64 = 4 * HOUR;
pub const DAY: i64 = 24 * HOUR;

/// How a request ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum End {
    /// There was an answer with a number.
    Told,
    NoNetwork,
    /// Asked too often from this address of the internet, by whoever is behind it.
    TooOften,
    /// Another refusal, or an answer that says something else.
    Strange,
}

impl End {
    fn pause(self) -> i64 {
        match self {
            Self::Told | Self::TooOften => DAY,
            Self::NoNetwork | Self::Strange => FOUR_HOURS,
        }
    }
}

pub fn end_of(answer: &Answer) -> (End, Option<Release>) {
    match answer {
        Answer::Whole(bytes) => match read(bytes) {
            Some(release) => (End::Told, Some(release)),
            None => (End::Strange, None),
        },
        Answer::Refused(403 | 429) => (End::TooOften, None),
        Answer::Refused(_) | Answer::Strange => (End::Strange, None),
        Answer::Nobody => (End::NoNetwork, None),
    }
}

/// Whether the clock asks now. `asked` is when it was asked last, by the clock or by a press, and `end`
/// how that ended; nothing when the program was closed before it did.
pub fn due(now: i64, asked: Option<i64>, end: Option<End>) -> bool {
    let Some(asked) = asked else { return true };
    // A clock that was set back would otherwise put it off for as long.
    now < asked || now - asked >= end.unwrap_or(End::NoNetwork).pause()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_a_day_and_after_a_failure_once_in_four_hours() {
        let at = 1_800_000_000_000;
        assert!(due(at, None, None));
        for (end, pause) in [
            (Some(End::Told), DAY),
            (Some(End::TooOften), DAY),
            (Some(End::NoNetwork), FOUR_HOURS),
            (Some(End::Strange), FOUR_HOURS),
            (None, FOUR_HOURS),
        ] {
            assert!(!due(at, Some(at), end), "{end:?}");
            assert!(!due(at + pause - 1, Some(at), end), "{end:?}");
            assert!(due(at + pause, Some(at), end), "{end:?}");
        }
        assert!(due(at - 1, Some(at), Some(End::Told)), "the clock was set back");
    }

    #[test]
    fn each_answer_has_its_end() {
        let end = |answer| end_of(&answer).0;
        let good = br#"{"tag_name":"v0.6.0"}"#.to_vec();
        assert_eq!(end(Answer::Whole(good)), End::Told);
        assert_eq!(end(Answer::Whole(b"<html>".to_vec())), End::Strange);
        assert_eq!(end(Answer::Strange), End::Strange);
        assert_eq!(end(Answer::Nobody), End::NoNetwork);
        for (status, expected) in
            [(403, End::TooOften), (429, End::TooOften), (404, End::Strange), (500, End::Strange)]
        {
            assert_eq!(end(Answer::Refused(status)), expected, "{status}");
        }
    }
}
