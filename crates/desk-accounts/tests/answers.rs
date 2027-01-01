mod common;
use common::*;
use desk_accounts::*;

const SAME: Finding = Finding::Same { plan_changed: false };

fn other(what: &[Difference]) -> Finding {
    Finding::Other(what.to_vec())
}

fn not_shown(what: Difference) -> Finding {
    Finding::NotEnough(vec![Gap::NotShown(what)])
}

#[test]
fn the_same_account_goes_on() {
    for answer in [claude(CLAUDE_AI, CLAUDE_AI), claude(CONSOLE, CONSOLE), codex(CHATGPT, CHATGPT)]
    {
        assert_eq!(answer.finding, SAME);
        assert_eq!((answer.verdict(), answer.code()), (Verdict::GoOn, "same"));
        assert!(!answer.new_session && answer.payers.is_empty() && answer.unknown.is_empty());
    }
}

#[test]
fn the_same_email_in_another_case_is_the_same() {
    let now = with(CLAUDE_AI, "ana@example.com", " Ana@Example.COM ");
    assert_eq!(claude(CLAUDE_AI, &now).finding, SAME);
    let now = with(CHATGPT, "boris@example.com", "BORIS@example.com");
    assert_eq!(codex(CHATGPT, &now).finding, SAME);
}

#[test]
fn another_email_is_held() {
    let answer = claude(CLAUDE_AI, &with(CLAUDE_AI, "ana@", "ina@"));
    assert_eq!(answer.finding, other(&[Difference::Person]));
    assert_eq!((answer.verdict(), answer.code()), (Verdict::Hold, "other"));
    // A new address of the same person is held as well: the user decides, not the program.
    let answer = codex(CHATGPT, &with(CHATGPT, "boris@", "b@"));
    assert_eq!(answer.finding, other(&[Difference::Person]));
}

#[test]
fn another_person_behind_the_same_email_is_held() {
    let answer = codex(CHATGPT, &with(CHATGPT, "user-example-1", "user-example-2"));
    assert_eq!(answer.finding, other(&[Difference::Person]));
}

#[test]
fn another_organisation_is_held_and_a_new_name_is_not() {
    let answer = claude(CLAUDE_AI, &with(CLAUDE_AI, "11111111-aaaa", "22222222-aaaa"));
    assert_eq!(answer.finding, other(&[Difference::Organisation]));
    assert_eq!(answer.verdict(), Verdict::Hold);
    let answer = codex(CHATGPT, &with(CHATGPT, "workspace-example-1", "workspace-example-2"));
    assert_eq!(answer.finding, other(&[Difference::Organisation]));

    assert_eq!(claude(CLAUDE_AI, &with(CLAUDE_AI, "Example Lab", "New Name")).finding, SAME);
    assert_eq!(codex(CHATGPT, &with(CHATGPT, "Example Studio", "New Name")).finding, SAME);
}

/// The stable description of Codex has no identifier of the workspace, only its name.
#[test]
fn the_name_of_the_workspace_decides_when_there_was_no_identifier() {
    let named = r#"{"account":{"type":"chatgpt","email":"boris@example.com","planType":"business","workspaceName":"Example Studio"},"requiresOpenaiAuth":true}"#;
    assert_eq!(codex(named, named).finding, SAME);
    let moved = with(named, "Example Studio", "Личен");
    assert_eq!(codex(named, &moved).finding, other(&[Difference::Organisation]));
    // An identifier that appears later changes nothing; one that disappears is asked about.
    assert_eq!(codex(named, CHATGPT).finding, SAME);
    assert_eq!(codex(CHATGPT, named).finding, not_shown(Difference::Organisation));
    assert_eq!(codex(CHATGPT, &moved).finding, other(&[Difference::Organisation]));
}

