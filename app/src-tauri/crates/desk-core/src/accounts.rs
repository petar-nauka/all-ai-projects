//! Which account works behind a session. The client is asked, the library `desk-accounts`
//! compares its answer with what the user confirmed, and here is what is kept: the
//! confirmed account and the time of the last check with each account of Project Desk, and
//! with each session the account with which it began.
//!
//! An email is in the database and in [`Face`], which is for the screen. Neither [`Seen`]
//! nor [`Face`] can be written to a log: they have no `Debug`.

use crate::error::DeskError;
use crate::launch::{ended_with, without_console};
use crate::other_model::Held;
use crate::paths::real;
use crate::profile::Client;
use crate::programs::Installed;
use crate::projects::Projects;
use crate::start::Start;
use desk_accounts::{
    Answer, Confirmed, Finding, Gap, Now, Question, Session, Verdict, Way, check, read_claude,
    read_codex,
};
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// The first start of a client after an update took 10 seconds here.
pub const PATIENCE: Duration = Duration::from_secs(40);

/// What a client said about its login.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    pub now: Now,
    /// It said that it used another folder than the one of the account.
    pub elsewhere: bool,
}

impl Heard {
    /// The text that Claude Code printed. `folder` is the one of the account.
    pub fn claude(text: &str, folder: &Path) -> Self {
        let now = read_claude(text);
        let used = serde_json::from_str::<serde_json::Value>(text)
            .ok()
            .and_then(|answer| Some(answer.get("configDirectory")?.as_str()?.to_owned()));
        match used {
            Some(used) => Self {
                now,
                elsewhere: !is_same_folder(Path::new(&used), folder),
            },
            // A login that does not say where it is kept may be the one of another folder.
            None if matches!(now, Now::Login(_)) => {
                Now::Unread(Gap::Field("configDirectory")).into()
            }
            None => now.into(),
        }
    }

    /// The answer of Codex to `account/read`. It does not name a folder.
    pub fn codex(text: &str) -> Self {
        read_codex(text).into()
    }

    /// The client could not be asked, or did not answer.
    pub fn nothing() -> Self {
        Now::Unread(Gap::ClientError).into()
    }
}

impl From<Now> for Heard {
    fn from(now: Now) -> Self {
        Self {
            now,
            elsewhere: false,
        }
    }
}

fn is_same_folder(one: &Path, other: &Path) -> bool {
    match (real(one), real(other)) {
        // Windows does not tell upper from lower case, and neither may this.
        (Ok(a), Ok(b)) => a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase(),
        _ => false,
    }
}

/// Asks Claude Code who is logged in, with the folder and the variables of the session that
/// is to be started. It ends with code 1 when nobody is, and says so as well.
pub fn ask_claude(installed: &Installed, session: &Start, account: &Path) -> Heard {
    let mut command = Command::new(&installed.program);
    command
        .args(&installed.first_arguments)
        .args(["auth", "status", "--json"])
        .current_dir(&session.folder)
        .env_clear()
        .envs(session.variables.iter().map(|(name, value)| (name, value)));
    without_console(&mut command);
    match ended_with(command, PATIENCE) {
        Ok((_, text)) => Heard::claude(&String::from_utf8_lossy(&text), account),
        Err(_) => Heard::nothing(),
    }
}

/// A login as the screen shows it. A part that the client did not show is `None`.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Face {
    pub way: Way,
    pub email: Option<String>,
    pub organisation: Option<String>,
    pub plan: Option<String>,
}

