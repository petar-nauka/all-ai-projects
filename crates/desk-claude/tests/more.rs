//! What a conversation needs beyond a text: pictures, a model, the limit, going on. With the
//! stand-in, as in `talk.rs`: nothing here says how a real Claude Code behaves.

mod common;

use common::{NUMBER, PATIENCE, Run, a_folder, a_start, text_of};
use desk_claude::{
    About, Block, Choice, Claude, Command, Conversation, Decision, Error, Event, Limit, Mode,
    Picture, commands_of,
};
use serde_json::{Value, json};
use std::path::Path;

const OTHER: &str = "11111111-2222-4333-8444-555555555555";
const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::new();
    for three in bytes.chunks(3) {
        let n = (0..3).fold(0, |n, i| n << 8 | u32::from(*three.get(i).unwrap_or(&0)));
        for i in 0..4 {
            out.push(if i <= three.len() {
                char::from(LETTERS[(n >> (18 - 6 * i)) as usize & 63])
            } else {
                '='
            });
        }
    }
    out
}

fn png(wide: u32, high: u32) -> Vec<u8> {
    let mut all = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    all.extend(wide.to_be_bytes());
    all.extend(high.to_be_bytes());
    all.extend(b"\x08\x06\0\0\0and the rest");
    all
}

fn gif(wide: u16, high: u16) -> Vec<u8> {
    [b"GIF89a".as_slice(), &wide.to_le_bytes(), &high.to_le_bytes(), b"rest"].concat()
}

/// With a part before the size, as a camera writes one.
fn jpeg(wide: u16, high: u16) -> Vec<u8> {
    let mut all = b"\xff\xd8\xff\xe1\0\x08Exif\0\0\xff\xc0\0\x11\x08".to_vec();
    all.extend(high.to_be_bytes());
    all.extend(wide.to_be_bytes());
    all.extend([3; 12]);
    all
}

fn webp(wide: u32, high: u32) -> Vec<u8> {
    let mut all = b"RIFF\x20\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0".to_vec();
    all.extend(&(wide - 1).to_le_bytes()[..3]);
    all.extend(&(high - 1).to_le_bytes()[..3]);
    all
}

fn picture(kind: &str, bytes: &[u8]) -> Result<Picture, Error> {
    Picture::new(kind, &base64(bytes))
}

fn started(home: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(home.join("started.json")).unwrap();
    let started: Value = serde_json::from_str(&text).unwrap();
    serde_json::from_value(started["arguments"].clone()).unwrap()
}

fn choice(model: &str, effort: &str) -> Choice {
    let some = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    Choice { model: some(model), effort: some(effort), mode: Mode::Asks }
}

/// The stand-in with these modes, for this conversation and choice.
fn run(modes: &[&str], conversation: Conversation, choice: &Choice) -> Run {
    let home = a_folder();
    let mut start = a_start(modes, home.path());
    start.conversation = conversation;
    let (claude, events) = Claude::start_with(&start, choice).unwrap();
    Run { claude, events, home }
}

// Pictures.

#[test]
fn a_message_of_parts_has_the_form_of_the_page() {
    let run = Run::new(&[]);
    let pictures = [
        picture("image/png", &png(3, 2)).unwrap(),
        picture("image/jpeg", &jpeg(640, 480)).unwrap(),
    ];
    run.claude.send_parts("Какво е това?", &pictures, Some(OTHER)).unwrap();
    let (_, end) = run.turn();
    assert!(!end.is_error);
    assert_eq!(
        run.sent()[1],
        json!({ "type": "user", "message": { "role": "user", "content": [
            { "type": "text", "text": "Какво е това?" },
            { "type": "image", "source": { "type": "base64", "media_type": "image/png",
                "data": base64(&png(3, 2)) } },
            { "type": "image", "source": { "type": "base64", "media_type": "image/jpeg",
                "data": base64(&jpeg(640, 480)) } },
        ] }, "parent_tool_use_id": null, "session_id": "", "uuid": OTHER })
    );
    // The stand-in saw both.
    let words = end.text.unwrap();
    assert!(words.contains("Какво е това?") && words.contains("image/png"), "{words}");
    assert!(words.contains("image/jpeg"), "{words}");
}

