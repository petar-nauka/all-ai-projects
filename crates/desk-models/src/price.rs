//! What a model costs. All in thousandths of a dollar for a million tokens, which is the same as billionths of a
//! dollar for one: 150 is $0.15. What is finer is rounded up.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "kind")]
pub enum Price {
    /// It can change with the hour or with the length of the request: then `most` is the highest, and the first is
    /// the lowest.
    Known {
        input: u32,
        output: u32,
        input_most: u32,
        output_most: u32,
    },
    /// By the word of the place, or because it runs on this computer.
    Free,
    Unknown,
}

impl Price {
    pub(crate) fn always(input: u32, output: u32) -> Self {
        Self::Known { input, output, input_most: input, output_most: output }
    }
}

/// When the prices that stand in the source were read: [`OLLAMA`], and in the rows of `platform.rs`.
pub const PRICES_READ_ON: &str = "2027-01-01";

/// Ollama says its prices on <https://ollama.com/pricing> alone. The page calls a model by its name without what stands after the colon,
/// but for `gpt-oss`; here each stands as it is in the list of the service, so a new one has no price until it is
/// read. Where a price is lower outside the busy hours, both are here: input, output, the highest of each.
const OLLAMA: &[(&str, u32, u32, u32, u32)] = &[
    ("beam", 125, 400, 125, 400),
    // Two that do not chat: the page has no price for their output.
    ("deepseek-v4-pro:0813", 660, 1_980, 1_320, 3_960),
    ("deepseek-v4.1-flash", 150, 600, 300, 1_200),
    ("deepseek-v4.1-flash:1017", 150, 600, 300, 1_200),
    ("deepseek-v4.1-flash:1214", 150, 600, 300, 1_200),
    ("ergo", 1_100, 3_300, 1_100, 3_300),
    ("gemma4:31b", 140, 400, 140, 400),
    ("glm-5.2", 1_400, 4_400, 1_400, 4_400),
    ("glm-5.3", 1_400, 4_400, 1_400, 4_400),
    ("glm-5.3-flash", 150, 500, 150, 500),
    ("glm-5.4", 1_400, 4_400, 1_400, 4_400),
    ("gpt-oss:120b", 150, 600, 150, 600),
    ("gpt-oss:20b", 70, 300, 70, 300),
    ("hy4", 834, 2_501, 834, 2_501),
    ("inkling-2-small", 300, 1_000, 300, 1_000),
    ("kimi-k2.6", 950, 4_000, 950, 4_000),
    ("kimi-k2.7-code", 950, 4_000, 950, 4_000),
    ("kimi-k3", 3_000, 15_000, 3_000, 15_000),
    ("kimi-k3.1-pro", 2_000, 10_000, 2_000, 10_000),
    ("kimi-k3.2-flash", 300, 1_200, 300, 1_200),
    ("mimo-v2.6-flash", 140, 280, 140, 280),
    ("mimo-v2.6-pro", 435, 870, 435, 870),
    ("minimax-m3", 600, 2_400, 600, 2_400),
    ("minimax-m3.1-flash", 150, 600, 150, 600),
    ("mistral-large-4", 700, 2_100, 700, 2_100),
    ("muse-spark-open", 1_250, 4_250, 1_250, 4_250),
    ("nemotron-3-super", 15, 600, 15, 600),
    ("nemotron-3-ultra", 100, 3_000, 100, 3_000),
    ("nemotron-3.5-super", 190, 630, 190, 630),
];

pub(crate) fn of_ollama(name: &str) -> Price {
    let found = OLLAMA.iter().find(|one| one.0 == name);
    found.map_or(Price::Unknown, |&(_, input, output, input_most, output_most)| Price::Known {
        input,
        output,
        input_most,
        output_most,
    })
}

/// `"0.0000003"`, dollars for one token, is 300. Only digits and one point: what is written otherwise, is under zero
/// or does not fit, is not known.
pub(crate) fn for_one(said: &Value) -> Option<u32> {
    let text = said.as_str()?;
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || text.len() > 40 || !digits(whole) || !digits(part) {
        return None;
    }
    let (near, far) = part.split_at(part.len().min(9));
    let whole: u64 = whole.parse().ok()?;
    let near: u64 = format!("{near:0<9}").parse().ok()?;
    let finer = u64::from(far.bytes().any(|b| b != b'0'));
    let all = whole.checked_mul(1_000_000_000)?.checked_add(near)?.checked_add(finer)?;
    u32::try_from(all).ok()
}

/// A number of dollars for a million. What a computer adds at the end of such a number is no price.
pub(crate) fn in_thousandths(said: &Value) -> Option<u32> {
    let sum = (said.as_f64()? * 1_000.0 - 1e-6).ceil();
    (0.0..=f64::from(u32::MAX)).contains(&sum).then_some(sum as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_for_one_token_is_read_exactly_or_not_at_all() {
        let of = |text: &str| for_one(&Value::from(text));
        for (text, price) in [
            ("0.0000003", 300),
            ("0.00000015", 150),
            ("0", 0),
            ("0.0", 0),
            ("0.00018", 180_000),
            // Finer than a thousandth: up, and never to nothing.
            ("0.00000000015", 1),
            ("0.0000003001", 301),
            ("0.00000030000", 300),
            ("4", 4_000_000_000),
        ] {
            assert_eq!(of(text), Some(price), "{text}");
        }
        for bad in [
            "-1",
            "",
            ".",
            ".5",
            "1e99",
            "1e-7",
            "x",
            "0.1.2",
            " 0",
            "+1",
            "5",
            "99999999999999999999",
            "0,1",
        ] {
            assert_eq!(of(bad), None, "{bad:?}");
        }
        assert_eq!(for_one(&Value::from(0.1)), None);
        assert_eq!(for_one(&Value::Null), None);
    }

    #[test]
    fn a_price_of_ollama_is_that_of_its_page_and_of_no_other_name() {
        let known = |input, output, input_most, output_most| Price::Known {
            input,
            output,
            input_most,
            output_most,
        };
        assert_eq!(of_ollama("glm-5.3-flash"), known(150, 500, 150, 500));
        assert_eq!(of_ollama("deepseek-v4.1-flash"), known(150, 600, 300, 1_200));
        assert_eq!(of_ollama("glm-5.3-flash:new"), Price::Unknown);
        assert_eq!(of_ollama("clef:27b"), Price::Unknown);
        for (i, one) in OLLAMA.iter().enumerate() {
            assert!(OLLAMA.iter().skip(i + 1).all(|other| other.0 != one.0), "{}", one.0);
            assert!(one.1 > 0 && one.1 <= one.3 && one.2 > 0 && one.2 <= one.4, "{}", one.0);
        }
    }
}
