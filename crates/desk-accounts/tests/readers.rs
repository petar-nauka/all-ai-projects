mod common;
use common::*;
use desk_accounts::*;

#[test]
fn claude_ai_shows_whose_account_it_is() {
    let login = login(read_claude(CLAUDE_AI));
    assert_eq!(login.way(), Way::Subscription);
    assert!(login.unknown().is_empty());
    let shown = login.shown();
    assert_eq!(shown.email.as_deref(), Some("ana@example.com"));
    assert_eq!(shown.organisation.as_deref(), Some("Example Lab"));
    assert_eq!(shown.plan.as_deref(), Some("team"));
}

#[test]
fn console_says_claude_ai_too_and_is_told_apart_by_its_key() {
    let login = login(read_claude(CONSOLE));
    assert_eq!(login.way(), Way::Console);
    assert_eq!(login.shown().email.as_deref(), Some("ana@example.com"));
}

#[test]
fn every_way_of_claude_code() {
    for (method, source, way) in [
        ("claude.ai", None, Way::Subscription),
        ("claude.ai", Some("none"), Way::Subscription),
        ("claude.ai", Some("/login managed key"), Way::Console),
        ("claude.ai", Some("ANTHROPIC_API_KEY"), Way::Key),
        ("claude.ai", Some("apiKeyHelper"), Way::KeyHelper),
        ("claude.ai", Some("something new"), Way::Unclear),
        ("api_key", Some("ANTHROPIC_API_KEY"), Way::Key),
        ("api_key_helper", None, Way::KeyHelper),
        ("oauth_token", None, Way::Token),
        ("oauth_token", Some("/login managed key"), Way::Token),
        ("third_party", None, Way::Provider),
        ("none", None, Way::Unclear),
        ("something new", None, Way::Unclear),
    ] {
        let source = source.map_or(String::new(), |s| format!(r#","apiKeySource":"{s}""#));
        let text = format!(r#"{{"loggedIn":true,"authMethod":"{method}"{source}}}"#);
        assert_eq!(login(read_claude(&text)).way(), way, "{text}");
    }
    assert_eq!(login(read_claude(r#"{"loggedIn":true}"#)).way(), Way::Unclear);
}

#[test]
fn a_cloud_or_a_gateway_is_never_the_subscription() {
    for provider in ["bedrock", "vertex", "foundry", "anthropicAws", "mantle", "gateway", "new"] {
        let text = with(CLAUDE_AI, "firstParty", provider);
        assert_eq!(login(read_claude(&text)).way(), Way::Provider, "{provider}");
    }
}

#[test]
fn logged_out_is_read_for_both() {
    assert_eq!(read_claude(CLAUDE_OUT), Now::LoggedOut);
    assert_eq!(read_codex(CODEX_OUT), Now::LoggedOut);
}

#[test]
fn chatgpt_shows_the_email_the_workspace_and_the_plan() {
    let login = login(read_codex(CHATGPT));
    assert_eq!((login.client(), login.way()), (Client::Codex, Way::Subscription));
    assert!(login.unknown().is_empty());
    let shown = login.shown();
    assert_eq!(shown.email.as_deref(), Some("boris@example.com"));
    assert_eq!(shown.organisation.as_deref(), Some("Example Studio"));
    assert_eq!(shown.plan.as_deref(), Some("business"));
}

#[test]
fn every_way_of_codex() {
    for (account, openai, way) in [
        (r#"{"type":"apiKey"}"#, true, Way::Key),
        (r#"{"type":"amazonBedrock","usesCodexManagedCredentials":true}"#, false, Way::Provider),
        (r#"{"type":"amazonBedrock","credentialSource":"awsManaged"}"#, true, Way::Provider),
        (r#"{"type":"gcp"}"#, true, Way::Provider),
        (r#"{"type":"something new"}"#, true, Way::Unclear),
        ("{}", true, Way::Unclear),
        // Another provider is active. The ChatGPT login beside it does not pay.
        ("null", false, Way::Provider),
        (r#"{"type":"chatgpt","email":"a@example.com","planType":"pro"}"#, false, Way::Provider),
    ] {
        let text = format!(r#"{{"account":{account},"requiresOpenaiAuth":{openai}}}"#);
        let login = login(read_codex(&text));
        assert_eq!(login.way(), way, "{text}");
        assert!(login.unknown().is_empty(), "{text}");
    }
}

#[test]
fn the_whole_message_of_codex_is_read_like_its_result() {
    let whole = format!(r#"{{"id":1,"result":{CHATGPT}}}"#);
    assert_eq!(read_codex(&whole), read_codex(CHATGPT));
    let refused = r#"{"id":1,"error":{"code":-32600,"message":"ana@example.com"}}"#;
    assert_eq!(read_codex(refused), Now::Unread(Gap::ClientError));
}

#[test]
fn an_unknown_field_is_kept_by_name_only() {
    let text = with(CLAUDE_AI, r#""loggedIn""#, r#""loginExpiresAt": "SECRET", "loggedIn""#);
    let now = login(read_claude(&text));
    assert_eq!(now.unknown(), ["loginExpiresAt"]);
    assert!(!format!("{now:?}").contains("SECRET"));

    let text = with(CHATGPT, r#""type""#, r#""newOne": {"token": "SECRET"}, "type""#);
    let text = with(&text, r#""userId""#, r#""newTwo": 5, "userId""#);
    let text = with(&text, r#""backendOrigin""#, r#""newThree": [], "backendOrigin""#);
    let now = login(read_codex(&text));
    assert_eq!(now.unknown(), ["newTwo", "account.newOne", "workspaceRouting.newThree"]);
    assert!(!format!("{now:?}").contains("SECRET"));
}

#[test]
fn a_field_name_that_could_hold_anything_is_not_kept() {
    let long = "x".repeat(41);
    let text = with(
        CLAUDE_AI,
        r#""loggedIn""#,
        &format!(r#""ana@example.com": 1, "{long}": 1, "loggedIn""#),
    );
    assert_eq!(login(read_claude(&text)).unknown(), ["?", "?"]);

    let many: String = (0..500).map(|n| format!(r#""f{n}": 1, "#)).collect();
    let text = with(CLAUDE_AI, r#""loggedIn""#, &format!(r#"{many}"loggedIn""#));
    assert_eq!(login(read_claude(&text)).unknown().len(), 20);
}

#[test]
fn a_damaged_answer_is_said_and_harms_nothing() {
    for read in [read_claude, read_codex] {
        for text in ["", " \r\n\t", "\u{feff}"] {
            assert_eq!(read(text), Now::Unread(Gap::Empty), "{text:?}");
        }
        for text in ["{", "null", "[]", "5", "Not logged in.", "{} {}", r#"{"loggedIn": tr"#] {
            assert_eq!(read(text), Now::Unread(Gap::Damaged), "{text:?}");
        }
        assert_eq!(read(&"[".repeat(50_000)), Now::Unread(Gap::Damaged));
        assert_eq!(read(&"{\"a\":".repeat(10_000)), Now::Unread(Gap::Damaged));
    }
    assert_eq!(read_codex(r#"{"id":1,"result":5}"#), Now::Unread(Gap::Damaged));
}

#[test]
fn every_beginning_of_an_answer_is_refused() {
    for (read, text) in [(read_claude as fn(&str) -> Now, CLAUDE_AI), (read_codex, CHATGPT)] {
        for end in 1..text.len() {
            assert_eq!(read(&text[..end]), Now::Unread(Gap::Damaged), "{end}");
        }
    }
}

#[test]
fn an_answer_of_one_megabyte_is_not_read() {
    let padding = format!(r#""padding": "{}", "loggedIn""#, "x".repeat(1024 * 1024));
    let large = with(CLAUDE_AI, r#""loggedIn""#, &padding);
    assert_eq!(read_claude(&large), Now::Unread(Gap::TooLarge));
    assert_eq!(read_codex(&large), Now::Unread(Gap::TooLarge));

    // Exactly at the limit it is still read.
    let full = format!("{CLAUDE_AI}{}", " ".repeat(LARGEST_ANSWER - CLAUDE_AI.len()));
    assert!(matches!(read_claude(&full), Now::Login(_)));
    assert_eq!(read_claude(&format!("{full} ")), Now::Unread(Gap::TooLarge));
}

#[test]
fn a_needed_field_that_is_missing_or_of_another_kind_is_named() {
    for (from, to, field) in [
        (r#""loggedIn": true,"#, "", "loggedIn"),
        (r#""loggedIn": true"#, r#""loggedIn": "true""#, "loggedIn"),
        (r#""claude.ai""#, "5", "authMethod"),
        (r#""firstParty""#, "[]", "apiProvider"),
        (r#""ana@example.com""#, "{}", "email"),
        (r#""Example Lab""#, "true", "orgName"),
        (r#""team""#, "1", "subscriptionType"),
    ] {
        assert_eq!(read_claude(&with(CLAUDE_AI, from, to)), Now::Unread(Gap::Field(field)));
    }
    let long = format!(r#""{}""#, "x".repeat(513));
    let text = with(CLAUDE_AI, r#""ana@example.com""#, &long);
    assert_eq!(read_claude(&text), Now::Unread(Gap::Field("email")));

    for (text, field) in [
        (r#"{"account":null}"#, "requiresOpenaiAuth"),
        (r#"{"requiresOpenaiAuth":true}"#, "account"),
        (r#"{"account":"ana","requiresOpenaiAuth":true}"#, "account"),
        (r#"{"account":{},"requiresOpenaiAuth":true,"workspaceRouting":1}"#, "workspaceRouting"),
        (r#"{"account":{},"requiresOpenaiAuth":true,"userId":1}"#, "userId"),
    ] {
        assert_eq!(read_codex(text), Now::Unread(Gap::Field(field)), "{text}");
    }
}
