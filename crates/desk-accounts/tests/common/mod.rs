//! Answers written from the kept description of Codex 0.180.0 and from the pages and the
//! program of Claude Code 2.1.280. The names are made up. None came from a real login.
#![allow(dead_code)]

use desk_accounts::*;

pub const AT: i64 = 1_798_329_600_000;

pub const CLAUDE_AI: &str = r#"{
  "loggedIn": true,
  "authMethod": "claude.ai",
  "apiProvider": "firstParty",
  "analyticsDisabled": false,
  "projectsDirectory": "C:\\Desk\\accounts\\claude-work\\projects",
  "configDirectory": "C:\\Desk\\accounts\\claude-work",
  "email": "ana@example.com",
  "orgId": "11111111-aaaa-4aaa-8aaa-111111111111",
  "orgName": "Example Lab",
  "subscriptionType": "team"
}"#;

pub const CONSOLE: &str = r#"{
  "loggedIn": true,
  "authMethod": "claude.ai",
  "apiProvider": "firstParty",
  "analyticsDisabled": false,
  "projectsDirectory": "C:\\Desk\\accounts\\claude-work\\projects",
  "configDirectory": "C:\\Desk\\accounts\\claude-work",
  "apiKeySource": "/login managed key",
  "email": "ana@example.com",
  "orgId": "11111111-aaaa-4aaa-8aaa-111111111111",
  "orgName": "Example Lab",
  "subscriptionType": null
}"#;

pub const CLAUDE_KEY: &str = r#"{
  "loggedIn": true,
  "authMethod": "api_key",
  "apiProvider": "firstParty",
  "analyticsDisabled": false,
  "projectsDirectory": "C:\\Desk\\accounts\\claude-work\\projects",
  "configDirectory": "C:\\Desk\\accounts\\claude-work",
  "apiKeySource": "ANTHROPIC_API_KEY"
}"#;

pub const CLAUDE_OUT: &str = r#"{
  "loggedIn": false,
  "authMethod": "none",
  "apiProvider": "firstParty",
  "analyticsDisabled": false,
  "projectsDirectory": "C:\\Desk\\accounts\\claude-work\\projects",
  "configDirectory": "C:\\Desk\\accounts\\claude-work"
}"#;

pub const CHATGPT: &str = r#"{
  "account": {
    "type": "chatgpt",
    "email": "boris@example.com",
    "planType": "business",
    "workspaceName": "Example Studio"
  },
  "requiresOpenaiAuth": true,
  "userId": "user-example-1",
  "workspaceRouting": {
    "accountRoutingOverride": "NO_CONSTRAINT",
    "backendOrigin": "https://example.com",
    "chatgptAccountId": "workspace-example-1"
  }
}"#;

pub const CODEX_KEY: &str =
    r#"{"account":{"type":"apiKey"},"requiresOpenaiAuth":true,"userId":null}"#;
/// This one the real Codex 0.180.0 gave without a login, in the task of the Codex client.
pub const CODEX_OUT: &str = r#"{"account":null,"requiresOpenaiAuth":true}"#;

pub fn login(now: Now) -> Login {
    match now {
        Now::Login(login) => login,
        other => panic!("not a login: {other:?}"),
    }
}

pub fn confirmed(now: Now) -> Confirmed {
    Confirmed::new(&now, AT).expect("a login")
}

/// Asks about a new session, without variables.
pub fn ask(client: Client, first: Option<&Confirmed>, now: &Now) -> Answer {
    check(&Question {
        client,
        confirmed: first,
        now,
        variables: &["PATH", "CLAUDE_CONFIG_DIR", "ANTHROPIC_CONFIG_DIR", "CODEX_HOME"],
        session: Session::New,
    })
}

/// Confirms the first text, then asks about the second.
pub fn claude(first: &str, now: &str) -> Answer {
    ask(Client::ClaudeCode, Some(&confirmed(read_claude(first))), &read_claude(now))
}

pub fn codex(first: &str, now: &str) -> Answer {
    ask(Client::Codex, Some(&confirmed(read_codex(first))), &read_codex(now))
}

/// Changes one place in an answer; the place must be there exactly once.
pub fn with(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}