#[test]
fn a_missing_field_leads_to_the_user() {
    let nameless = r#"{"account":{"type":"chatgpt","email":"boris@example.com","planType":"plus","workspaceName":null},"requiresOpenaiAuth":true,"workspaceRouting":null}"#;
    let answer = codex(nameless, nameless);
    assert_eq!(answer.finding, not_shown(Difference::Organisation));
    assert_eq!((answer.verdict(), answer.code()), (Verdict::Ask, "not-enough"));

    let nobody = with(CLAUDE_AI, r#""ana@example.com""#, "null");
    assert_eq!(claude(CLAUDE_AI, &nobody).finding, not_shown(Difference::Person));
    assert_eq!(claude(&nobody, &nobody).finding, not_shown(Difference::Person));
    let empty = with(CLAUDE_AI, "ana@example.com", "  ");
    assert_eq!(claude(&empty, &empty).finding, not_shown(Difference::Person));

    let bare = r#"{"loggedIn":true,"authMethod":"claude.ai"}"#;
    assert_eq!(
        claude(CLAUDE_AI, bare).finding,
        Finding::NotEnough(vec![
            Gap::NotShown(Difference::Person),
            Gap::NotShown(Difference::Organisation),
            Gap::Plan
        ])
    );
}

/// ChatGPT accounts without an email exist; the identifier of the person is enough then.
#[test]
fn the_identifier_of_the_person_is_enough_without_an_email() {
    let text = with(CHATGPT, r#""boris@example.com""#, "null");
    assert_eq!(codex(&text, &text).finding, SAME);
}

#[test]
fn a_changed_plan_is_told_and_a_missing_one_is_asked_about() {
    let answer = claude(CLAUDE_AI, &with(CLAUDE_AI, "team", "max"));
    assert_eq!(answer.finding, Finding::Same { plan_changed: true });
    assert_eq!((answer.verdict(), answer.code()), (Verdict::GoOn, "same-new-plan"));

    let now = with(CLAUDE_AI, r#""team""#, "null");
    assert_eq!(claude(CLAUDE_AI, &now).finding, Finding::NotEnough(vec![Gap::Plan]));
    let now = with(CHATGPT, "business", "unknown");
    assert_eq!(codex(CHATGPT, &now).finding, Finding::NotEnough(vec![Gap::Plan]));
}

#[test]
fn another_way_of_login_is_held() {
    let answer = claude(CLAUDE_AI, CONSOLE);
    assert_eq!(answer.finding, other(&[Difference::Way]));
    assert_eq!(answer.verdict(), Verdict::Hold);
    assert_eq!(claude(CONSOLE, CLAUDE_AI).finding, other(&[Difference::Way]));
    assert_eq!(codex(CHATGPT, CODEX_KEY).finding, other(&[Difference::Way]));
    let cloud = with(CLAUDE_AI, "firstParty", "bedrock");
    assert_eq!(claude(CLAUDE_AI, &cloud).finding, other(&[Difference::Way]));
    let helper = with(CLAUDE_AI, "claude.ai", "api_key_helper");
    assert_eq!(claude(CLAUDE_AI, &helper).finding, other(&[Difference::Way]));
}

#[test]
fn a_way_that_is_not_known_is_asked_about() {
    let now = with(CLAUDE_AI, "claude.ai", "something new");
    assert_eq!(claude(CLAUDE_AI, &now).finding, not_shown(Difference::Way));
    assert_eq!(claude(&now, CLAUDE_AI).finding, not_shown(Difference::Way));
    assert_eq!(claude(&now, &now).finding, not_shown(Difference::Way));
}

/// Behind a key, a token or a provider nobody is named, so it is never "the same".
#[test]
fn a_key_is_never_recognised() {
    let answer = codex(CODEX_KEY, CODEX_KEY);
    assert_eq!(answer.verdict(), Verdict::Ask);
    assert!(matches!(answer.finding, Finding::NotEnough(_)));
    for way in ["api_key", "api_key_helper", "oauth_token", "third_party"] {
        let text = with(CLAUDE_AI, "claude.ai", way);
        assert_eq!(claude(&text, &text).finding, not_shown(Difference::Way), "{way}");
    }
}

#[test]
fn the_first_time_the_user_confirms() {
    for (client, now) in [
        (Client::ClaudeCode, read_claude(CLAUDE_AI)),
        (Client::ClaudeCode, read_claude(CONSOLE)),
        (Client::Codex, read_codex(CHATGPT)),
        (Client::Codex, read_codex(CODEX_KEY)),
    ] {
        let answer = ask(client, None, &now);
        assert_eq!(answer.finding, Finding::NeverConfirmed);
        assert_eq!((answer.verdict(), answer.code()), (Verdict::Ask, "never-confirmed"));
    }
}

#[test]
fn logged_out_and_refused_are_held_also_the_first_time() {
    let first = confirmed(read_codex(CHATGPT));
    for first in [None, Some(&first)] {
        let answer = ask(Client::Codex, first, &read_codex(CODEX_OUT));
        assert_eq!(answer.finding, Finding::LoggedOut);
        assert_eq!((answer.verdict(), answer.code()), (Verdict::Hold, "logged-out"));
        let answer = ask(Client::Codex, first, &Now::Refused);
        assert_eq!(answer.finding, Finding::Refused);
        assert_eq!((answer.verdict(), answer.code()), (Verdict::Hold, "refused"));
    }
}

#[test]
fn an_answer_that_was_not_read_is_asked_about() {
    let first = confirmed(read_claude(CLAUDE_AI));
    for (text, gap) in [("", Gap::Empty), ("{", Gap::Damaged), ("{}", Gap::Field("loggedIn"))] {
        let answer = ask(Client::ClaudeCode, Some(&first), &read_claude(text));
        assert_eq!(answer.finding, Finding::NotEnough(vec![gap]));
        assert_eq!(answer.verdict(), Verdict::Ask);
    }
}

#[test]
fn the_answer_of_the_other_client_is_held() {
    let first = confirmed(read_claude(CLAUDE_AI));
    let answer = ask(Client::ClaudeCode, Some(&first), &read_codex(CHATGPT));
    assert_eq!(answer.finding, other(&[Difference::Client]));
    let answer = ask(Client::Codex, Some(&first), &read_codex(CHATGPT));
    assert_eq!(answer.finding, other(&[Difference::Client]));
    // Also the first time: the user must not confirm the login of the other client.
    let answer = ask(Client::ClaudeCode, None, &read_codex(CHATGPT));
    assert_eq!(answer.finding, other(&[Difference::Client]));
    assert_eq!(answer.verdict(), Verdict::Hold);
}

#[test]
fn an_unknown_field_decides_nothing_and_is_told() {
    let now = with(CLAUDE_AI, r#""loggedIn""#, r#""loginExpiresAt": null, "loggedIn""#);
    let answer = claude(CLAUDE_AI, &now);
    assert_eq!(answer.finding, SAME);
    assert_eq!(answer.unknown, ["loginExpiresAt"]);
}

fn open(profile: Option<&Confirmed>, first: Option<&Confirmed>, now: &Now) -> Answer {
    check(&Question {
        client: Client::ClaudeCode,
        confirmed: profile,
        now,
        variables: &[],
        session: Session::Open(first),
    })
}

#[test]
fn an_open_session_keeps_its_first_account() {
    let ana = confirmed(read_claude(CLAUDE_AI));
    let other_text = with(CLAUDE_AI, "ana@", "ina@");
    let ina = confirmed(read_claude(&other_text));
    let now_ana = read_claude(CLAUDE_AI);
    let now_ina = read_claude(&other_text);

    let answer = open(Some(&ana), Some(&ana), &now_ana);
    assert_eq!((answer.verdict(), answer.new_session), (Verdict::GoOn, false));

    // Another login, and even one that the user has confirmed meanwhile for the account.
    for profile in [&ana, &ina] {
        let answer = open(Some(profile), Some(&ana), &now_ina);
        assert_eq!(answer.finding, other(&[Difference::Person]));
        assert_eq!((answer.verdict(), answer.code()), (Verdict::Hold, "new-session"));
        assert!(answer.new_session);
    }

    // The first account is back, but the account of Project Desk is confirmed as another.
    let answer = open(Some(&ina), Some(&ana), &now_ana);
    assert_eq!((answer.verdict(), answer.code()), (Verdict::Hold, "other"));
    assert!(!answer.new_session);
}

#[test]
fn an_open_session_without_a_record_or_a_login() {
    let ana = confirmed(read_claude(CLAUDE_AI));
    let now = read_claude(CLAUDE_AI);
    let answer = open(Some(&ana), None, &now);
    assert_eq!(answer.finding, Finding::NotEnough(vec![Gap::FirstAccount]));
    assert_eq!(answer.verdict(), Verdict::Ask);

    assert_eq!(open(None, Some(&ana), &now).finding, Finding::NeverConfirmed);

    let answer = open(Some(&ana), Some(&ana), &read_claude(CLAUDE_OUT));
    assert_eq!((answer.verdict(), answer.code()), (Verdict::Hold, "logged-out"));
    assert!(!answer.new_session);

    let nobody = read_claude(&with(CLAUDE_AI, r#""ana@example.com""#, "null"));
    assert_eq!(open(Some(&ana), Some(&ana), &nobody).verdict(), Verdict::Ask);
}