#[test]
fn a_message_without_a_picture_stays_as_it_was() {
    let run = Run::new(&[]);
    run.claude.send_parts("hello", &[], None).unwrap();
    run.turn();
    assert_eq!(
        run.sent()[1],
        json!({ "type": "user", "message": { "role": "user", "content": "hello" },
            "parent_tool_use_id": null, "session_id": "" })
    );
}

#[test]
fn a_picture_can_go_without_a_text_and_nothing_at_all_cannot() {
    let run = Run::new(&[]);
    assert_eq!(run.claude.send_parts(" ", &[], None), Err(Error::NoWords));
    run.claude.send_parts(" ", &[picture("image/gif", &gif(9, 9)).unwrap()], None).unwrap();
    run.turn();
    let sent = run.sent();
    assert_eq!(sent.len(), 2);
    let content = sent[1]["message"]["content"].as_array().unwrap();
    assert_eq!(content.len(), 1);
    assert_eq!(content[0]["type"], "image");
}

#[test]
fn the_number_of_a_message_is_a_uuid_or_nothing_goes() {
    let run = Run::new(&[]);
    assert_eq!(run.claude.send_parts("hello", &[], Some("seven")), Err(Error::NotANumber));
    run.claude.send("hello").unwrap();
    run.turn();
    assert_eq!(run.sent().len(), 2);
}

#[test]
fn only_the_four_kinds_of_the_page_are_taken_and_only_by_what_is_in_them() {
    for (kind, bytes) in [
        ("image/png", png(1, 1)),
        ("image/jpeg", jpeg(1, 1)),
        ("image/gif", gif(1, 1)),
        ("image/webp", webp(1, 1)),
    ] {
        assert!(picture(kind, &bytes).is_ok(), "{kind}");
        let other = if kind == "image/png" { "image/gif" } else { "image/png" };
        assert_eq!(picture(other, &bytes).err(), Some(Error::PictureKind), "{kind} as {other}");
    }
    assert_eq!(picture("image/bmp", b"BM....").err(), Some(Error::PictureKind));
    assert_eq!(picture("image/svg+xml", b"<svg/>").err(), Some(Error::PictureKind));
    assert_eq!(picture("image/png", b"").err(), Some(Error::PictureKind));
}

#[test]
fn what_is_no_whole_picture_is_refused() {
    for text in ["not base64!", "iVBORw0KGgo", "=AAA", "AA=A"] {
        assert_eq!(Picture::new("image/png", text).err(), Some(Error::PictureBroken), "{text}");
    }
    // The beginning is right and the size is missing.
    assert_eq!(picture("image/png", b"\x89PNG\r\n\x1a\n").err(), Some(Error::PictureBroken));
    assert_eq!(
        picture("image/jpeg", b"\xff\xd8\xff\xe1\xff\xffx").err(),
        Some(Error::PictureBroken)
    );
    assert_eq!(picture("image/png", &png(0, 5)).err(), Some(Error::PictureBroken));
}

#[test]
fn a_picture_longer_than_the_page_allows_is_refused() {
    assert!(picture("image/png", &png(8000, 8000)).is_ok());
    for bytes in [png(8001, 1), png(1, 8001)] {
        assert_eq!(picture("image/png", &bytes).err(), Some(Error::PictureTooLong));
    }
    assert_eq!(picture("image/jpeg", &jpeg(8001, 1)).err(), Some(Error::PictureTooLong));
    assert_eq!(picture("image/gif", &gif(1, 8001)).err(), Some(Error::PictureTooLong));
    assert_eq!(picture("image/webp", &webp(8001, 1)).err(), Some(Error::PictureTooLong));
}

#[test]
fn a_message_larger_than_a_request_may_be_is_not_sent() {
    let run = Run::new(&[]);
    let mut large = png(100, 100);
    large.resize(9 * 1024 * 1024, 7);
    let large = picture("image/png", &large).unwrap();
    let three = [large.clone(), large.clone(), large];
    assert_eq!(run.claude.send_parts("hello", &three, None), Err(Error::TooLarge));
    run.claude.send("hello").unwrap();
    run.turn();
    assert_eq!(run.sent().len(), 2);
}

