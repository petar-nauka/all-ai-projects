//! The model of another maker inside Claude Code, paid by a key of the user: which services and
//! models there are, what a start of it adds, and the one place that lets it start. What the
//! variables do was read on 2026-12-30 for Claude Code 2.1.358, at
//! https://code.claude.com/docs/en/env-vars and in the pages that it names; no start of it has
//! been tried with a real key.

use crate::environment::{is_a_login, is_of_a_login};
use crate::error::DeskError;
use crate::profile::Client;
use serde::Serialize;
use serde_json::{Value, json};
use std::ffi::OsString;

/// A price is in thousandths of a dollar for a million tokens: 150 is 0.15 $.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub name: &'static str,
    pub input: u32,
    pub output: u32,
    /// The longest conversation that it takes, in tokens.
    pub context: u32,
    /// The longest answer that it gives, in tokens.
    pub answer: u32,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub id: &'static str,
    pub name: &'static str,
    /// The name of its place in „Други модели“: `desk-models`. Nothing for one that the user wrote.
    pub place: Option<&'static str>,
    /// The program inside which it answers.
    pub client: Client,
    /// For Claude Code alone. OpenCode asks the relay, which has the address from the place.
    #[serde(skip)]
    address: &'static str,
    pub keys_page: Option<&'static str>,
    pub money_page: Option<&'static str>,
    /// Those whose price and length stand here. The first is the one to begin with. Which there are, the
    /// place says itself.
    pub models: &'static [Model],
    /// When the prices were read.
    pub read_on: &'static str,
}

const OLLAMA_KEYS: Option<&str> = Some("https://ollama.com/settings/keys");
const OLLAMA_MONEY: Option<&str> = Some("https://ollama.com/settings");
/// Ollama on this computer: no key, and nothing is paid.
const HERE: &str = "opencode-ollama-here";
/// A platform that the user wrote. In an account it has its number and its address after it:
/// `opencode-other-3 https://api.example.com/v1`. So an account is of one address for ever, and the key
/// that was given for it goes to no other.
const WRITTEN: &str = "opencode-other";

/// A platform that is ready. How it is asked is in `desk-models`, under the same name.
const fn platform(
    id: &'static str,
    place: &'static str,
    name: &'static str,
    keys_page: &'static str,
) -> Service {
    Service {
        id,
        name,
        place: Some(place),
        client: Client::OpenCode,
        address: "",
        keys_page: Some(keys_page),
        money_page: None,
        models: &[],
        read_on: "",
    }
}

