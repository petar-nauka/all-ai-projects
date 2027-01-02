//! What is left. Ollama: <https://docs.ollama.com/api/balance>. OpenRouter:
//! <https://openrouter.ai/docs/api/api-reference/api-keys/get-current-api-key>. Both read on 2027-01-01, and both tell
//! also whether the key is good.

use crate::model::now;
use serde::Serialize;
use serde_json::Value;

/// Sums are in cents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Money {
    /// When it came, in milliseconds.
    pub at: u64,
    /// What the plan includes.
    pub included: Option<Included>,
    /// Bought beside the plan, and not used.
    pub bought: Option<i64>,
    /// How much this key may use, when it has such a limit, and how much of that is left. Not the credit of the account.
    pub limit: Option<i64>,
    pub limit_left: Option<i64>,
    /// How much this key has used in all.
    pub used: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "kind")]
pub enum Included {
    Sum {
        left: i64,
        of: i64,
        until: Option<String>,
    },
    /// The older plans: only a part of a hundred, by the smaller of their two limits, and when that one begins anew.
    Percent {
        left: u8,
        until: Option<String>,
    },
}

pub(crate) type Read = fn(&Value) -> Option<Money>;

pub(crate) fn ollama(said: &Value) -> Option<Money> {
    let (included, bought) = (&said["included"], cents(&said["purchased"]["balance_usd"]));
    let part = |name: &str| {
        let left = included[name]["remaining_percent"].as_f64()?;
        let left = (0.0..=100.0).contains(&left).then_some(left.floor() as u8)?;
        Some(Included::Percent { left, until: moment(&included[name]["resets_at"]) })
    };
    let left = |one: &Included| match one {
        Included::Percent { left, .. } => *left,
        Included::Sum { .. } => 100,
    };
    let sum = || {
        let (left, of) = (cents(&included["balance_usd"])?, cents(&included["allowance_usd"])?);
        Some(Included::Sum { left, of, until: moment(&included["period"]["until"]) })
    };
    let included = sum().or_else(|| {
        let mut both = Vec::new();
        for name in ["session", "weekly"] {
            if !included[name].is_null() {
                both.push(part(name)?);
            }
        }
        both.into_iter().min_by_key(left)
    });
    (included.is_some() || bought.is_some()).then(|| Money {
        at: now(),
        included,
        bought,
        limit: None,
        limit_left: None,
        used: None,
    })
}

/// There is a `label` too, with the beginning and the end of the key. It is not read.
pub(crate) fn router(said: &Value) -> Option<Money> {
    let data = &said["data"];
    let used = cents(&data["usage"])?;
    let (limit, limit_left) = (cents(&data["limit"]), cents(&data["limit_remaining"]));
    Some(Money { at: now(), included: None, bought: None, limit, limit_left, used: Some(used) })
}

fn cents(said: &Value) -> Option<i64> {
    let sum = said.as_f64().filter(|sum| sum.abs() < 1e9)?;
    Some((sum * 100.0).round() as i64)
}

/// `2026-10-15T09:30:00Z`, and nothing else that could stand there.
fn moment(said: &Value) -> Option<String> {
    let text = said.as_str().filter(|text| (20..=35).contains(&text.len()))?;
    let form = text.bytes().zip(*b"0000-00-00T00:00:00").all(|(b, form)| match form {
        b'0' => b.is_ascii_digit(),
        sign => b == sign,
    });
    let rest = text.bytes().skip(19).all(|b| b.is_ascii_digit() || b".:+-Z".contains(&b));
    (form && rest).then(|| text.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn what_is_left_at_ollama_is_read_in_both_forms_and_guessed_in_none() {
        let of = |said: Value| ollama(&said).map(|money| (money.included, money.bought));
        let until = Some("2026-10-15T09:30:00Z".to_owned());
        let sum = Included::Sum { left: 7_250, of: 10_000, until: until.clone() };
        let period = json!({"from": "2026-09-15T09:30:00Z", "until": "2026-10-15T09:30:00Z"});
        for (said, expected) in [
            (
                json!({"included": {"balance_usd": 72.5, "allowance_usd": 100, "period": period}, "purchased": {"balance_usd": 25}}),
                Some((Some(sum), Some(2_500))),
            ),
            (
                json!({"included": {"session": {"remaining_percent": 75, "resets_at": "2026-10-01T07:00:00Z"}, "weekly": {"remaining_percent": 40.9, "resets_at": "2026-10-15T09:30:00Z"}}, "purchased": {"balance_usd": 0}}),
                Some((Some(Included::Percent { left: 40, until }), Some(0))),
            ),
            (
                json!({"included": {"session": {"remaining_percent": 75}, "weekly": {}}, "purchased": {"balance_usd": 1}}),
                Some((None, Some(100))),
            ),
            (json!({"included": {"balance_usd": "5", "allowance_usd": 10}}), None),
            (json!({}), None),
        ] {
            assert_eq!(of(said.clone()), expected, "{said}");
        }
    }

    #[test]
    fn a_moment_is_one_or_nothing() {
        for good in
            ["2026-10-15T09:30:00Z", "2026-10-15T09:30:00.123Z", "2026-10-15T09:30:00+02:00"]
        {
            assert_eq!(moment(&json!(good)).as_deref(), Some(good));
        }
        for bad in
            ["2026-10-15", "2026-10-15T09:30:00<b>", "soon, very soon, yes", "2026-10-15 09:30:00Z"]
        {
            assert_eq!(moment(&json!(bad)), None, "{bad}");
        }
    }

    #[test]
    fn the_label_of_a_key_goes_nowhere() {
        let said = json!({"data": {"label": "sk-or-v1-au7...890", "limit": 100, "limit_remaining": 74.5, "usage": 25.5}});
        let money = router(&said).unwrap();
        assert_eq!(
            (money.limit, money.limit_left, money.used),
            (Some(10_000), Some(7_450), Some(2_550))
        );
        assert!(!serde_json::to_string(&money).unwrap().contains("sk-or"));
        let none = router(&json!({"data": {"limit": null, "limit_remaining": null, "usage": 0}}));
        assert_eq!(none.map(|m| (m.limit, m.limit_left, m.used)), Some((None, None, Some(0))));
        assert_eq!(router(&json!({"data": {}})), None);
    }
}