#[test]
fn a_picture_shows_nothing_of_itself() {
    let picture = picture("image/png", &png(3, 2)).unwrap();
    assert_eq!(format!("{picture:?}"), "Picture { .. }");
    assert_eq!((picture.kind(), picture.size()), ("image/png", (3, 2)));
}

// The model and the effort.

#[test]
fn a_choice_goes_with_the_start() {
    for (choice, wanted) in [
        (choice("opus", "high"), vec!["--model", "opus", "--effort", "high"]),
        (choice("sonnet[1m]", ""), vec!["--model", "sonnet[1m]"]),
        (choice("", "max"), vec!["--effort", "max"]),
        (choice("", ""), vec![]),
    ] {
        let run = run(&["started"], Conversation::New(NUMBER.into()), &choice);
        run.claude.send("hello").unwrap();
        run.turn();
        let all = started(run.home.path());
        let after = all.iter().position(|a| a == NUMBER).unwrap() + 1;
        assert_eq!(all[after..], wanted);
    }
}

#[test]
fn a_name_that_could_be_an_option_starts_nothing() {
    let home = a_folder();
    let start = a_start(&["started"], home.path());
    for (model, effort) in
        [("--resume", ""), (" ", ""), ("a b", ""), ("a\nb", ""), ("", "-x"), ("", "two words")]
    {
        let error = Claude::start_with(&start, &choice(model, effort)).err();
        assert_eq!(error, Some(Error::NotAName), "{model:?} {effort:?}");
    }
    let long = "m".repeat(300);
    assert_eq!(Claude::start_with(&start, &choice(&long, "")).err(), Some(Error::NotAName));
    assert!(!home.path().join("started.json").exists());
}

#[test]
fn a_model_that_claude_code_refuses_at_the_start_is_an_error_of_the_turn() {
    let run = run(&[], Conversation::New(NUMBER.into()), &choice("claude-made-up", ""));
    run.claude.send("hello").unwrap();
    let (events, end) = run.turn();
    assert!(end.is_error);
    let error =
        events.iter().find_map(|e| if let Event::Message(m) = e { m.error.clone() } else { None });
    assert_eq!(error.as_deref(), Some("model_not_found"));
    assert!(end.text.unwrap().contains("claude-made-up"));
}

#[test]
fn a_model_changed_in_the_conversation_is_the_model_that_answers() {
    let run = run(&[], Conversation::New(NUMBER.into()), &choice("sonnet", ""));
    let model = |events: &[Event]| {
        let last = events
            .iter()
            .rev()
            .find_map(|e| if let Event::Message(m) = e { Some(m) } else { None });
        last.unwrap().line["message"]["model"].as_str().map(str::to_owned)
    };
    run.claude.send("hello").unwrap();
    assert_eq!(model(&run.turn().0).as_deref(), Some("sonnet"));
    run.claude.send("/model opus").unwrap();
    assert!(!run.turn().1.is_error);
    run.claude.send("hello").unwrap();
    assert_eq!(model(&run.turn().0).as_deref(), Some("opus"));
    // A name that does not exist changes nothing.
    run.claude.send("/model made-up").unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("Model 'made-up' not found"));
    run.claude.send("hello").unwrap();
    assert_eq!(model(&run.turn().0).as_deref(), Some("opus"));
}

// What it says of itself.

fn about(run: &Run) -> About {
    let events = run.until(|e| matches!(e, Event::Greeting(_)));
    let Some(Event::Greeting(answer)) = events.last() else { unreachable!() };
    About::read(answer).expect("nothing about itself")
}

#[test]
fn the_commands_and_the_models_are_read_and_the_account_is_left() {
    let run = Run::new(&["commands"]);
    let about = about(&run);
    let names: Vec<&str> = about.commands.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["compact", "context", "login", "model", "провери"]);
    assert!(
        about.commands[0]
            == Command {
                name: "compact".into(),
                description: "Clear history but keep a summary".into(),
                hint: "[instructions]".into(),
                aliases: vec![],
                builtin: true,
            }
    );
    assert_eq!(about.commands[1].aliases, ["ctx"]);
    assert!(!about.commands[4].builtin);
    assert_eq!(about.models[0].value, "opus");
    assert_eq!(about.models[0].name, "Opus");
    assert_eq!(about.models[0].efforts, ["low", "high"]);
    assert_eq!(about.models[0].resolved.as_deref(), Some("stand-in-opus"));
    let shown = format!("{about:?} {:?} {:?}", about.commands, about.models);
    assert!(!shown.contains("example.org") && !shown.contains("compact"), "{shown}");
}