/// The address: https://docs.ollama.com/integrations/claude-code, "Connect directly to Ollama's
/// cloud". The prices: https://ollama.com/pricing. How long: https://models.dev/api.json.
pub const SERVICES: &[Service] = &[
    Service {
        id: "ollama",
        name: "Ollama",
        place: Some("ollama-cloud"),
        client: Client::ClaudeCode,
        address: "https://ollama.com",
        keys_page: OLLAMA_KEYS,
        money_page: OLLAMA_MONEY,
        models: &[
            Model {
                name: "glm-5.3-flash",
                input: 150,
                output: 500,
                context: 1_000_000,
                answer: 131_072,
            },
            Model {
                name: "glm-5.4",
                input: 1_400,
                output: 4_400,
                context: 1_048_576,
                answer: 131_072,
            },
            Model {
                name: "kimi-k3",
                input: 3_000,
                output: 15_000,
                context: 1_048_576,
                answer: 131_072,
            },
        ],
        read_on: "2026-12-30",
    },
    // The same service and the same key, in another program.
    Service {
        id: "opencode-ollama",
        name: "Ollama",
        place: Some("ollama-cloud"),
        client: Client::OpenCode,
        address: "",
        keys_page: OLLAMA_KEYS,
        money_page: OLLAMA_MONEY,
        models: &[
            Model {
                name: "glm-5.3-flash",
                input: 150,
                output: 500,
                context: 1_000_000,
                answer: 131_072,
            },
            Model {
                name: "mimo-v2.6-flash",
                input: 140,
                output: 280,
                context: 1_048_576,
                answer: 131_072,
            },
            Model {
                name: "gpt-oss:20b",
                input: 70,
                output: 300,
                context: 131_072,
                answer: 131_072,
            },
            Model {
                name: "minimax-m3.1-flash",
                input: 150,
                output: 600,
                context: 1_000_000,
                answer: 524_288,
            },
            Model {
                name: "nemotron-3.5-super",
                input: 190,
                output: 630,
                context: 262_144,
                answer: 8_192,
            },
            Model {
                name: "kimi-k2.7-code",
                input: 950,
                output: 4_000,
                context: 262_144,
                answer: 262_144,
            },
            Model {
                name: "glm-5.3",
                input: 1_400,
                output: 4_400,
                context: 1_048_576,
                answer: 131_072,
            },
        ],
        read_on: "2026-12-31",
    },
    Service {
        id: HERE,
        name: "Ollama",
        place: Some("ollama-here"),
        client: Client::OpenCode,
        address: "",
        keys_page: None,
        money_page: None,
        models: &[],
        read_on: "",
    },
    platform(
        "opencode-openrouter",
        "openrouter",
        "OpenRouter",
        "https://openrouter.ai/settings/keys",
    ),
    platform(
        "opencode-huggingface",
        "huggingface",
        "Hugging Face",
        "https://huggingface.co/settings/tokens/new?ownUserPermissions=inference.serverless.write&tokenType=fineGrained",
    ),
    platform(
        "opencode-together",
        "together",
        "Together AI",
        "https://api.together.ai/settings/api-keys",
    ),
    platform(
        "opencode-fireworks",
        "fireworks",
        "Fireworks AI",
        "https://app.fireworks.ai/settings/users/api-keys",
    ),
    platform(
        "opencode-deepinfra",
        "deepinfra",
        "DeepInfra",
        "https://deepinfra.com/dash/api_keys",
    ),
    // Its name is that of the account.
    Service {
        id: WRITTEN,
        name: "",
        place: None,
        client: Client::OpenCode,
        address: "",
        keys_page: None,
        money_page: None,
        models: &[],
        read_on: "",
    },
];

/// By what an account has of it: one that the user wrote has its number and its address there too.
pub fn service(of: &str) -> Option<&'static Service> {
    let id = if written(of).is_some() { WRITTEN } else { of };
    SERVICES.iter().find(|s| s.id == id)
}

/// The place `other-<n>` and its address.
fn written(service: &str) -> Option<(&str, &str)> {
    let (id, address) = service.split_once(' ')?;
    let place = id.strip_prefix("opencode-")?;
    let number = place.strip_prefix("other-")?;
    let good = (1..=9).contains(&number.len()) && number.bytes().all(|b| b.is_ascii_digit());
    (good && !address.is_empty()).then_some((place, address))
}

/// As a service goes into a file of a project, and as it comes out of one: an address does not travel.
pub(crate) fn without_address(service: &str) -> &str {
    let of_his = service
        .strip_prefix(WRITTEN)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['-', ' ']));
    if of_his { WRITTEN } else { service }
}

/// Each step sends the whole conversation again, so a shorter one costs less.
const LONGEST_CONVERSATION: u32 = 200_000;
/// For a model that is written by its name: how much it takes is not known here.
const OF_ONE_NOT_KNOWN: u32 = 128_000;
/// OpenCode asks for so much at most, and what an answer can cost is counted by it.
const LONGEST_ANSWER: u32 = 32_000;
/// For one that does not say how long its answers can be: many refuse a question that asks for more.
const ANSWER_OF_ONE_NOT_KNOWN: u32 = 8_192;
const LONGEST_NAME: usize = 80;

/// What an account of another service has beside its name. The key is not here, only its number
/// in „Тайни“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtherModel {
    /// The id of a [`Service`]; of a place that the user wrote, with its address: [`service`].
    pub service: String,
    pub model: String,
    pub key: i64,
    /// Since when the key had its value on the day when the user chose it, in milliseconds.
    pub key_since: u64,
    /// The version of the program with which a session of it last worked.
    pub worked_with: Option<String>,
}

/// In place of the number of a key: for a place that wants none, and for an account that came from
/// another computer, whose key did not come. In „Тайни“ the numbers begin at 1.
pub const NO_KEY: i64 = 0;

/// Before the model of a session that came in the file of a project: the file names one, and he has
/// chosen none. No name of a model begins so, see [`OtherModel::check`]: a build that does not know the
/// sign does not start such a session either.
const OF_A_FILE: char = '?';

