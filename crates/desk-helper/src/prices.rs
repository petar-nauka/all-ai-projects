//! The models that can be asked and what they cost. Only with a known price can the most for a day be
//! held, so no other is asked.

/// When the prices were read, at <https://ollama.com/pricing>.
pub const READ_ON: &str = "2026-12-31";

/// A price is in thousandths of a dollar for a million tokens, which is the same as billionths of a
/// dollar for one: 140 is $0.14. All sums here are in billionths of a dollar.
#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    pub name: &'static str,
    pub input: u32,
    pub output: u32,
}

/// Input that the service still remembers is cheaper there. It is counted here at the full price.
pub const MODELS: &[Model] = &[
    Model { name: "mimo-v2.6-flash", input: 140, output: 280 },
    Model { name: "gpt-oss:20b", input: 70, output: 300 },
    Model { name: "glm-5.3-flash", input: 150, output: 500 },
    Model { name: "minimax-m3.1-flash", input: 150, output: 600 },
    Model { name: "nemotron-3.5-super", input: 190, output: 630 },
    Model { name: "kimi-k2.7-code", input: 950, output: 4_000 },
    Model { name: "glm-5.3", input: 1_400, output: 4_400 },
];

/// What the service puts around a task, in tokens. Far more than was seen.
const AROUND: u64 = 1_000;

pub fn model(name: &str) -> Option<&'static Model> {
    MODELS.iter().find(|model| model.name == name)
}

impl Model {
    pub fn cost(&self, into: u64, out: u64) -> u64 {
        let input = into.saturating_mul(self.input.into());
        input.saturating_add(out.saturating_mul(self.output.into()))
    }

    /// The most that a task can cost. A token is never shorter than a byte.
    pub fn worst(&self, text: &str, most: u32) -> u64 {
        self.cost(text.len() as u64 + AROUND, most.into())
    }

    /// By what the service counted. What it did not count is taken as the worst.
    pub fn counted(&self, text: &str, most: u32, into: Option<u64>, out: Option<u64>) -> u64 {
        self.cost(into.unwrap_or(text.len() as u64 + AROUND), out.unwrap_or(most.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_is_that_of_the_page() {
        let model = model("mimo-v2.6-flash").unwrap();
        // $0.14 for a million in, $0.28 for a million out.
        assert_eq!(model.cost(1_000_000, 0), 140_000_000);
        assert_eq!(model.cost(0, 1_000_000), 280_000_000);
        assert_eq!(super::model("glm-9"), None);
        assert_eq!(super::model("Mimo-v2.6-flash"), None);
    }

    #[test]
    fn the_worst_is_never_under_what_can_be_counted() {
        for model in MODELS {
            // A letter of our alphabet has two bytes, and at most as many tokens.
            let worst = model.worst("Ключ", 10);
            assert_eq!(worst, model.cost(8 + 1_000, 10));
            assert_eq!(model.counted("Ключ", 10, None, None), worst);
            assert!(model.counted("Ключ", 10, Some(12), None) < worst);
            assert_eq!(model.counted("Ключ", 10, Some(12), Some(3)), model.cost(12, 3));
        }
        assert_eq!(MODELS[0].cost(u64::MAX, u64::MAX), u64::MAX);
    }
}
