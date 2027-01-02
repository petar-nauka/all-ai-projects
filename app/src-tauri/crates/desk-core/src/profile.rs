use crate::error::DeskError;
use crate::other_model::{OtherModel, service};
use serde::{Deserialize, Serialize};

/// The program that does the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Client {
    ClaudeCode,
    Codex,
    /// Only with a paid model: nobody logs in in it.
    #[serde(rename = "opencode")]
    OpenCode,
}

impl Client {
    pub const ALL: [Self; 3] = [Self::ClaudeCode, Self::Codex, Self::OpenCode];

    /// The one variable that points this client to its settings folder.
    pub fn folder_variable(self) -> &'static str {
        match self {
            Self::ClaudeCode => "CLAUDE_CONFIG_DIR",
            Self::Codex => "CODEX_HOME",
            Self::OpenCode => "OPENCODE_CONFIG_DIR",
        }
    }

    /// Under which the database keeps it.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Codex => "codex",
            Self::OpenCode => "opencode",
        }
    }

    /// How the id of an account begins, and with it the name of its folder.
    pub(crate) fn begins_id(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude",
            Self::Codex => "codex",
            Self::OpenCode => "opencode",
        }
    }

    pub(crate) fn read(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|client| client.key() == key)
    }
}

/// Whose account and whose models. Kept apart from the client: Claude Code can also
/// work with another provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Provider {
    Anthropic,
    OpenAi,
    Other(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SignIn {
    /// The official login of the client, made by the user in the client itself.
    Login,
    /// A key that is kept in „Тайни“.
    Key,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Payment {
    Subscription,
    Prepaid,
    PerUse,
}

/// Holds no password, key or token: of a key only its number in „Тайни“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// Never changes. The database, the folder and the sessions know the account by it.
    pub id: String,
    /// As the user calls it, without the program.
    pub name: String,
    /// The program and the name, such as „Claude · Личен“.
    pub label: String,
    pub client: Client,
    pub provider: Provider,
    /// Name of the settings folder inside the profiles folder of the program.
    pub settings_folder: String,
    pub sign_in: SignIn,
    /// Of another provider. `None` for an official login.
    pub other: Option<OtherModel>,
    pub payment: Payment,
    /// The user has said that it works with the login that is set in Windows, and not with the one
    /// in its folder. Only of Claude Code, and never with `other`.
    pub from_windows: bool,
    /// When the user took it off the list, in milliseconds. `None` while it is offered.
    pub off_since: Option<i64>,
}

impl Profile {
    /// An official login, with a folder that is called like its id.
    pub(crate) fn login(id: &str, name: &str, client: Client) -> Self {
        let (program, provider) = match client {
            Client::ClaudeCode => ("Claude", Provider::Anthropic),
            Client::Codex => ("Codex", Provider::OpenAi),
            // `check` lets none start before `with_model` has said whose model it is.
            Client::OpenCode => ("OpenCode", Provider::Other(String::new())),
        };
        Self {
            id: id.into(),
            name: name.into(),
            label: format!("{program} · {name}"),
            client,
            provider,
            settings_folder: id.into(),
            sign_in: SignIn::Login,
            other: None,
            payment: Payment::Subscription,
            from_windows: false,
            off_since: None,
        }
    }

    /// A model of another maker. It keeps what the login has beside it: the id and the folder.
    pub(crate) fn with_model(self, other: OtherModel) -> Self {
        // One that a later version knows is called by its id, and `check` does not let it start.
        let name = service(&other.service).map_or(other.service.as_str(), |s| s.name);
        // A platform that the user wrote has only the name that he gave it.
        let service = if name.is_empty() { &self.name } else { name };
        // Beside Claude Code and Codex the program itself is chosen, and not the service.
        let first = match self.client {
            Client::OpenCode => self.client.facts().name,
            Client::ClaudeCode | Client::Codex => service,
        };
        Self {
            label: if self.name == first {
                self.name.clone()
            } else {
                format!("{first} · {}", self.name)
            },
            provider: Provider::Other(service.into()),
            sign_in: SignIn::Key,
            payment: Payment::Prepaid,
            other: Some(other),
            ..self
        }
    }

    /// Refuses a profile that could send a login or a request to the wrong place.
    pub fn check(&self) -> Result<(), DeskError> {
        match (&self.provider, self.sign_in, &self.other) {
            (Provider::Anthropic | Provider::OpenAi, SignIn::Login, None) => Ok(()),
            // Without this it would start as if it were an official one.
            (_, _, None) => Err(DeskError::OtherModelNotChosen),
            (Provider::Other(name), SignIn::Key, Some(other)) => {
                let service = other.check()?;
                let of = if service.name.is_empty() {
                    &self.name
                } else {
                    service.name
                };
                let right = of == name && service.client == self.client;
                right.then_some(()).ok_or(DeskError::UnknownService)
            }
            (_, _, Some(_)) => Err(DeskError::OtherModelWithLogin),
        }
    }
}

/// The four logins of the plan, section 3: the first rows of the list in the database, and all
/// there is when no database opens. Which accounts there are is asked from the database.
/// The names are in the language of this moment, and those in the database stay as they are.
pub fn four_logins() -> Vec<Profile> {
    use Client::{ClaudeCode, Codex};
    let [personal, work] = [
        desk_words::text("Личен", "Personal"),
        desk_words::text("Служебен", "Work"),
    ];
    vec![
        Profile::login("claude-personal", personal, ClaudeCode),
        Profile::login("claude-work", work, ClaudeCode),
        Profile::login("codex-personal", personal, Codex),
        Profile::login("codex-work", work, Codex),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_logins_are_named_in_the_language_of_now() {
        let p = desk_words::in_language(desk_words::Language::English, four_logins);
        let labels: Vec<_> = p.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Claude · Personal",
                "Claude · Work",
                "Codex · Personal",
                "Codex · Work"
            ]
        );
    }

    #[test]
    fn four_logins_have_the_labels_of_the_plan_and_their_own_folders() {
        let p = four_logins();
        let labels: Vec<_> = p.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Claude · Личен",
                "Claude · Служебен",
                "Codex · Личен",
                "Codex · Служебен"
            ]
        );
        let folders: std::collections::HashSet<_> = p.iter().map(|p| &p.settings_folder).collect();
        assert_eq!(folders.len(), 4);
        for p in &p {
            assert_eq!(p.other, None);
            assert_eq!(p.check(), Ok(()));
        }
    }

    fn with_other(change: impl FnOnce(&mut Profile)) -> Result<(), DeskError> {
        let mut one = Profile {
            provider: Provider::Other("Ollama".into()),
            sign_in: SignIn::Key,
            payment: Payment::Prepaid,
            other: Some(OtherModel {
                service: "ollama".into(),
                model: "glm-5.3-flash".into(),
                key: 1,
                key_since: 1,
                worked_with: None,
            }),
            ..four_logins().remove(0)
        };
        change(&mut one);
        one.check()
    }

    #[test]
    fn another_model_is_whole_or_it_is_refused() {
        assert_eq!(with_other(|_| ()), Ok(()));
        let refused = [
            with_other(|p| p.other = None),
            with_other(|p| p.sign_in = SignIn::Login),
            with_other(|p| p.provider = Provider::Anthropic),
            with_other(|p| p.provider = Provider::Other("Somebody".into())),
            with_other(|p| p.client = Client::Codex),
            with_other(|p| p.other.as_mut().unwrap().model = "a b".into()),
        ];
        let why = [
            DeskError::OtherModelNotChosen,
            DeskError::OtherModelWithLogin,
            DeskError::OtherModelWithLogin,
            DeskError::UnknownService,
            DeskError::UnknownService,
            DeskError::BadModelName,
        ];
        assert_eq!(refused, why.map(Err));
    }

    #[test]
    fn a_login_that_says_it_has_a_key_is_refused() {
        let one = Profile {
            sign_in: SignIn::Key,
            ..four_logins().remove(0)
        };
        assert_eq!(one.check(), Err(DeskError::OtherModelNotChosen));
    }
}