/// The model that a file names, as it is kept until he chooses one for the session.
pub(crate) fn of_a_file(model: Option<&str>) -> String {
    let name = model.unwrap_or_default();
    format!("{OF_A_FILE}{}", name_alone(name))
}

/// The name as it is shown, and as it goes into a file.
pub(crate) fn name_alone(model: &str) -> &str {
    model.trim_start_matches(OF_A_FILE)
}

impl OtherModel {
    /// An account of this place, in OpenCode. `address` is for `other-<n>` alone. Nothing for a place that is
    /// not known, and nothing is checked of the model yet.
    pub fn at(place: &str, address: Option<&str>, model: &str) -> Option<Self> {
        let service = match address {
            Some(address) => format!("opencode-{place} {address}"),
            None => {
                let of = |s: &&Service| s.place == Some(place) && s.client == Client::OpenCode;
                SERVICES.iter().find(of)?.id.into()
            }
        };
        let good = address.is_none() || written(&service).is_some();
        good.then(|| Self {
            service,
            model: model.into(),
            key: NO_KEY,
            key_since: 0,
            worked_with: None,
        })
    }

    /// The same in Claude Code, for a place that it can work with.
    pub fn in_claude(self) -> Option<Self> {
        let place = self.place()?;
        let in_claude = |s: &&Service| s.client == Client::ClaudeCode && s.place == Some(place);
        let service = SERVICES.iter().find(in_claude)?.id.into();
        Some(Self { service, ..self })
    }

    /// Which place in „Други модели“ it is of. Nothing for one that is not known, and for one that came
    /// without its address.
    pub fn place(&self) -> Option<&str> {
        match written(&self.service) {
            Some((place, _)) => Some(place),
            None => service(&self.service)?.place,
        }
    }

    /// Of a place that the user wrote.
    pub fn address(&self) -> Option<&str> {
        Some(written(&self.service)?.1)
    }

    /// Whether a key has to go with it. One that the user wrote and that wants none is on this computer.
    pub fn needs_key(&self) -> bool {
        self.service != HERE && !(self.address().is_some() && self.key == NO_KEY)
    }

    /// Whether only a file says that this model answers in the session.
    pub fn is_of_a_file(&self) -> bool {
        self.model.starts_with(OF_A_FILE)
    }

