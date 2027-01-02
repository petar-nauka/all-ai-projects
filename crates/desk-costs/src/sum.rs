//! One sum of tokens and money, and how a later one is compared with an earlier one.

use serde::{Deserialize, Serialize};

/// A part that is missing is not known, and that is never 0. Money is in billionths of a dollar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Sum {
    /// What was new in the questions, with what was written into the memory of the service.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sent: Option<u64>,
    /// In the place of `sent`, where nobody says how much of it was read again from that memory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whole: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered: Option<u64>,
    /// Read again from the memory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<u64>,
    /// The questions for which no count came, and the most that they can have cost. It is not in `cost`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unknown: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub most: Option<u64>,
}

impl Sum {
    fn each(self, other: Self, both: impl Fn(Option<u64>, Option<u64>) -> Option<u64>) -> Self {
        Self {
            sent: both(self.sent, other.sent),
            whole: both(self.whole, other.whole),
            answered: both(self.answered, other.answered),
            cached: both(self.cached, other.cached),
            cost: both(self.cost, other.cost),
            unknown: both(self.unknown, other.unknown),
            most: both(self.most, other.most),
        }
    }

    fn all(self) -> [Option<u64>; 7] {
        let Self { sent, whole, answered, cached, cost, unknown, most } = self;
        [sent, whole, answered, cached, cost, unknown, most]
    }

    pub(crate) fn and(self, more: Self) -> Self {
        self.each(more, |a, b| match (a, b) {
            (None, None) => None,
            (a, b) => Some(a.unwrap_or(0).saturating_add(b.unwrap_or(0))),
        })
    }

    /// A part that is not known here is that of `before`.
    pub(crate) fn or(self, before: Self) -> Self {
        self.each(before, Option::or)
    }

    /// What has come since `before`. A part that is not known now stays so.
    pub(crate) fn since(self, before: Self) -> Self {
        self.each(before, |now, before| now.map(|now| now.saturating_sub(before.unwrap_or(0))))
    }

    /// Something in it is less than it was, so it counts from a new beginning.
    pub(crate) fn is_anew(self, before: Self) -> bool {
        let less = |(now, before): (Option<u64>, Option<u64>)| {
            now.zip(before).is_some_and(|(now, before)| now < before)
        };
        self.all().into_iter().zip(before.all()).any(less)
    }

    pub(crate) fn is_nothing(self) -> bool {
        self.all().into_iter().all(|part| part.unwrap_or(0) == 0)
    }
}
