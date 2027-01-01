//! The question how much of the limits is used. The stand-in answers with what stands in `usage.json`;
//! every number is made up.

mod common;

use common::Run;
use desk_claude::{Error, Event, Of, Usage};
use serde_json::{Value, json};

fn told(run: &Run, words: &str) {
    std::fs::write(run.home.path().join("usage.json"), words).unwrap();
}

fn answered(run: &Run) -> (u64, Option<Usage>) {
    let events = run.until(|e| matches!(e, Event::UsageAnswered(..)));
    let Some(Event::UsageAnswered(number, usage)) = events.last() else { unreachable!() };
    (*number, usage.clone())
}

fn asks(run: &Run, number: u64, answer: &Value) -> Option<Usage> {
    told(run, &answer.to_string());
    run.claude.ask_usage(number).unwrap();
    let (of, usage) = answered(run);
    assert_eq!(of, number);
    usage
}

fn rows(usage: &Usage) -> Vec<(&str, f64, Option<i64>)> {
    let name = |of: &'_ Of| match of {
        Of::FiveHours => "5",
        Of::Week => "week",
        Of::Model(_) => "model",
    };
    usage.limits.iter().map(|one| (name(&one.of), one.used, one.resets_at)).collect()
}

/// What `sdk.d.ts` of 0.3.358 says that there is, with a private word in each part that is not read.
fn whole() -> Value {
    json!({
        "session": { "total_cost_usd": 98_765.25, "total_api_duration_ms": 1, "model_usage":
            { "a private model": { "inputTokens": 1 } } },
        "subscription_type": "a private plan",
        "rate_limits_available": true,
        "rate_limits": {
            "five_hour": { "utilization": 21, "utilization_precise": 20.6,
                "resets_at": "2026-12-31T02:20:00.123456+00:00" },
            "seven_day": { "utilization": 8, "resets_at": "2027-01-04T07:00:00Z" },
            "seven_day_opus": { "utilization": 77, "resets_at": null },
            "model_scoped": [
                { "display_name": "Fable", "utilization": 2, "resets_at": null },
                { "display_name": "Without a number", "utilization": null, "resets_at": null },
            ],
            "extra_usage": { "is_enabled": true, "used_credits": 98_765.25, "currency": "a private one" },
        },
        "behaviors": null,
    })
}

#[test]
fn the_numbers_come_with_the_number_of_the_question_and_no_turn_begins() {
    let run = Run::new(&[]);
    let usage = asks(&run, 7, &whole()).unwrap();
    assert!(usage.has_limits);
    assert_eq!(
        rows(&usage),
        [
            ("5", 21.0, Some(1_798_683_600)),
            ("week", 8.0, Some(1_799_046_000)),
            ("model", 2.0, None)
        ]
    );
    assert!(usage.limits[2].of == Of::Model("Fable".into()));
    let sent = run.sent();
    assert!(!sent.iter().any(|line| line["type"] == "user"), "a message went to the model");
    assert_eq!(
        sent.last().unwrap()["request"],
        json!({ "subtype": "get_usage", "skip_behaviors": true })
    );
    // The conversation goes on as before.
    run.claude.send("hello").unwrap();
    run.turn();
    assert!(run.claude.unknown().is_empty(), "{:?}", run.claude.unknown());
}

#[test]
fn nothing_else_of_the_answer_is_given_on_and_a_log_of_events_shows_none_of_it() {
    let run = Run::new(&[]);
    told(&run, &whole().to_string());
    run.claude.ask_usage(1).unwrap();
    let events = run.until(|e| matches!(e, Event::UsageAnswered(..)));
    let Some(Event::UsageAnswered(1, Some(usage))) = events.last() else { panic!("no answer") };
    assert_eq!(format!("{:?}", events.last().unwrap()), "UsageAnswered(1, Some(Usage { .. }))");
    assert_eq!(format!("{:?}", usage.limits[2]), "Percent { .. }");
    assert_eq!(format!("{:?}", usage.limits[2].of), "Of { .. }");
    // What is not read is not in the type: only these fields are there.
    let Usage { has_limits: true, limits } = usage else { panic!("limits") };
    assert_eq!(limits.len(), 3);
}

#[test]
fn a_refusal_and_a_strange_answer_give_nothing_and_the_conversation_goes_on() {
    let run = Run::new(&[]);
    run.claude.ask_usage(1).unwrap();
    assert!(answered(&run) == (1, None), "it refused");
    for strange in [
        json!(null),
        json!([]),
        json!("21%"),
        json!({ "rate_limits": { "five_hour":
        { "utilization": 21, "resets_at": null } } }),
    ] {
        assert!(asks(&run, 2, &strange).is_none(), "{strange}");
    }
    run.claude.send("hello").unwrap();
    run.turn();
}

#[test]
fn a_number_that_is_none_is_left_out_and_the_others_stay() {
    let run = Run::new(&[]);
    let of = |limits: Value| json!({ "rate_limits_available": true, "rate_limits": limits });
    for five in [json!(null), json!("21"), json!(-1), json!(100.5), json!({}), json!(1e300)] {
        let limits = json!({ "five_hour": { "utilization": five, "resets_at": "soon" },
            "seven_day": { "utilization": 100, "resets_at": "soon" } });
        let usage = asks(&run, 1, &of(limits)).unwrap();
        assert_eq!(rows(&usage), [("week", 100.0, None)], "{five}");
    }
    for empty in
        [json!(null), json!({}), json!([]), json!({ "five_hour": null, "model_scoped": {} })]
    {
        let usage = asks(&run, 1, &of(empty)).unwrap();
        assert!(usage.has_limits && usage.limits.is_empty());
    }
    let none = json!({ "rate_limits_available": false, "rate_limits": null });
    assert!(!asks(&run, 1, &none).unwrap().has_limits);
    let model = |name: &str| json!({ "display_name": name, "utilization": 2, "resets_at": null });
    let mut models: Vec<Value> = (0..40).map(|n| model(&format!("Model {n}"))).collect();
    models[0] = model("  ");
    let usage = asks(&run, 1, &of(json!({ "model_scoped": models }))).unwrap();
    assert_eq!(usage.limits.len(), 8);
    assert!(usage.limits[0].of == Of::Model("Model 1".into()));
}

#[test]
fn an_answer_that_comes_late_or_never_holds_nothing_up() {
    let run = Run::new(&[]);
    told(&run, "mute");
    run.claude.ask_usage(1).unwrap();
    run.claude.send("hello").unwrap();
    let (events, _) = run.turn();
    assert!(!events.iter().any(|e| matches!(e, Event::UsageAnswered(..))));
    assert!(asks(&run, 2, &whole()).is_some());
}

#[test]
fn it_cannot_be_asked_after_the_end() {
    let run = Run::new(&[]);
    run.claude.close(std::time::Duration::from_secs(5));
    run.until(|e| matches!(e, Event::Ended(_)));
    assert!(matches!(run.claude.ask_usage(1), Err(Error::Ended)));
}