    pub fn check(&self) -> Result<&'static Service, DeskError> {
        let service = service(&self.service).ok_or(DeskError::UnknownService)?;
        // It goes into a variable and into the settings of the start. A name with „[1m]“ would
        // make the program take the conversation for a longer one.
        let good = (1..=LONGEST_NAME).contains(&self.model.len())
            && self.model.starts_with(|c: char| c.is_ascii_alphanumeric())
            && self
                .model
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".:_/-".contains(c));
        if !good {
            return Err(DeskError::BadModelName);
        }
        Ok(service)
    }

    /// What stands in the source of this model. The place itself may know more, and newer.
    pub fn known(&self) -> Option<&'static Model> {
        let service = service(&self.service)?;
        service.models.iter().find(|m| m.name == self.model)
    }

    /// For OpenCode: how long a conversation and an answer may be, by what the place has said of the model.
    pub fn bounds(&self, context: Option<u32>, answer: Option<u32>) -> (u32, u32) {
        let known = self.known();
        let context = context.or(known.map(|m| m.context));
        let context = context
            .unwrap_or(OF_ONE_NOT_KNOWN)
            .clamp(1, LONGEST_CONVERSATION);
        let answer = answer.or(known.map(|m| m.answer));
        let answer = answer
            .unwrap_or(ANSWER_OF_ONE_NOT_KNOWN)
            .min(LONGEST_ANSWER);
        // An answer is a part of the conversation, and the question needs room too.
        (context, answer.clamp(1, (context / 2).max(1)))
    }

    /// Without the key and the address. A file of the project can set any of these anew, and what
    /// a file sets counts more than what the program was started with. So they are given twice:
    /// also in [`OtherModel::settings`], which counts more than the files.
    fn choices(&self) -> Vec<(&'static str, String)> {
        let context = self
            .known()
            .map_or(OF_ONE_NOT_KNOWN, |m| m.context.min(LONGEST_CONVERSATION));
        let mut all: Vec<_> = MODELS.map(|name| (name, self.model.clone())).into();
        all.push(("CLAUDE_CODE_MAX_CONTEXT_TOKENS", context.to_string()));
        all.extend(SWITCHES.map(|name| (name, "1".into())));
        all
    }

    /// What the start adds. The key is not among them: it is put in at the last moment, under
    /// [`KEY_VARIABLE`], and is in no plan, page or record.
    pub fn variables(&self) -> Result<Vec<(OsString, OsString)>, DeskError> {
        let service = self.check()?;
        let mut all = vec![(ADDRESS_VARIABLE.into(), service.address.into())];
        let choices = self.choices().into_iter();
        all.extend(choices.map(|(name, value)| (name.into(), value.into())));
        Ok(all)
    }

    /// One line for the model. The name is only of the signs that [`OtherModel::check`] lets.
    pub fn who_it_is(&self) -> Result<String, DeskError> {
        let service = self.check()?;
        Ok(format!(
            "You are the model {}, reached through {}. You work inside Claude Code, but you are not Claude and not made by Anthropic. If you are asked which model you are, say this. To search in many files use the tool Grep: a grep through folders in a shell is refused.",
            self.model, service.name
        ))
    }

    /// To be joined with the settings that a start has already.
    ///
    /// The commands of such a session do not get `CLAUDE_CONFIG_DIR`: a `claude` started by one
    /// would open the folder of the user, with the daily login. The rules stop the command as the
    /// model writes it, and not one inside a script or named by its path.
    ///
    /// No text goes between it and another session of Claude Code by the messages of Claude Code
    /// itself, past the user's tick for texts between makers. `refuse` stops what comes; without its
    /// two tools it finds no session and writes to none, and to its own subagents neither.
    /// DOCUMENTED: `cross-session-messaging`, "Stop sending and listing", read on 2026-12-30.
    pub fn settings(&self) -> Result<Value, DeskError> {
        self.check()?;
        let choices = self.choices().into_iter();
        let way = WAY_OUT.map(|name| (name, String::new()));
        let env: serde_json::Map<String, Value> = choices
            .chain(way)
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        let deny: Vec<_> = ["Bash", "PowerShell"]
            .iter()
            .flat_map(|tool| {
                ["claude", "claude.exe", "claude.cmd"].map(|name| format!("{tool}({name} *)"))
            })
            .chain(["SendMessage", "ListAgents"].map(String::from))
            .collect();
        Ok(json!({
            "env": env,
            "permissions": { "deny": deny },
            "crossSessionInbound": "refuse",
        }))
    }
}

const ADDRESS_VARIABLE: &str = "ANTHROPIC_BASE_URL";
pub const KEY_VARIABLE: &str = "ANTHROPIC_AUTH_TOKEN";

/// Every name under which Claude Code looks for a model. Without them the small tasks in the
/// background and the subagents would ask for a model of Claude, which the service does not have.
const MODELS: [&str; 6] = [
    "ANTHROPIC_MODEL",
    "ANTHROPIC_DEFAULT_FABLE_MODEL",
    "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    "CLAUDE_CODE_SUBAGENT_MODEL",
];

/// In this order: a file of a project cannot choose the address or who pays; the commands do not
/// get the key; nothing goes to others beside the model; a subagent cannot choose another model.
const SWITCHES: [&str; 4] = [
    "CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST",
    "CLAUDE_CODE_SUBPROCESS_ENV_SCRUB",
    "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC",
    "CLAUDE_CODE_SUBAGENT_MODEL_FORCE",
];

/// What could lead the requests, and the key in them, past somebody else, or make the program
/// trust a false address. The clean list passes none of them on, but a file of a project could set
/// them: empty here, above the files. The installed program has words that say it does not take
/// them from a project when „the credential comes from the host“; whether that is so here is not
/// known. An empty `NODE_TLS_REJECT_UNAUTHORIZED` means that certificates are checked: tried with
/// Node 24.12.0 against a false one, and not with Claude Code. `NO_PROXY` only takes a proxy away.
const WAY_OUT: [&str; 8] = [
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "ALL_PROXY",
    "https_proxy",
    "http_proxy",
    "all_proxy",
    "NODE_EXTRA_CA_CERTS",
    "NODE_TLS_REJECT_UNAUTHORIZED",
];

