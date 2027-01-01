mod common;
use common::*;
use desk_accounts::*;

const PERSONAL: [&str; 10] = [
    "ana",
    "boris",
    "example.com",
    "Example",
    "11111111",
    "user-example",
    "workspace-example",
    "accounts",
    "team",
    "business",
];

fn holds_nothing_personal(text: &str) {
    for word in PERSONAL {
        assert!(!text.contains(word), "{word} in {text}");
    }
}

#[test]
fn a_log_holds_no_email_no_organisation_and_no_name() {
    for now in [read_claude(CLAUDE_AI), read_claude(CONSOLE), read_codex(CHATGPT)] {
        holds_nothing_personal(&format!("{now:?} {now:#?}"));
        holds_nothing_personal(&format!("{:?}", confirmed(now)));
    }
    let answer = claude(CLAUDE_AI, &with(CLAUDE_AI, "ana@", "ina@"));
    holds_nothing_personal(&format!("{answer:?} {}", answer.code()));
    let answer = codex(CHATGPT, &with(CHATGPT, "workspace-example-1", "w"));
    holds_nothing_personal(&format!("{answer:?}"));
}

#[test]
fn an_error_does_not_quote_the_answer() {
    for text in ["ana@example.com", r#"{"loggedIn": true, "email": ana@example.com}"#] {
        holds_nothing_personal(&format!("{:?}", read_claude(text)));
    }
    let bad = Confirmed::from_text(r#"{"ana@example.com":1}"#).unwrap_err();
    holds_nothing_personal(&format!("{bad} {bad:?}"));
}

#[test]
fn the_screen_shows_the_whole_and_no_hidden_sign() {
    let text = with(CLAUDE_AI, "ana@", "an\\u200ba\\u202e@");
    let shown = login(read_claude(&text)).shown();
    assert_eq!(shown.email.as_deref(), Some("an\u{25a1}a\u{25a1}@example.com"));
    // It is another account, although it could look the same.
    assert_eq!(claude(CLAUDE_AI, &text).verdict(), Verdict::Hold);
}

#[test]
fn the_record_comes_back_from_one_line_of_text() {
    for now in [read_claude(CLAUDE_AI), read_claude(CONSOLE), read_codex(CHATGPT)] {
        let record = confirmed(now);
        let text = record.to_text();
        assert!(!text.contains('\n'));
        let back = Confirmed::from_text(&text).unwrap();
        assert_eq!(back, record);
        assert_eq!(back.at(), AT);
    }
    // A name with quotes and with Cyrillic letters.
    let text = with(CLAUDE_AI, "Example Lab", "Лаборатория \\\"Пример\\\"");
    let record = confirmed(read_claude(&text));
    let back = Confirmed::from_text(&record.to_text()).unwrap();
    assert_eq!(back.login().shown().organisation.as_deref(), Some("Лаборатория \"Пример\""));
}

#[test]
fn a_record_that_cannot_be_read_is_no_record() {
    let good = confirmed(read_claude(CLAUDE_AI)).to_text();
    let large = with(&good, "Example Lab", &"x".repeat(16 * 1024));
    for bad in [
        "",
        "Служебен",
        "ana@example.com",
        "{}",
        &with(&good, r#""version":1"#, r#""version":2"#),
        &with(&good, r#""version":1"#, r#""version":1,"new":1"#),
        &with(&good, r#""way":"subscription""#, r#""way":"trusted""#),
        &good[..good.len() - 1],
        &large,
    ] {
        assert_eq!(Confirmed::from_text(bad), Err(BadRecord));
    }
}

#[test]
fn only_a_login_can_be_confirmed() {
    for now in [Now::LoggedOut, Now::Refused, read_claude(""), read_codex(CODEX_OUT)] {
        assert!(Confirmed::new(&now, AT).is_none(), "{now:?}");
    }
}

/// "The library has no code that opens a file", starts a program or uses the network.
#[test]
fn the_library_has_no_way_out() {
    let sources = [
        include_str!("../src/lib.rs"),
        include_str!("../src/login.rs"),
        include_str!("../src/read.rs"),
        include_str!("../src/check.rs"),
        include_str!("../src/variables.rs"),
    ];
    assert_eq!(std::fs::read_dir("src").unwrap().count(), sources.len());
    for source in sources {
        for way_out in ["std::fs", "std::process", "std::net", "std::env", "std::io", "unsafe"] {
            assert!(!source.contains(way_out), "{way_out}");
        }
        for line in source.lines().filter(|line| line.trim_start().starts_with("use std::")) {
            assert_eq!(line, "use std::fmt;");
        }
    }
}

/// Each answer has its words for the window in the README.
#[test]
fn the_readme_has_words_for_each_answer() {
    let readme = include_str!("../README.md");
    let check = include_str!("../src/check.rs");
    let (_, codes) = check.split_once("pub fn code(").unwrap();
    let (codes, _) = codes.split_once("\n    }\n").unwrap();
    let codes: Vec<&str> = codes.split('"').skip(1).step_by(2).collect();
    assert_eq!(codes.len(), 9);
    for code in codes {
        assert_eq!(readme.matches(&format!("| `{code}` |")).count(), 1, "{code}");
    }
}
