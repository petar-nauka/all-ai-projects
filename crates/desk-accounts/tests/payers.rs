mod common;
use std::collections::HashSet;

use common::*;
use desk_accounts::*;

fn with_variables(client: Client, now: &Now, variables: &[&str]) -> Answer {
    let first = confirmed(now.clone());
    check(&Question { client, confirmed: Some(&first), now, variables, session: Session::New })
}

fn names(answer: &Answer) -> Vec<&str> {
    answer.payers.iter().map(|payer| payer.name).collect()
}

#[test]
fn a_key_among_the_names_holds_even_the_right_account() {
    let now = read_claude(CLAUDE_AI);
    let answer = with_variables(Client::ClaudeCode, &now, &["PATH", "ANTHROPIC_API_KEY"]);
    assert_eq!(answer.finding, Finding::Same { plan_changed: false });
    assert_eq!((answer.verdict(), answer.code()), (Verdict::Hold, "payer"));
    assert_eq!(names(&answer), ["ANTHROPIC_API_KEY"]);

    let now = read_codex(CHATGPT);
    let answer = with_variables(Client::Codex, &now, &["CODEX_API_KEY", "OPENAI_API_KEY"]);
    assert_eq!(answer.verdict(), Verdict::Hold);
    assert_eq!(names(&answer), ["CODEX_API_KEY", "OPENAI_API_KEY"]);
}

/// Windows does not tell upper from lower case in the names of variables.
#[test]
fn the_case_of_a_name_does_not_hide_it() {
    let now = read_claude(CLAUDE_AI);
    let answer = with_variables(Client::ClaudeCode, &now, &["Anthropic_Api_Key"]);
    assert_eq!(names(&answer), ["ANTHROPIC_API_KEY"]);
}

#[test]
fn every_name_of_the_list_holds_its_client() {
    for payer in PAYERS {
        let now = match payer.client {
            Client::ClaudeCode => read_claude(CLAUDE_AI),
            Client::Codex => read_codex(CHATGPT),
        };
        let answer = with_variables(payer.client, &now, &[payer.name]);
        assert_eq!(answer.verdict(), Verdict::Hold, "{}", payer.name);
        assert_eq!(answer.payers, [payer]);
    }
}

#[test]
fn ordinary_names_and_the_folder_of_the_account_do_not_hold() {
    let ordinary = ["PATH", "USERPROFILE", "ANTHROPIC_API_KEY_OLD", "MY_ANTHROPIC_API_KEY", ""];
    let both: Vec<&str> = ordinary.iter().chain(EXPECTED).copied().collect();
    let answer = with_variables(Client::ClaudeCode, &read_claude(CLAUDE_AI), &both);
    assert_eq!(answer.verdict(), Verdict::GoOn);
    let answer = with_variables(Client::Codex, &read_codex(CHATGPT), &both);
    assert_eq!(answer.verdict(), Verdict::GoOn);
    // A key of Claude Code pays nothing in Codex.
    let answer = with_variables(Client::Codex, &read_codex(CHATGPT), &["ANTHROPIC_API_KEY"]);
    assert_eq!(answer.verdict(), Verdict::GoOn);
}

/// The client says that it uses the key although the caller named no variable.
#[test]
fn the_key_is_named_from_the_answer_too() {
    let answer = claude(CLAUDE_AI, CLAUDE_KEY);
    assert_eq!(names(&answer), ["ANTHROPIC_API_KEY"]);
    assert_eq!(answer.finding, Finding::Other(vec![Difference::Way,]));
    // Named by both, it is said once.
    let now = read_claude(CLAUDE_KEY);
    let answer = with_variables(Client::ClaudeCode, &now, &["ANTHROPIC_API_KEY"]);
    assert_eq!(names(&answer), ["ANTHROPIC_API_KEY"]);
}

#[test]
fn a_variable_is_named_also_when_nobody_is_logged_in() {
    let answer = check(&Question {
        client: Client::Codex,
        confirmed: None,
        now: &Now::LoggedOut,
        variables: &["CODEX_ACCESS_TOKEN"],
        session: Session::New,
    });
    assert_eq!((answer.finding.clone(), answer.code()), (Finding::LoggedOut, "payer"));
}

#[test]
fn each_name_is_once_and_has_its_source_and_date() {
    let mut seen = HashSet::new();
    for payer in PAYERS {
        assert!(seen.insert((payer.client, payer.name)), "{} is twice", payer.name);
        assert!(!EXPECTED.contains(&payer.name));
        assert_eq!(payer.name, payer.name.to_ascii_uppercase());
        let date = match payer.source {
            Source::Page { url, date } => {
                assert!(url.starts_with("https://"));
                date
            }
            Source::Program { version, date } => {
                assert!(version.starts_with("Claude Code ") || version.starts_with("Codex "));
                date
            }
        };
        assert_eq!(date.len(), 10);
    }
}