#[test]
fn a_greeting_that_is_refused_says_nothing_about_itself() {
    let run = Run::new(&["refuses"]);
    let Event::Greeting(answer) = run.next() else { panic!("no greeting") };
    assert!(About::read(&answer).is_none());
}

#[test]
fn what_works_only_in_a_terminal_is_named_at_the_start() {
    let run = Run::new(&["commands"]);
    run.claude.send("hello").unwrap();
    let events = run.until(|e| matches!(e, Event::Started(_)));
    let Some(Event::Started(started)) = events.last() else { unreachable!() };
    assert_eq!(started.only_in_a_terminal(), ["login"]);
    let run = Run::with("hello");
    let events = run.until(|e| matches!(e, Event::Started(_)));
    let Some(Event::Started(started)) = events.last() else { unreachable!() };
    assert!(started.only_in_a_terminal().is_empty());
}

#[test]
fn a_changed_list_of_commands_is_the_whole_new_list() {
    let run = Run::with("commands-changed");
    let events = run.turn().0;
    let lists: Vec<Vec<Command>> = events
        .iter()
        .filter_map(|e| if let Event::Notice(n) = e { commands_of(n) } else { None })
        .collect();
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0].iter().map(|c| &*c.name).collect::<Vec<_>>(), ["compact", "нова"]);
}

// The limit.

fn limits(events: &[Event]) -> Vec<Limit> {
    events
        .iter()
        .filter_map(|e| if let Event::Notice(n) = e { Limit::read(n) } else { None })
        .collect()
}

#[test]
fn a_limit_that_comes_near_is_read_and_the_turn_ends_well() {
    let run = Run::with("limit-near");
    let (events, end) = run.turn();
    assert!(!end.is_error);
    let limits = limits(&events);
    assert_eq!(limits.len(), 1);
    assert_eq!(
        (&*limits[0].status, limits[0].kind.as_deref()),
        ("allowed_warning", Some("five_hour"))
    );
    assert_eq!(limits[0].used, Some(0.91));
    assert!(limits[0].resets_at.unwrap() > 1_700_000_000);
    assert!(!limits[0].needs_credits);
}

#[test]
fn a_limit_that_is_reached_ends_the_turn_with_an_error() {
    let run = Run::with("limit-hit");
    let (events, end) = run.turn();
    assert!(end.is_error);
    assert_eq!(limits(&events)[0].status, "rejected");
    let error =
        events.iter().find_map(|e| if let Event::Message(m) = e { m.error.clone() } else { None });
    assert_eq!(error.as_deref(), Some("rate_limit"));
}

fn said(lines: &str) -> Vec<Event> {
    let run = Run::new(&[]);
    std::fs::write(run.home.path().join("say.jsonl"), lines).unwrap();
    run.claude.send("say").unwrap();
    run.turn().0
}

#[test]
fn a_limit_of_another_form_is_not_made_up() {
    let events = said(&format!(
        "{}\n{}\n{}\n",
        json!({ "type": "rate_limit_event" }),
        json!({ "type": "rate_limit_event", "rate_limit_info": { "status": 5 } }),
        json!({ "type": "rate_limit_event", "rate_limit_info": { "status": "allowed",
            "utilization": "much", "errorCode": "credits_required" } }),
    ));
    let limits = limits(&events);
    assert_eq!(limits.len(), 1);
    assert_eq!((limits[0].used, limits[0].resets_at, &limits[0].kind), (None, None, &None));
    assert!(limits[0].needs_credits);
    assert_eq!(format!("{:?}", limits[0]), "Limit { .. }");
}

// Going on, and messages in the middle of a turn.