impl Face {
    fn of(record: &Confirmed) -> Self {
        let shown = record.login().shown();
        Self {
            way: shown.way,
            email: shown.email,
            organisation: shown.organisation,
            plan: shown.plan,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Say {
    GoOn,
    Ask,
    Hold,
}

/// What came out of a check, for the screen and for whoever asks later how a session stands.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    pub say: Say,
    /// The name under which the README of `desk-accounts` keeps the words, or `other-folder`.
    pub code: &'static str,
    /// When, in milliseconds. It also tells one check from another.
    pub at: i64,
    pub now: Option<Face>,
    pub confirmed: Option<Face>,
    /// The account with which the session began.
    pub first: Option<Face>,
    /// The names of the variables by which somebody else could pay.
    pub payers: Vec<&'static str>,
    /// It is not known with which account the session began: it is older than this check, or
    /// its client did not say.
    pub first_unknown: bool,
    /// The user has answered: `true` for this session only, `false` that it is not the one.
    pub answered: Option<bool>,
    /// Its conversation outside a terminal was open at that moment.
    pub open: bool,
    /// Another account of Project Desk for which the user has confirmed this same login. Said
    /// where he is asked for the first time: a browser that is still logged in gives the earlier
    /// login to a new folder.
    pub also: Option<String>,
    /// Why a session with a model of another maker does not start. Of a login it is nothing.
    pub held: Option<Held>,
    /// What the library answered, for the mark of the session. Not for the page.
    #[serde(skip)]
    pub answer: Answer,
}

impl Seen {
    /// Of a session that is paid with a key: there is no login to be shown.
    pub fn of_a_key(at: i64, held: Option<Held>) -> Self {
        Self {
            say: if held.is_none() { Say::GoOn } else { Say::Hold },
            code: "other-model",
            at,
            now: None,
            confirmed: None,
            first: None,
            payers: vec![],
            first_unknown: false,
            answered: None,
            open: false,
            also: None,
            held,
            answer: Answer {
                finding: Finding::Same {
                    plan_changed: false,
                },
                payers: vec![],
                new_session: false,
                unknown: vec![],
            },
        }
    }

    /// What the mark of the session is told. The window decides more than the library: a
    /// "yes" of the user lets a session work, and an answer about a strange folder does not.
    pub fn told(&self) -> Answer {
        let finding = match (self.say, self.answer.verdict()) {
            (Say::GoOn, Verdict::Ask | Verdict::Hold) => Finding::Same {
                plan_changed: false,
            },
            // The library has no word for this one. Its words for this finding only ask the
            // user to look at the account.
            (Say::Ask | Say::Hold, Verdict::GoOn) => Finding::NotEnough(vec![]),
            _ => return self.answer.clone(),
        };
        Answer {
            finding,
            payers: vec![],
            new_session: false,
            unknown: vec![],
        }
    }
}

/// What is kept about an account of Project Desk.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub profile: String,
    pub confirmed: Option<Face>,
    pub confirmed_at: Option<i64>,
    pub last_check: Option<i64>,
}

/// Nobody logs in in OpenCode, so there is nothing to be compared.
fn of_the_library(client: Client) -> Result<desk_accounts::Client, DeskError> {
    match client {
        Client::ClaudeCode => Ok(desk_accounts::Client::ClaudeCode),
        Client::Codex => Ok(desk_accounts::Client::Codex),
        Client::OpenCode => Err(DeskError::ProgramOfAnotherProfile),
    }
}

/// A record that cannot be read is no record.
fn record(text: Option<String>) -> Option<Confirmed> {
    Confirmed::from_text(&text?).ok()
}

impl Projects {
    /// Decides whether this session may work with the account that was heard. `names` are the
    /// variables that its program gets.
    pub fn weigh(
        &self,
        session: i64,
        heard: &Heard,
        names: &[String],
        at: i64,
    ) -> Result<Seen, DeskError> {
        type Row = (String, Option<String>, bool, Option<String>);
        let (profile, first, started, confirmed): Row = self
            .db
            .query_row(
                "SELECT s.profile, s.first_account, s.started_at IS NOT NULL, a.confirmed
                 FROM sessions s LEFT JOIN accounts a ON a.profile = s.profile WHERE s.id = ?1",
                [session],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?
            .ok_or(DeskError::UnknownSession)?;
        let client = self.profile(&profile)?.client;
        let asked = of_the_library(client)?;
        self.db.execute(
            "INSERT INTO accounts (profile, last_check) VALUES (?1, ?2)
             ON CONFLICT (profile) DO UPDATE SET last_check = ?2",
            params![profile, at],
        )?;

        let began = first.is_some() || started;
        let (confirmed, first) = (record(confirmed), record(first));
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let answer_for = |session| {
            check(&Question {
                client: asked,
                confirmed: confirmed.as_ref(),
                now: &heard.now,
                variables: &names,
                session,
            })
        };
        let new = answer_for(Session::New);
        // A new session is the way only when it could work: not with somebody who is not
        // the confirmed one either.
        let answer = if began && !matches!(new.finding, Finding::Other(_)) {
            answer_for(Session::Open(first.as_ref()))
        } else {
            new
        };
        let (say, code) = match answer.verdict() {
            // Nothing it says is about the account of this session.
            _ if heard.elsewhere => (Say::Hold, "other-folder"),
            Verdict::GoOn => (Say::GoOn, answer.code()),
            Verdict::Ask => (Say::Ask, answer.code()),
            Verdict::Hold => (Say::Hold, answer.code()),
        };
        let also = match answer.finding {
            Finding::NeverConfirmed => self.confirmed_for(client, &heard.now)?,
            _ => None,
        };
        let no_first = |gaps: &Vec<Gap>| gaps.contains(&Gap::FirstAccount);
        Ok(Seen {
            say,
            code,
            at,
            now: Confirmed::new(&heard.now, at).as_ref().map(Face::of),
            confirmed: confirmed.as_ref().map(Face::of),
            first: first.as_ref().map(Face::of),
            payers: answer.payers.iter().map(|p| p.name).collect(),
            first_unknown: matches!(&answer.finding, Finding::NotEnough(gaps) if no_first(gaps)),
            answered: None,
            open: false,
            also,
            held: None,
            answer,
        })
    }

    /// Whether this login is the one that the user confirmed for the account, asked outside a session.
    /// `names` are the variables that its program got.
    pub fn is_the_confirmed(
        &self,
        profile: &str,
        heard: &Heard,
        names: &[String],
    ) -> Result<bool, DeskError> {
        let client = self.profile(profile)?.client;
        let confirmed: Option<Option<String>> = self
            .db
            .query_row(
                "SELECT confirmed FROM accounts WHERE profile = ?1",
                [profile],
                |row| row.get(0),
            )
            .optional()?;
        let confirmed = record(confirmed.flatten());
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let answer = check(&Question {
            client: of_the_library(client)?,
            confirmed: confirmed.as_ref(),
            now: &heard.now,
            variables: &names,
            session: Session::New,
        });
        Ok(!heard.elsewhere && answer.verdict() == Verdict::GoOn)
    }

    /// The account of this program for which the user has confirmed exactly this login.
    fn confirmed_for(&self, client: Client, now: &Now) -> Result<Option<String>, DeskError> {
        let asked = of_the_library(client)?;
        for account in self.profiles()?.into_iter().filter(|p| p.client == client) {
            let text = self
                .db
                .query_row(
                    "SELECT confirmed FROM accounts WHERE profile = ?1",
                    [&account.id],
                    |row| row.get(0),
                )
                .optional()?
                .flatten();
            let same = record(text).is_some_and(|confirmed| {
                let answer = check(&Question {
                    client: asked,
                    confirmed: Some(&confirmed),
                    now,
                    variables: &[],
                    session: Session::New,
                });
                matches!(answer.finding, Finding::Same { .. })
            });
            if same {
                return Ok(Some(account.label));
            }
        }
        Ok(None)
    }

    /// The user said that the official screen of the client shows the right account. A
    /// record that is there already is never replaced.
    pub fn confirm(&self, profile: &str, now: &Now, at: i64) -> Result<(), DeskError> {
        if let Some(record) = Confirmed::new(now, at) {
            self.db.execute(
                "INSERT INTO accounts (profile, confirmed) VALUES (?1, ?2)
                 ON CONFLICT (profile) DO UPDATE SET confirmed = coalesce(confirmed, ?2)",
                params![profile, record.to_text()],
            )?;
        }
        Ok(())
    }

    /// The program of the session starts with this login. The first one stays with it.
    pub fn began_with(&self, session: i64, now: &Now, at: i64) -> Result<(), DeskError> {
        if let Some(record) = Confirmed::new(now, at) {
            self.db.execute(
                "UPDATE sessions SET first_account = coalesce(first_account, ?2) WHERE id = ?1",
                params![session, record.to_text()],
            )?;
        }
        Ok(())
    }

    /// The next check asks the user again. The sessions keep the account they began with.
    pub fn forget_account(&self, profile: &str) -> Result<(), DeskError> {
        self.db.execute(
            "UPDATE accounts SET confirmed = NULL WHERE profile = ?1",
            [profile],
        )?;
        Ok(())
    }

    pub fn accounts(&self) -> Result<Vec<Account>, DeskError> {
        self.profiles()?
            .into_iter()
            .map(|p| {
                type Row = (Option<String>, Option<i64>);
                let (confirmed, last_check): Row = self
                    .db
                    .query_row(
                        "SELECT confirmed, last_check FROM accounts WHERE profile = ?1",
                        [&p.id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?
                    .unwrap_or_default();
                let confirmed = record(confirmed);
                Ok(Account {
                    profile: p.id,
                    confirmed: confirmed.as_ref().map(Face::of),
                    confirmed_at: confirmed.map(|c| c.at()),
                    last_check,
                })
            })
            .collect()
    }

    /// The account to which this session belongs.
    pub fn profile_of(&self, session: i64) -> Result<String, DeskError> {
        self.db
            .query_row(
                "SELECT profile FROM sessions WHERE id = ?1",
                [session],
                |r| r.get(0),
            )
            .optional()?
            .ok_or(DeskError::UnknownSession)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    /// The mark says what the window decided, also where that is more than the library said.
    #[test]
    fn the_mark_is_told_what_was_decided() {
        let seen = |say, finding| Seen {
            say,
            code: "made-up",
            at: 0,
            now: None,
            confirmed: None,
            first: None,
            payers: vec![],
            first_unknown: false,
            answered: None,
            open: false,
            also: None,
            held: None,
            answer: Answer {
                finding,
                payers: vec![],
                new_session: false,
                unknown: vec![],
            },
        };
        let same = || Finding::Same {
            plan_changed: false,
        };
        // The user said yes, for this session only.
        let told = seen(Say::GoOn, Finding::NotEnough(vec![])).told();
        assert_eq!(told.verdict(), Verdict::GoOn);
        // The answer was good, about the folder of somebody else.
        let told = seen(Say::Hold, same()).told();
        assert_eq!(told.verdict(), Verdict::Ask);
        for (say, finding) in [
            (Say::GoOn, same()),
            (Say::Ask, Finding::NeverConfirmed),
            (Say::Hold, Finding::LoggedOut),
            (Say::Hold, Finding::Other(vec![])),
        ] {
            let seen = seen(say, finding);
            assert_eq!(seen.told(), seen.answer);
        }
    }

    /// For what is asked with no session. A login that says less than the confirmed one is not it.
    #[test]
    fn only_the_confirmed_login_is_taken_for_it_outside_a_session() {
        let place = tempfile::tempdir().unwrap();
        let p = Projects::open(place.path()).unwrap();
        let heard = |email: &str| {
            Heard::codex(&format!(
                r#"{{"account":{{"type":"chatgpt","email":"{email}","planType":"pro","workspaceName":"X"}},"requiresOpenaiAuth":true}}"#
            ))
        };
        let is = |heard: &Heard| p.is_the_confirmed("codex-work", heard, &[]).unwrap();
        let ana = heard("ana@example.com");
        assert!(!is(&ana), "nobody was confirmed");
        p.confirm("codex-work", &ana.now, 1).unwrap();
        assert!(is(&ana));
        let elsewhere = Heard {
            elsewhere: true,
            ..ana.clone()
        };
        let out = Heard::codex(r#"{"account":null,"requiresOpenaiAuth":true}"#);
        for other in [heard("b@example.com"), elsewhere, out, Heard::nothing()] {
            assert!(!is(&other), "{other:?}");
        }
        assert!(p.is_the_confirmed("nobody", &ana, &[]).is_err());
    }

    #[test]
    fn the_first_question_says_when_the_login_is_confirmed_for_another_account() {
        let place = tempfile::tempdir().unwrap();
        let [data, folder] = ["данни", "Сайт"].map(|n| place.path().join(n));
        for f in [&data, &folder] {
            std::fs::create_dir(f).unwrap();
        }
        let store = Store { root: data.clone() };
        let p = Projects::open(&data).unwrap();
        let project = p.add(&folder).unwrap();
        let new = p.add_profile(&store, Client::Codex, "Нов", true).unwrap();
        let session = |profile: &str| {
            p.db.execute(
                "INSERT INTO sessions (project_id, program, profile, folder, name, used_at)
                 VALUES (?1, 'x', ?2, 'x', 'x', 1)",
                params![project, profile],
            )
            .unwrap();
            p.db.last_insert_rowid()
        };
        let (first, later) = (session("codex-work"), session(&new));
        let heard = |email: &str| {
            Heard::codex(&format!(
                r#"{{"account":{{"type":"chatgpt","email":"{email}","planType":"pro","workspaceName":"X"}},"requiresOpenaiAuth":true}}"#
            ))
        };
        let also = |session, email| {
            let seen = p.weigh(session, &heard(email), &[], 1).unwrap();
            (seen.code, seen.also)
        };
        const ANA: &str = "ana@example.com";
        assert_eq!(also(first, ANA), ("never-confirmed", None));
        p.confirm("codex-work", &heard(ANA).now, 1).unwrap();
        assert_eq!(also(first, ANA), ("same", None), "its own is not another");
        let work = || Some("Codex · Служебен".to_string());
        assert_eq!(also(later, ANA), ("never-confirmed", work()));
        assert_eq!(also(later, "b@example.com"), ("never-confirmed", None));
        // Also while that one is off the list. And the user may still say yes.
        p.take_off("codex-work").unwrap();
        assert_eq!(also(later, ANA), ("never-confirmed", work()));
        p.confirm(&new, &heard(ANA).now, 1).unwrap();
        assert_eq!(also(later, ANA), ("same", None));
    }
}
