//! The two readers: `claude auth status --json` of Claude Code 2.1.280 and `account/read`
//! of Codex 0.180.0. A value is taken only from a field named here.

use serde_json::{Map, Value};

use crate::login::{Login, Way};
use crate::{Client, Difference};

/// A larger answer is not read. A real one is under 2 KB.
pub const LARGEST_ANSWER: usize = 64 * 1024;
/// A longer value is no email and no name.
const LONGEST_VALUE: usize = 512;
const MOST_UNKNOWN: usize = 20;

/// What the client says now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Now {
    Login(Login),
    LoggedOut,
    /// The caller saw the client refuse the login, for example in the middle of a turn.
    /// No answer of the two checked versions says that a login has expired.
    Refused,
    /// The answer could not be used.
    Unread(Gap),
}

/// Why there is not enough to tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    Empty,
    TooLarge,
    /// Not JSON, or not an object.
    Damaged,
    /// The client answered with an error.
    ClientError,
    /// A needed field is missing, or a known one holds something else than it should.
    Field(&'static str),
    /// It is an account, but one of these is not shown.
    NotShown(Difference),
    /// The plan was shown when the user confirmed, and is not shown now.
    Plan,
    /// The session is open and nobody kept with which account it began.
    FirstAccount,
}

/// The text of `claude auth status --json`. Read it whatever the exit code is: a client
/// that is logged out prints its answer and ends with 1.
pub fn read_claude(text: &str) -> Now {
    claude(text).unwrap_or_else(Now::Unread)
}

/// The answer to `account/read`: the whole message or only its `result`.
pub fn read_codex(text: &str) -> Now {
    codex(text).unwrap_or_else(Now::Unread)
}

fn object(text: &str) -> Result<Map<String, Value>, Gap> {
    if text.len() > LARGEST_ANSWER {
        return Err(Gap::TooLarge);
    }
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return Err(Gap::Empty);
    }
    match serde_json::from_str(text) {
        Ok(Value::Object(fields)) => Ok(fields),
        _ => Err(Gap::Damaged),
    }
}

fn claude(text: &str) -> Result<Now, Gap> {
    let fields = object(text)?;
    if !flag(&fields, "loggedIn")? {
        return Ok(Now::LoggedOut);
    }
    let method = words(&fields, "authMethod")?;
    let key_source = words(&fields, "apiKeySource")?;
    let provider = words(&fields, "apiProvider")?;

    let way = match method.as_deref() {
        _ if provider.is_some_and(|p| p != "firstParty") => Way::Provider,
        // Both a subscription and a Console login say "claude.ai"; the key tells them apart.
        Some("claude.ai") => match key_source.as_deref() {
            None | Some("none") => Way::Subscription,
            Some("/login managed key") => Way::Console,
            Some("ANTHROPIC_API_KEY") => Way::Key,
            Some("apiKeyHelper") => Way::KeyHelper,
            Some(_) => Way::Unclear,
        },
        Some("api_key") => Way::Key,
        Some("api_key_helper") => Way::KeyHelper,
        Some("oauth_token") => Way::Token,
        Some("third_party") => Way::Provider,
        _ => Way::Unclear,
    };

    let mut login = Login::new(Client::ClaudeCode, way);
    login.key_from_variable = key_source.as_deref() == Some("ANTHROPIC_API_KEY");
    login.email = words(&fields, "email")?;
    login.organisation_id = words(&fields, "orgId")?;
    login.organisation = words(&fields, "orgName")?;
    login.plan = words(&fields, "subscriptionType")?;
    unknown(
        &fields,
        "",
        &[
            "loggedIn",
            "authMethod",
            "apiProvider",
            "apiKeySource",
            "email",
            "orgId",
            "orgName",
            "subscriptionType",
            "analyticsDisabled",
            "projectsDirectory",
            "configDirectory",
            "forcedLoginMethod",
        ],
        &mut login.unknown,
    );
    Ok(Now::Login(login))
}

fn codex(text: &str) -> Result<Now, Gap> {
    let mut fields = object(text)?;
    if fields.contains_key("error") {
        return Err(Gap::ClientError);
    }
    if let Some(result) = fields.remove("result") {
        let Value::Object(result) = result else { return Err(Gap::Damaged) };
        fields = result;
    }

    // False means that the active provider is not OpenAI, whatever login is kept beside it.
    let openai = flag(&fields, "requiresOpenaiAuth")?;
    let nothing = Map::new();
    let account = match fields.get("account") {
        Some(Value::Null) if openai => return Ok(Now::LoggedOut),
        Some(Value::Null) => &nothing,
        Some(Value::Object(account)) => account,
        _ => return Err(Gap::Field("account")),
    };
    let routing = match fields.get("workspaceRouting") {
        None | Some(Value::Null) => &nothing,
        Some(Value::Object(routing)) => routing,
        _ => return Err(Gap::Field("workspaceRouting")),
    };

    let way = match words(account, "type")?.as_deref() {
        _ if !openai => Way::Provider,
        Some("chatgpt") => Way::Subscription,
        Some("apiKey") => Way::Key,
        Some("amazonBedrock" | "gcp") => Way::Provider,
        _ => Way::Unclear,
    };

    let mut login = Login::new(Client::Codex, way);
    login.email = words(account, "email")?;
    // One of the plans of Codex is called "unknown": that is no plan shown.
    login.plan = words(account, "planType")?.filter(|plan| plan != "unknown");
    login.organisation = words(account, "workspaceName")?;
    login.organisation_id = words(routing, "chatgptAccountId")?;
    login.person_id = words(&fields, "userId")?;
    unknown(
        &fields,
        "",
        &["account", "requiresOpenaiAuth", "userId", "workspaceRouting"],
        &mut login.unknown,
    );
    unknown(
        account,
        "account.",
        &[
            "type",
            "email",
            "planType",
            "workspaceName",
            "usesCodexManagedCredentials",
            "credentialSource",
        ],
        &mut login.unknown,
    );
    unknown(
        routing,
        "workspaceRouting.",
        &["chatgptAccountId", "backendOrigin", "accountRoutingOverride"],
        &mut login.unknown,
    );
    Ok(Now::Login(login))
}

fn flag(fields: &Map<String, Value>, name: &'static str) -> Result<bool, Gap> {
    fields.get(name).and_then(Value::as_bool).ok_or(Gap::Field(name))
}

/// The text of a field, without the spaces around it. Absent, `null` and empty are the
/// same: not shown.
fn words(fields: &Map<String, Value>, name: &'static str) -> Result<Option<String>, Gap> {
    match fields.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.len() <= LONGEST_VALUE => {
            let text = text.trim();
            Ok((!text.is_empty()).then(|| text.to_owned()))
        }
        Some(_) => Err(Gap::Field(name)),
    }
}

/// Keeps the names of the other fields. Their values are not looked at, and a name that
/// does not look like the name of a field is kept as "?": it could hold anything.
fn unknown(fields: &Map<String, Value>, inside: &str, known: &[&str], names: &mut Vec<String>) {
    for name in fields.keys().filter(|name| !known.contains(&name.as_str())) {
        if names.len() == MOST_UNKNOWN {
            return;
        }
        let plain = name.len() <= 40 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        names.push(format!("{inside}{}", if plain { name } else { "?" }));
    }
}