/// Whether these are of a start whose requests go to another service. Read from the variables and
/// not from what is known of the account, so that no way to a start goes past it. The address does
/// not tell: one that is set in Windows goes to an account that works with the login from there.
pub fn needs_a_key(variables: &[(OsString, OsString)]) -> bool {
    variables.iter().any(|(name, _)| name == SWITCHES[0])
}

/// Whether a start has anything of a login that is set in Windows: only an account with the tick has.
pub fn has_of_a_login(variables: &[(OsString, OsString)]) -> bool {
    let of_a_login = |name: &OsString| name.to_str().is_some_and(is_of_a_login);
    !needs_a_key(variables) && variables.iter().any(|(name, _)| of_a_login(name))
}

/// Whether that is a login by itself. If not, Claude Code would work with the one in its folder.
pub fn brings_a_login(variables: &[(OsString, OsString)]) -> bool {
    let a_login = |(name, value): &(OsString, OsString)| {
        name.to_str().is_some_and(|name| is_a_login(name, value))
    };
    !needs_a_key(variables) && variables.iter().any(a_login)
}

/// Whether the requests of such a start go to an address that is set in Windows.
pub fn goes_to_an_address(variables: &[(OsString, OsString)]) -> bool {
    // The second is a place on this computer in its stead, by `desk_accounts`, `variables.rs`.
    let names = [ADDRESS_VARIABLE, "ANTHROPIC_UNIX_SOCKET"];
    let address = |name: &OsString| names.iter().any(|one| name.eq_ignore_ascii_case(one));
    let mut all = variables.iter();
    all.any(|(name, value)| address(name) && !value.is_empty())
}

/// For the question who is logged in in the folder, and not in Windows.
pub fn without_a_login(variables: &mut Vec<(OsString, OsString)>) {
    variables.retain(|(name, _)| !name.to_str().is_some_and(is_of_a_login));
}

/// For the question who is logged in: with the address or the key it would be answered about the
/// service, and not about the folder.
pub fn without_ours(variables: &mut Vec<(OsString, OsString)>) {
    let ours = |name: &OsString| {
        let mut all = MODELS.iter().chain(&SWITCHES);
        all.any(|one| name == one)
            || name == ADDRESS_VARIABLE
            || name == KEY_VARIABLE
            || name == "CLAUDE_CODE_MAX_CONTEXT_TOKENS"
    };
    variables.retain(|(name, _)| !ours(name));
}

/// What „Тайни“ says of the key, just before the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Since when it has its value.
    There(u64),
    /// Removed by the user.
    Gone,
    /// It is there and does not open.
    Shut,
    /// „Тайни“ is locked with a password.
    Locked,
}

/// Who is logged in in the folder of the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoggedIn {
    Nobody,
    Somebody,
    NotKnown,
}

/// All that has to be known before a start. Nothing here has a value to begin with, so that
/// nobody can leave one out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Before {
    pub allowed_in_project: bool,
    pub key: Key,
    pub logged_in: LoggedIn,
    /// Of the program that is about to start.
    pub version: String,
    /// The user has read that this version has not worked with the service yet, and goes on.
    pub new_version_is_fine: bool,
    /// The user has pressed „плаща се“ for this start.
    pub pressed: bool,
}

/// Why it does not start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "why")]
pub enum Held {
    NotAllowedHere,
    KeyGone,
    KeyShut,
    KeyLocked,
    KeyChanged,
    SomebodyIsLoggedIn,
    LoginNotKnown,
    /// The account works with the login that is set in Windows, and there is none.
    NothingInWindows,
    /// There is one, and an address too, while somebody is logged in in the folder: a key that is
    /// refused in Claude Code itself would send that login to the address.
    LoginBesideAddress,
    NewVersion {
        worked: String,
        now: String,
    },
    /// All the rest is as it has to be: the page shows the button.
    NotPressed,
}

