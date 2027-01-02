//! What is asked, as far as the relay has to understand it.

use crate::relay::Service;
use serde_json::Value;
use serde_json::value::{RawValue, to_raw_value};
use std::collections::BTreeMap;

/// What goes on to the service. All else is left out: it may read `Model` or `N` as the names below, by
/// which the request is bounded.
const PASSED: [&str; 16] = [
    "model",
    "messages",
    "tools",
    "tool_choice",
    "parallel_tool_calls",
    "response_format",
    "reasoning_effort",
    "temperature",
    "top_p",
    "frequency_penalty",
    "presence_penalty",
    "seed",
    "stop",
    "max_tokens",
    "max_completion_tokens",
    "n",
];

/// The request as it goes on, or `None` when it is not one that may. Everything inside stays letter by
/// letter as it was; only the names that the relay sets itself are changed.
pub fn bounded(body: &[u8], model: &str, most: u32, service: &Service) -> Option<Vec<u8>> {
    let mut asked: BTreeMap<String, Box<RawValue>> = serde_json::from_slice(body).ok()?;
    asked.retain(|name, _| PASSED.contains(&&**name));
    let read = |name: &str| {
        asked.get(name).and_then(|value| serde_json::from_str::<Value>(value.get()).ok())
    };
    if read("model")?.as_str()? != model || !read("messages")?.is_array() {
        return None;
    }
    // More than one answer would cost more than what was bounded.
    if read("n").is_some_and(|n| !n.is_null() && n != 1) {
        return None;
    }
    let wanted = ["max_completion_tokens", "max_tokens"].into_iter().filter_map(read);
    let most = wanted.filter_map(|n| n.as_u64()).filter(|n| *n > 0).fold(most.into(), u64::min);
    // Both names are known to Ollama, by its source of 0.40.26 the first counts more. Another service can
    // refuse a request with two.
    asked.remove("max_completion_tokens");
    let set = [
        service.both_limits.then(|| ("max_completion_tokens", most.into())),
        Some(("max_tokens", most.into())),
        Some(("stream", true.into())),
        Some(("stream_options", serde_json::json!({ "include_usage": true }))),
    ];
    for (name, value) in set.into_iter().flatten().chain(service.also.iter().cloned()) {
        asked.insert(name.into(), to_raw_value::<Value>(&value).ok()?);
    }
    serde_json::to_vec(&asked).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::Goal;
    use desk_web::Server;

    fn passed(body: &str) -> Option<Value> {
        passed_to(&ollama(), body)
    }

    fn ollama() -> Service {
        Service::new("Ollama", Goal::Known(Server::Here(1), String::new()))
    }

    fn passed_to(service: &Service, body: &str) -> Option<Value> {
        let body = bounded(body.as_bytes(), "ours", 1000, service)?;
        serde_json::from_slice(&body).ok()
    }

    /// What the place has to hold to is set here, whatever the program says of it.
    #[test]
    fn what_is_set_for_a_place_goes_in_every_request_and_replaces_what_was_asked() {
        let deny = serde_json::json!({ "data_collection": "deny" });
        let service = Service {
            both_limits: false,
            also: vec![("provider", deny.clone())],
            ..Service::new("OpenRouter", Goal::Known(Server::Here(1), String::new()))
        };
        for more in ["", r#","provider":{"data_collection":"allow"}"#] {
            let body =
                format!(r#"{{"model":"ours","messages":[],"max_completion_tokens":50{more}}}"#);
            let body = passed_to(&service, &body).unwrap();
            assert_eq!(body["provider"], deny);
            assert_eq!(body["max_tokens"], 50);
            assert!(body.get("max_completion_tokens").is_none());
        }
    }

    #[test]
    fn only_our_model_and_one_answer_go_through() {
        assert!(passed(r#"{"model":"ours","messages":[]}"#).is_some());
        assert!(passed(r#"{"model":"ours","messages":[],"n":1}"#).is_some());
        for bad in [
            r#"{"model":"other","messages":[]}"#,
            r#"{"messages":[]}"#,
            r#"{"model":["ours"],"messages":[]}"#,
            r#"{"model":"ours"}"#,
            r#"{"model":"ours","messages":"text"}"#,
            r#"{"model":"ours","messages":[],"n":2}"#,
            r#"[]"#,
            "",
        ] {
            assert_eq!(passed(bad), None, "{bad}");
        }
        // Of two that have one name the last counts, here and in what goes on: only one goes on.
        let twice = r#"{"model":"other","messages":[],"model":"ours"}"#;
        assert_eq!(passed(twice).unwrap()["model"], "ours");
        assert_eq!(passed(r#"{"model":"ours","messages":[],"model":"other"}"#), None);
    }

    #[test]
    fn an_answer_is_never_longer_than_the_most() {
        for (asked, most) in [
            ("", 1000),
            (r#","max_tokens":50"#, 50),
            (r#","max_completion_tokens":32000"#, 1000),
            (r#","max_completion_tokens":20,"max_tokens":900000"#, 20),
            (r#","max_tokens":0"#, 1000),
            (r#","max_tokens":-1"#, 1000),
            (r#","max_tokens":null,"stream":false"#, 1000),
        ] {
            let body = passed(&format!(r#"{{"model":"ours","messages":[]{asked}}}"#)).unwrap();
            assert_eq!(body["max_completion_tokens"], most, "{asked}");
            assert_eq!(body["max_tokens"], most, "{asked}");
            assert_eq!(body["stream"], true);
            assert_eq!(body["stream_options"]["include_usage"], true);
        }
    }

    /// The service reads names without regard to their case. The third has the sign of Kelvin for its K.
    #[test]
    fn a_name_in_other_letters_does_not_go_round_the_bounds() {
        for name in
            ["Model", "N", "max_to\u{212a}ens", "MAX_TOKENS", "Stream", "web_search_options"]
        {
            let body = format!(r#"{{"model":"ours","messages":[],"{name}":5}}"#);
            let body = passed(&body).unwrap();
            assert!(body.get(name).is_none(), "{body}");
        }
    }

    #[test]
    fn what_is_inside_stays_letter_by_letter() {
        let inside = r#"[{"z":1, "a":1.10, "text":"я\u0041"}]"#;
        let body = format!(r#"{{"tools":{inside},"model":"ours","messages":{inside}}}"#);
        let body =
            String::from_utf8(bounded(body.as_bytes(), "ours", 9, &ollama()).unwrap()).unwrap();
        assert_eq!(body.matches(inside).count(), 2, "{body}");
    }
}
