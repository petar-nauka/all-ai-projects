//! The one place with the names of variables that make another account or a key pay.
//!
//! Only names are compared. The caller never gives a value.

use crate::Client;

/// What the variable brings into the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Key,
    Token,
    /// Another account, organisation or workspace.
    Account,
    /// A cloud or a gateway in place of the official service.
    Provider,
    /// Another address to which the requests go.
    Address,
}

/// Where the name was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Page {
        url: &'static str,
        date: &'static str,
    },
    /// Found in the installed program and on none of the pages read. What it does is
    /// judged by its name.
    Program {
        version: &'static str,
        date: &'static str,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Payer {
    pub name: &'static str,
    pub client: Client,
    pub what: What,
    pub source: Source,
}

const fn page(url: &'static str) -> Source {
    Source::Page { url, date: "2026-12-27" }
}

const CLAUDE_VARIABLES: Source = page("https://code.claude.com/docs/en/env-vars");
const CLAUDE_LOGIN: Source = page("https://code.claude.com/docs/en/authentication");
const CLAUDE_PROGRAM: Source =
    Source::Program { version: "Claude Code 2.1.280", date: "2026-12-27" };
const CODEX_VARIABLES: Source =
    page("https://learn.chatgpt.com/docs/config-file/environment-variables");
const CODEX_WITHOUT_WINDOW: Source = page("https://learn.chatgpt.com/docs/non-interactive-mode");
const CODEX_PROGRAM: Source = Source::Program { version: "Codex 0.180.0", date: "2026-12-27" };

const fn claude(name: &'static str, what: What, source: Source) -> Payer {
    Payer { name, client: Client::ClaudeCode, what, source }
}

const fn codex(name: &'static str, what: What, source: Source) -> Payer {
    Payer { name, client: Client::Codex, what, source }
}

#[rustfmt::skip]
pub const PAYERS: &[Payer] = &[
    claude("ANTHROPIC_API_KEY", What::Key, CLAUDE_VARIABLES),
    claude("ANTHROPIC_AUTH_TOKEN", What::Token, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_OAUTH_TOKEN", What::Token, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_OAUTH_REFRESH_TOKEN", What::Token, CLAUDE_VARIABLES),
    claude("ANTHROPIC_CUSTOM_HEADERS", What::Token, CLAUDE_VARIABLES),
    claude("ANTHROPIC_PROFILE", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_FEDERATION_RULE_ID", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_ORGANIZATION_ID", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_WORKSPACE_ID", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_IDENTITY_TOKEN_FILE", What::Token, CLAUDE_LOGIN),
    claude("ANTHROPIC_BASE_URL", What::Address, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_USE_BEDROCK", What::Provider, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_USE_MANTLE", What::Provider, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_USE_VERTEX", What::Provider, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_USE_FOUNDRY", What::Provider, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_USE_ANTHROPIC_AWS", What::Provider, CLAUDE_VARIABLES),
    claude("CLAUDE_CODE_USE_ANTHROPIC_GOOGLE_CLOUD", What::Provider, CLAUDE_VARIABLES),
    claude("AWS_BEARER_TOKEN_BEDROCK", What::Key, CLAUDE_VARIABLES),
    claude("ANTHROPIC_AWS_API_KEY", What::Key, CLAUDE_VARIABLES),
    claude("ANTHROPIC_AWS_WORKSPACE_ID", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_AWS_BASE_URL", What::Address, CLAUDE_VARIABLES),
    claude("ANTHROPIC_FOUNDRY_API_KEY", What::Key, CLAUDE_VARIABLES),
    claude("ANTHROPIC_FOUNDRY_AUTH_TOKEN", What::Token, CLAUDE_VARIABLES),
    claude("ANTHROPIC_FOUNDRY_RESOURCE", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_FOUNDRY_BASE_URL", What::Address, CLAUDE_VARIABLES),
    claude("ANTHROPIC_BEDROCK_BASE_URL", What::Address, CLAUDE_VARIABLES),
    claude("ANTHROPIC_BEDROCK_MANTLE_BASE_URL", What::Address, CLAUDE_VARIABLES),
    claude("ANTHROPIC_VERTEX_PROJECT_ID", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_VERTEX_BASE_URL", What::Address, CLAUDE_VARIABLES),
    claude("ANTHROPIC_GOOGLE_CLOUD_PROJECT", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID", What::Account, CLAUDE_VARIABLES),
    claude("ANTHROPIC_GOOGLE_CLOUD_BASE_URL", What::Address, CLAUDE_VARIABLES),
    claude("ANTHROPIC_IDENTITY_TOKEN", What::Token, CLAUDE_PROGRAM),
    claude("ANTHROPIC_SERVICE_ACCOUNT_ID", What::Account, CLAUDE_PROGRAM),
    claude("ANTHROPIC_UNIX_SOCKET", What::Address, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR", What::Key, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR", What::Token, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_SESSION_ACCESS_TOKEN", What::Token, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_HOST_CREDS_FILE", What::Token, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_USE_GATEWAY", What::Provider, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_GATEWAY_TOKEN", What::Token, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_GATEWAY_TOKEN_FILE_DESCRIPTOR", What::Token, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_ACCOUNT_UUID", What::Account, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_ORGANIZATION_UUID", What::Account, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_CUSTOM_OAUTH_URL", What::Address, CLAUDE_PROGRAM),
    claude("CLAUDE_CODE_API_BASE_URL", What::Address, CLAUDE_PROGRAM),
    codex("CODEX_API_KEY", What::Key, CODEX_VARIABLES),
    codex("CODEX_ACCESS_TOKEN", What::Token, CODEX_VARIABLES),
    codex("OPENAI_FEDERATION_RULE_ID", What::Account, CODEX_VARIABLES),
    codex("OPENAI_IDENTITY_TOKEN_FILE", What::Token, CODEX_VARIABLES),
    codex("OPENAI_API_KEY", What::Key, CODEX_WITHOUT_WINDOW),
    codex("OPENAI_BASE_URL", What::Address, CODEX_PROGRAM),
    codex("OPENAI_ORGANIZATION", What::Account, CODEX_PROGRAM),
    codex("AWS_BEARER_TOKEN_BEDROCK", What::Key, CODEX_PROGRAM),
];

/// These choose the account too, by its folder. Project Desk sets them itself, so they are
/// no reason to hold; that they point to the folder of the right account is for the caller
/// to see to, because this library is given no values.
pub const EXPECTED: &[&str] = &["CLAUDE_CONFIG_DIR", "ANTHROPIC_CONFIG_DIR", "CODEX_HOME"];

/// The variables among these names that would make another account or a key pay for this
/// client, in the order of the list.
pub fn payers_among(client: Client, names: &[&str]) -> Vec<&'static Payer> {
    PAYERS
        .iter()
        .filter(|payer| payer.client == client)
        // Windows does not tell upper from lower case in these names.
        .filter(|payer| names.iter().any(|name| name.trim().eq_ignore_ascii_case(payer.name)))
        .collect()
}