impl OtherModel {
    /// The only place that lets it start. Every start asks, also one that comes back after a
    /// restart of the window and one that another session wants.
    pub fn lets_start(&self, before: &Before) -> Result<(), Held> {
        if !before.allowed_in_project {
            return Err(Held::NotAllowedHere);
        }
        match before.key {
            Key::Gone => return Err(Held::KeyGone),
            Key::Shut => return Err(Held::KeyShut),
            Key::Locked => return Err(Held::KeyLocked),
            Key::There(since) if since != self.key_since => return Err(Held::KeyChanged),
            Key::There(_) => {}
        }
        match before.logged_in {
            LoggedIn::Nobody => {}
            LoggedIn::Somebody => return Err(Held::SomebodyIsLoggedIn),
            LoggedIn::NotKnown => return Err(Held::LoginNotKnown),
        }
        if let Some(worked) = &self.worked_with
            && *worked != before.version
            && !before.new_version_is_fine
        {
            return Err(Held::NewVersion {
                worked: worked.clone(),
                now: before.version.clone(),
            });
        }
        before.pressed.then_some(()).ok_or(Held::NotPressed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn other() -> OtherModel {
        OtherModel {
            service: "ollama".into(),
            model: "glm-5.3-flash".into(),
            key: 4,
            key_since: 1_000,
            worked_with: Some("2.1.358".into()),
        }
    }

    fn all_is_right() -> Before {
        Before {
            allowed_in_project: true,
            key: Key::There(1_000),
            logged_in: LoggedIn::Nobody,
            version: "2.1.358".into(),
            new_version_is_fine: false,
            pressed: true,
        }
    }

    /// Lock 1 is also in `account_list.rs`: a new one is allowed in no project.
    #[test]
    fn each_lock_alone_holds_the_start() {
        assert_eq!(other().lets_start(&all_is_right()), Ok(()));
        type Wrong = fn(&mut Before);
        let locks: [(Wrong, Held); 9] = [
            (|b| b.allowed_in_project = false, Held::NotAllowedHere),
            (|b| b.pressed = false, Held::NotPressed),
            (
                |b| b.logged_in = LoggedIn::Somebody,
                Held::SomebodyIsLoggedIn,
            ),
            (|b| b.logged_in = LoggedIn::NotKnown, Held::LoginNotKnown),
            (|b| b.key = Key::Gone, Held::KeyGone),
            (|b| b.key = Key::Shut, Held::KeyShut),
            (|b| b.key = Key::Locked, Held::KeyLocked),
            (|b| b.key = Key::There(1_001), Held::KeyChanged),
            (
                |b| b.version = "2.1.359".into(),
                Held::NewVersion {
                    worked: "2.1.358".into(),
                    now: "2.1.359".into(),
                },
            ),
        ];
        for (wrong, held) in locks {
            let mut before = all_is_right();
            wrong(&mut before);
            assert_eq!(other().lets_start(&before), Err(held));
        }
    }

    #[test]
    fn a_yes_to_a_new_version_opens_no_other_lock() {
        let mut before = Before {
            version: "2.1.359".into(),
            new_version_is_fine: true,
            ..all_is_right()
        };
        assert_eq!(other().lets_start(&before), Ok(()));
        before.pressed = false;
        assert_eq!(other().lets_start(&before), Err(Held::NotPressed));
        // The first time there is no earlier version to tell it from.
        let first = OtherModel {
            worked_with: None,
            ..other()
        };
        assert_eq!(first.lets_start(&all_is_right()), Ok(()));
    }

    fn of(variables: &[(OsString, OsString)], name: &str) -> Option<String> {
        let found = variables.iter().find(|(n, _)| n == name);
        found.map(|(_, value)| value.to_str().unwrap().into())
    }

    /// Lock 5.
    #[test]
    fn every_name_of_a_model_is_the_chosen_one_and_a_file_of_the_project_cannot_change_it() {
        let variables = other().variables().unwrap();
        let settings = other().settings().unwrap();
        for name in MODELS {
            assert_eq!(of(&variables, name).as_deref(), Some("glm-5.3-flash"));
            assert_eq!(settings["env"][name], "glm-5.3-flash");
        }
        for name in SWITCHES {
            assert_eq!(of(&variables, name).as_deref(), Some("1"));
            assert_eq!(settings["env"][name], "1");
        }
        assert_eq!(
            of(&variables, ADDRESS_VARIABLE).as_deref(),
            Some("https://ollama.com")
        );
        assert_eq!(settings["env"]["CLAUDE_CODE_MAX_CONTEXT_TOKENS"], "200000");
        for name in WAY_OUT {
            assert_eq!(settings["env"][name], "", "{name}");
        }
        let by_name = OtherModel {
            model: "some-new:9b".into(),
            ..other()
        };
        assert_eq!(
            by_name.settings().unwrap()["env"]["CLAUDE_CODE_MAX_CONTEXT_TOKENS"],
            "128000"
        );
    }

    /// His words of 1 January 2027: „При Ollama тук се вижда разхода“.
    #[test]
    fn what_was_spent_at_ollama_is_seen_on_this_page() {
        for service in SERVICES
            .iter()
            .filter(|one| one.place == Some("ollama-cloud"))
        {
            assert_eq!(service.money_page, Some("https://ollama.com/settings"));
        }
    }

    /// The key is added elsewhere, and what is here is shown to the user.
    #[test]
    fn neither_the_plan_nor_the_settings_have_a_place_for_the_key() {
        let variables = other().variables().unwrap();
        assert_eq!(of(&variables, KEY_VARIABLE), None);
        assert!(needs_a_key(&variables));
        let settings = other().settings().unwrap().to_string();
        for name in [KEY_VARIABLE, "ANTHROPIC_API_KEY", ADDRESS_VARIABLE] {
            assert!(!settings.contains(name), "{name}");
        }
    }

    #[test]
    fn no_message_goes_between_it_and_another_session_and_a_claude_from_a_command_is_denied() {
        let settings = other().settings().unwrap();
        assert_eq!(settings["crossSessionInbound"], "refuse");
        let deny = settings["permissions"]["deny"].as_array().unwrap();
        // The two tools by their bare names: with anything after them the whole tool is not denied.
        for rule in [
            "Bash(claude *)",
            "PowerShell(claude *)",
            "SendMessage",
            "ListAgents",
        ] {
            assert!(deny.contains(&rule.into()), "{rule}");
        }
    }

    /// Without one of these Claude Code would take the login in the folder, and send it to an address
    /// that some other tool has left in Windows.
    #[test]
    fn only_what_is_a_login_by_itself_is_one() {
        let one = |name: &str, value: &str| (OsString::from(name), OsString::from(value));
        for (name, value) in [
            ("ANTHROPIC_API_KEY", "made-up"),
            ("anthropic_auth_token", "made-up"),
            ("CLAUDE_CODE_OAUTH_TOKEN", "made-up"),
            ("CLAUDE_CODE_USE_BEDROCK", "1"),
            ("CLAUDE_CODE_USE_VERTEX", "True"),
        ] {
            assert!(brings_a_login(&[one(name, value)]), "{name}");
            let empty = [one(name, "")];
            assert!(!brings_a_login(&empty), "{name} is empty");
        }
        let half = [
            one("ANTHROPIC_BASE_URL", "https://example.invalid"),
            one("ANTHROPIC_MODEL", "made-up"),
            one("ANTHROPIC_PROFILE", "made-up"),
            one("AWS_REGION", "made-up"),
            one("GOOGLE_API_KEY", "made-up"),
            one("CLAUDE_CODE_SKIP_BEDROCK_AUTH", "1"),
            one("CLAUDE_CODE_USE_POWERSHELL_TOOL", "1"),
            one("CLAUDE_CODE_USE_BEDROCK", "0"),
            one("CLAUDE_CODE_USE_FOUNDRY", "false"),
        ];
        for alone in &half {
            assert!(!brings_a_login(std::slice::from_ref(alone)), "{alone:?}");
        }
        assert!(!brings_a_login(&half));
        assert!(has_of_a_login(&half) && goes_to_an_address(&half));
        let mut with = [&half[..], &[one("ANTHROPIC_API_KEY", "made-up")]].concat();
        assert!(brings_a_login(&with));
        with.push(one("PATH", "made-up"));
        without_a_login(&mut with);
        assert_eq!(with, [one("PATH", "made-up")]);
        assert!(!goes_to_an_address(&[one("ANTHROPIC_BASE_URL", "")]));
        assert!(goes_to_an_address(&[one(
            "ANTHROPIC_UNIX_SOCKET",
            "made-up"
        )]));
    }

    /// Lock 3: who is logged in is asked about the folder.
    #[test]
    fn nothing_of_ours_is_left_for_the_question_who_is_logged_in() {
        let mut all: Vec<(OsString, OsString)> = vec![
            ("PATH".into(), "1".into()),
            ("CLAUDE_CONFIG_DIR".into(), "2".into()),
        ];
        let before = all.clone();
        all.extend(other().variables().unwrap());
        all.push((KEY_VARIABLE.into(), "made-up".into()));
        without_ours(&mut all);
        assert_eq!(all, before);
    }

    #[test]
    fn a_service_or_a_model_that_is_not_a_name_is_refused() {
        let elsewhere = OtherModel {
            service: "https://example.invalid".into(),
            ..other()
        };
        assert_eq!(elsewhere.check(), Err(DeskError::UnknownService));
        let long = "a".repeat(LONGEST_NAME + 1);
        for bad in ["", "-m", "a b", "glm-5.4[1m]", "a\"b", "модел", &long] {
            let one = OtherModel {
                model: bad.into(),
                ..other()
            };
            assert_eq!(one.check(), Err(DeskError::BadModelName), "{bad:?}");
            assert!(one.variables().is_err() && one.settings().is_err());
        }
        for service in SERVICES {
            for model in service.models {
                let one = OtherModel {
                    service: service.id.into(),
                    model: model.name.into(),
                    ..other()
                };
                assert_eq!(one.check(), Ok(service));
            }
        }
    }

    #[test]
    fn a_conversation_and_an_answer_are_no_longer_than_the_model_takes() {
        let one = |model: &str| OtherModel {
            service: "opencode-ollama".into(),
            model: model.into(),
            ..other()
        };
        let of = |model: &str| one(model).bounds(None, None);
        assert_eq!(of("glm-5.3-flash"), (200_000, 32_000));
        assert_eq!(of("nemotron-3.5-super"), (200_000, 8_192));
        assert_eq!(of("gpt-oss:20b"), (131_072, 32_000));
        // What the place says counts more than what stands here.
        let told = one("gpt-oss:20b").bounds(Some(65_536), Some(4_096));
        assert_eq!(told, (65_536, 4_096));
        // One by its name, of which nothing is known, works in both programs.
        assert_eq!(of("some-new:9b"), (128_000, 8_192));
        assert_eq!(one("some-new:9b").bounds(Some(4_096), None), (4_096, 2_048));
        assert_eq!(one("x").bounds(Some(0), Some(0)), (1, 1));
        let by_name = OtherModel {
            model: "some-new:9b".into(),
            ..other()
        };
        assert!(by_name.check().is_ok() && one("some-new:9b").check().is_ok());
    }

    #[test]
    fn an_account_is_of_one_place_and_of_one_address() {
        let at = |place, address| OtherModel::at(place, address, "m");
        let cloud = at("ollama-cloud", None).unwrap();
        assert_eq!(cloud.service, "opencode-ollama");
        assert_eq!(other().place(), cloud.place());
        assert!(cloud.needs_key() && other().needs_key());
        let here = at("ollama-here", None).unwrap();
        assert_eq!(
            (here.place(), here.needs_key()),
            (Some("ollama-here"), false)
        );
        for service in SERVICES.iter().filter(|s| s.client == Client::OpenCode) {
            let Some(place) = service.place else { continue };
            let one = at(place, None).unwrap();
            assert_eq!((one.check(), one.place()), (Ok(service), Some(place)));
        }

        let address = "https://api.example.com/v1";
        let mut his = at("other-3", Some(address)).unwrap();
        assert_eq!(
            (his.place(), his.address()),
            (Some("other-3"), Some(address))
        );
        assert_eq!(his.check().unwrap().id, WRITTEN);
        // Without a key it is on this computer: nobody else makes such an account.
        assert!(!his.needs_key());
        his.key = 4;
        assert!(his.needs_key());

        for (place, address) in [
            ("nobody", None),
            ("other-3", None),
            ("other-", Some(address)),
            ("other-x", Some(address)),
            ("other-3", Some("")),
            ("openrouter", Some(address)),
        ] {
            assert_eq!(at(place, address), None, "{place} {address:?}");
        }
        // What a file says of an address leads nowhere.
        for text in [
            "opencode-other",
            "opencode-other-3 https://a.example",
            "opencode-other x",
        ] {
            let of_a_file = OtherModel {
                service: without_address(text).into(),
                ..his.clone()
            };
            assert_eq!((of_a_file.place(), of_a_file.address()), (None, None));
            assert!(of_a_file.needs_key() && of_a_file.check().is_ok());
        }
        assert_eq!(
            without_address("opencode-openrouter"),
            "opencode-openrouter"
        );
        assert_eq!(without_address("opencode-others"), "opencode-others");
    }
}
