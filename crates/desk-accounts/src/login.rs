//! What a client shows about its login, and the record of what the user confirmed.
//!
//! An email, an organisation and an identifier are personal data. They leave this file in
//! two ways only: [`Login::shown`], for the screen, and [`Confirmed::to_text`], for the
//! profile. `Debug` gives the form for a log.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Client, Now};

/// The way of login, which is also who pays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Way {
    /// claude.ai or ChatGPT: the subscription pays.
    Subscription,
    /// Anthropic Console: a key that the login made, paid by use.
    Console,
    /// A key given to the client, paid by use.
    Key,
    /// Claude Code asks a program for the key (`apiKeyHelper`).
    KeyHelper,
    /// A token or a profile that is not the login of the client itself.
    Token,
    /// A cloud, a gateway or another provider.
    Provider,
    /// The client said something that this library does not know.
    Unclear,
}

impl Way {
    /// Only these two show whose account it is. Behind a key, a token or a provider the
    /// client names nobody, so two answers can look alike and be two accounts.
    pub(crate) fn names_an_account(self) -> bool {
        matches!(self, Way::Subscription | Way::Console)
    }
}

/// What a client showed about the login it uses.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub(crate) client: Client,
    pub(crate) way: Way,
    pub(crate) email: Option<String>,
    pub(crate) person_id: Option<String>,
    pub(crate) organisation_id: Option<String>,
    pub(crate) organisation: Option<String>,
    pub(crate) plan: Option<String>,
    /// Names of fields that the reader does not know, without their values.
    #[serde(skip)]
    pub(crate) unknown: Vec<String>,
    /// The client itself says that it uses `ANTHROPIC_API_KEY`.
    #[serde(skip)]
    pub(crate) key_from_variable: bool,
}

/// The form for the screen: whole. It has no `Debug`, so that it cannot reach a log by
/// mistake.
#[derive(Clone, PartialEq, Eq)]
pub struct Shown {
    pub client: Client,
    pub way: Way,
    pub email: Option<String>,
    pub organisation: Option<String>,
    pub plan: Option<String>,
}

impl Login {
    pub(crate) fn new(client: Client, way: Way) -> Self {
        Login {
            client,
            way,
            email: None,
            person_id: None,
            organisation_id: None,
            organisation: None,
            plan: None,
            unknown: Vec::new(),
            key_from_variable: false,
        }
    }

    pub fn client(&self) -> Client {
        self.client
    }

    pub fn way(&self) -> Way {
        self.way
    }

    /// Names of fields that the reader does not know. They decide nothing.
    pub fn unknown(&self) -> &[String] {
        &self.unknown
    }

    pub fn shown(&self) -> Shown {
        Shown {
            client: self.client,
            way: self.way,
            email: self.email.as_deref().map(visible),
            organisation: self.organisation.as_deref().map(visible),
            plan: self.plan.as_deref().map(visible),
        }
    }
}

/// The form for a log: which fields were there, and nothing of what they hold.
impl fmt::Debug for Login {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Login")
            .field("client", &self.client)
            .field("way", &self.way)
            .field("email", &self.email.is_some())
            .field("person_id", &self.person_id.is_some())
            .field("organisation_id", &self.organisation_id.is_some())
            .field("organisation", &self.organisation.is_some())
            .field("plan", &self.plan.is_some())
            .field("unknown", &self.unknown)
            .finish()
    }
}

/// A sign that is not seen, or that turns the direction of the text, is shown as a box:
/// two different emails must not look the same.
fn visible(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{ad}'
            | '\u{61c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{feff}' => '\u{25a1}',
            c if c.is_control() => '\u{25a1}',
            c => c,
        })
        .collect()
}

/// What the user confirmed on the official screen of the client. The caller keeps it, as one
/// line of text, in `checked_identity` of the profile.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Confirmed {
    version: u32,
    /// Milliseconds since 1970, given by the caller.
    at: i64,
    pub(crate) login: Login,
}

const VERSION: u32 = 1;
const LARGEST_RECORD: usize = 16 * 1024;

/// The text in the profile is not a record of this library. Treat the account as never
/// confirmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadRecord;

impl fmt::Display for BadRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the confirmed account cannot be read")
    }
}

impl std::error::Error for BadRecord {}

impl Confirmed {
    /// Called only after the user said that the official screen shows the right account.
    /// `None` when the client showed no login: there is nothing to confirm.
    pub fn new(now: &Now, at: i64) -> Option<Self> {
        match now {
            Now::Login(login) => Some(Confirmed { version: VERSION, at, login: login.clone() }),
            _ => None,
        }
    }

    pub fn at(&self) -> i64 {
        self.at
    }

    pub fn login(&self) -> &Login {
        &self.login
    }

    /// One line of JSON. It holds the email: it is for the profile, not for a log.
    pub fn to_text(&self) -> String {
        serde_json::to_string(self).expect("plain fields always serialise")
    }

    pub fn from_text(text: &str) -> Result<Self, BadRecord> {
        if text.len() > LARGEST_RECORD {
            return Err(BadRecord);
        }
        // The message of the parser may quote the text, so it is dropped.
        let record: Confirmed = serde_json::from_str(text).map_err(|_| BadRecord)?;
        if record.version == VERSION { Ok(record) } else { Err(BadRecord) }
    }
}

impl fmt::Debug for Confirmed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Confirmed").field("at", &self.at).field("login", &self.login).finish()
    }
}