#[test]
fn a_conversation_that_claude_code_no_longer_has_ends_the_program_with_its_words() {
    let run = run(&["remembers"], Conversation::GoOn(NUMBER.into()), &Choice::default());
    let events = run.until(|e| matches!(e, Event::Ended(_)));
    let Some(Event::Ended(end)) = events.last() else { unreachable!() };
    assert_eq!(end.code, Some(1));
    assert!(end.lost_the_conversation());
    assert!(!run.home.path().join("nothing").exists());
}

#[test]
fn another_end_is_not_told_as_a_lost_conversation() {
    for text in ["crash", "cut"] {
        let events = Run::with(text).until(|e| matches!(e, Event::Ended(_)));
        let Some(Event::Ended(end)) = events.last() else { unreachable!() };
        assert!(!end.lost_the_conversation(), "{text}");
    }
}

#[test]
fn a_conversation_that_it_has_goes_on() {
    let home = a_folder();
    let mut start = a_start(&["remembers"], home.path());
    let (claude, events) = Claude::start(&start).unwrap();
    let run = Run { claude, events, home };
    run.claude.send("hello").unwrap();
    run.turn();
    run.claude.close(PATIENCE);
    run.until(|e| matches!(e, Event::Ended(_)));
    start.conversation = Conversation::GoOn(NUMBER.into());
    let (claude, events) = Claude::start(&start).unwrap();
    let run = Run { claude, events, home: run.home };
    run.claude.send("again").unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("You wrote: again"));
}

#[test]
fn a_message_in_the_middle_is_read_in_the_same_turn() {
    let run = Run::with("allow");
    let asked = run.permission();
    run.claude.send_parts("и това", &[], Some(OTHER)).unwrap();
    run.claude.answer(&asked.id, &Decision::Allow).unwrap();
    let (events, end) = run.turn();
    assert!(!end.is_error);
    assert!(text_of(&events).contains("и това"), "{}", text_of(&events));
    run.claude.send("hello").unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("You wrote: hello"));
}

#[test]
fn a_stop_leaves_what_was_sent_in_the_middle_for_the_next_turn() {
    let run = Run::with("long");
    run.until(|e| matches!(e, Event::TextPart(_)));
    run.claude.send_parts("след това", &[], Some(OTHER)).unwrap();
    run.claude.stop().unwrap();
    let (events, end) = run.turn();
    assert!(end.is_error);
    let answer =
        events.iter().find_map(|e| if let Event::StopAnswered(a) = e { Some(a) } else { None });
    assert_eq!(answer.unwrap().0, Ok(json!({ "still_queued": [OTHER] })));
    assert_eq!(run.turn().1.text.as_deref(), Some("You wrote: след това"));
}

#[test]
fn a_stop_of_everything_leaves_nothing_for_a_next_turn() {
    let run = Run::with("long");
    run.until(|e| matches!(e, Event::TextPart(_)));
    run.claude.send_parts("след това", &[], Some(OTHER)).unwrap();
    run.claude.stop_all().unwrap();
    let (events, _) = run.turn();
    let answer =
        events.iter().find_map(|e| if let Event::StopAnswered(a) = e { Some(a) } else { None });
    assert_eq!(answer.unwrap().0, Ok(json!({ "still_queued": [], "cancelled": [OTHER] })));
    let sent = run.sent();
    assert_eq!(
        sent.last().unwrap()["request"],
        json!({ "subtype": "interrupt", "cancel_queued": true })
    );
    run.claude.send("hello").unwrap();
    assert_eq!(run.turn().1.text.as_deref(), Some("You wrote: hello"));
}

#[test]
fn every_result_of_a_tool_has_the_name_of_its_own_tool() {
    let run = Run::new(&[]);
    let mut seen = vec![];
    for decision in [Decision::Allow, Decision::Refuse("не".into())] {
        run.claude.send("allow").unwrap();
        let asked = run.permission();
        run.claude.answer(&asked.id, &decision).unwrap();
        let result = run.turn().0.into_iter().find_map(|e| match e {
            Event::Message(m) => m.blocks.into_iter().find_map(|b| match b {
                Block::ToolResult { id, .. } => Some(id),
                _ => None,
            }),
            _ => None,
        });
        assert_eq!(result, asked.tool_use);
        seen.push(result);
    }
    assert_ne!(seen[0], seen[1]);
}
