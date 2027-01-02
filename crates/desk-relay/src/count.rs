//! What a session has asked for and what it costs, in billionths of a dollar.

/// In thousandths of a dollar for a million tokens, which is the same as billionths of a dollar for
/// one: 150 is $0.15.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Price {
    pub input: u32,
    pub output: u32,
}

impl Price {
    pub fn of(self, into: u64, out: u64) -> u64 {
        let input = into.saturating_mul(self.input.into());
        input.saturating_add(out.saturating_mul(self.output.into()))
    }
}

/// What the page shows. The cost is a sum by a price that was written down, and not a bill.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Count {
    /// On their way now. While this is not 0, something works, whatever the program says.
    pub running: u32,
    /// The most that these can cost. After a sudden end nobody knows more of them.
    pub running_at_most: u64,
    /// Those that the service counted. Without a price the tokens are known and the cost is not.
    pub counted: u32,
    pub into: u64,
    pub out: u64,
    pub cost: u64,
    /// Those that may cost something, but the service gave no count: broken off, stopped, or silent.
    pub unknown: u32,
    /// The most that these can have cost. It is not in `cost`.
    pub unknown_at_most: u64,
    /// What the service refused, by its last number: 401 for the key, 402 for the credit, 404 for the
    /// model, 429 for too much at once.
    pub refused: u32,
    pub last_refusal: Option<u32>,
}

/// How one request ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Counted {
        into: u64,
        out: u64,
    },
    Unknown,
    Refused(u32),
    /// It never left the computer.
    NotSent,
}

impl Count {
    pub fn begin(&mut self, at_most: u64) {
        self.running += 1;
        self.running_at_most = self.running_at_most.saturating_add(at_most);
    }

    /// `at_most` is what [`Count::begin`] was given.
    pub fn end(&mut self, how: Ended, price: Option<Price>, at_most: u64) {
        self.running = self.running.saturating_sub(1);
        self.running_at_most = self.running_at_most.saturating_sub(at_most);
        match how {
            Ended::Counted { into, out } => {
                self.counted += 1;
                self.into += into;
                self.out += out;
                self.cost = self.cost.saturating_add(price.map_or(0, |price| price.of(into, out)));
            }
            Ended::Unknown => {
                self.unknown += 1;
                self.unknown_at_most = self.unknown_at_most.saturating_add(at_most);
            }
            Ended::Refused(status) => {
                self.refused += 1;
                self.last_refusal = Some(status);
            }
            Ended::NotSent => {}
        }
    }
}
