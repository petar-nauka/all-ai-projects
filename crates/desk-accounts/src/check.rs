//! The decision. A doubt never becomes "the same".

use crate::login::{Confirmed, Login, Way};
use crate::read::{Gap, Now};
use crate::variables::{Payer, payers_among};
use crate::{Client, PAYERS};

/// What the window does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    GoOn,
    /// The user looks at the official screen of the client and confirms.
    Ask,
    /// The session does not work.
    Hold,
}

/// What differs from the confirmed account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    /// The answer is of the other client: a mistake of the caller.
    Client,
    Person,
    Organisation,
    Way,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    /// Never said from the label of the profile: only from what the client showed.
    /// A changed plan is still the same account, and is told.
    Same {
        plan_changed: bool,
    },
    NeverConfirmed,
    Other(Vec<Difference>),
    LoggedOut,
    /// The client refused the login: expired, or taken back.
    Refused,
    NotEnough(Vec<Gap>),
}

/// The session that is asked about.
#[derive(Clone, Copy, Debug)]
pub enum Session<'a> {
    New,
    /// Already open: the account with which it began, as it was kept then.
    Open(Option<&'a Confirmed>),
}

pub struct Question<'a> {
    pub client: Client,
    /// What the user confirmed for this account of Project Desk.
    pub confirmed: Option<&'a Confirmed>,
    /// What the client says now.
    pub now: &'a Now,
    /// The names, never the values, of the variables that the process gets.
    pub variables: &'a [&'a str],
    pub session: Session<'a>,
}

/// Holds nothing personal: its `Debug` may go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub finding: Finding,
    /// Variables that would make another account or a key pay.
    pub payers: Vec<&'static Payer>,
    /// The open session keeps its first account: another account means a new session.
    pub new_session: bool,
    /// Names of fields that the reader did not know. They decided nothing.
    pub unknown: Vec<String>,
}

impl Answer {
    pub fn verdict(&self) -> Verdict {
        match self.finding {
            _ if !self.payers.is_empty() => Verdict::Hold,
            Finding::Same { .. } => Verdict::GoOn,
            Finding::NeverConfirmed | Finding::NotEnough(_) => Verdict::Ask,
            Finding::Other(_) | Finding::LoggedOut | Finding::Refused => Verdict::Hold,
        }
    }

    /// The short name under which the README keeps the words for the window. A variable
    /// that pays comes first: until it is gone, a login changes nothing.
    pub fn code(&self) -> &'static str {
        match self.finding {
            _ if !self.payers.is_empty() => "payer",
            Finding::Other(_) if self.new_session => "new-session",
            Finding::Same { plan_changed: false } => "same",
            Finding::Same { plan_changed: true } => "same-new-plan",
            Finding::NeverConfirmed => "never-confirmed",
            Finding::Other(_) => "other",
            Finding::LoggedOut => "logged-out",
            Finding::Refused => "refused",
            Finding::NotEnough(_) => "not-enough",
        }
    }
}

pub fn check(question: &Question<'_>) -> Answer {
    let mut payers = payers_among(question.client, question.variables);
    let mut answer = Answer {
        finding: Finding::LoggedOut,
        payers: Vec::new(),
        new_session: false,
        unknown: Vec::new(),
    };
    match question.now {
        Now::LoggedOut => {}
        Now::Refused => answer.finding = Finding::Refused,
        Now::Unread(gap) => answer.finding = Finding::NotEnough(vec![*gap]),
        Now::Login(login) if login.client != question.client => {
            answer.finding = Finding::Other(vec![Difference::Client]);
        }
        Now::Login(login) => {
            answer.unknown = login.unknown.clone();
            if login.key_from_variable {
                // The client has the key, even if the caller did not name the variable.
                let key = PAYERS.iter().find(|p| p.name == "ANTHROPIC_API_KEY");
                payers.extend(key.filter(|key| !payers.contains(key)));
            }
            let profile = match question.confirmed {
                None => Finding::NeverConfirmed,
                Some(confirmed) => compare(&confirmed.login, login),
            };
            let session = match question.session {
                Session::New => None,
                Session::Open(None) => Some(Finding::NotEnough(vec![Gap::FirstAccount])),
                Session::Open(Some(first)) => Some(compare(&first.login, login)),
            };
            answer.new_session = matches!(session, Some(Finding::Other(_)));
            answer.finding = match session {
                Some(session) if weight(&session) >= weight(&profile) => session,
                _ => profile,
            };
        }
    }
    answer.payers = payers;
    answer
}

/// Of the two comparisons of an open session the heavier one is the answer.
fn weight(finding: &Finding) -> u8 {
    match finding {
        Finding::Same { plan_changed: false } => 0,
        Finding::Same { plan_changed: true } => 1,
        Finding::NeverConfirmed => 2,
        Finding::NotEnough(_) => 3,
        Finding::Other(_) | Finding::LoggedOut | Finding::Refused => 4,
    }
}

fn compare(first: &Login, now: &Login) -> Finding {
    if first.client != now.client {
        return Finding::Other(vec![Difference::Client]);
    }
    let mut other = Vec::new();
    let mut gaps = Vec::new();
    for (what, same) in [
        (Difference::Way, same_way(first.way, now.way)),
        (Difference::Person, same_person(first, now)),
        (Difference::Organisation, same_organisation(first, now)),
    ] {
        match same {
            Some(true) => {}
            Some(false) => other.push(what),
            None => gaps.push(Gap::NotShown(what)),
        }
    }
    if first.plan.is_some() && now.plan.is_none() {
        gaps.push(Gap::Plan);
    }
    if !other.is_empty() {
        Finding::Other(other)
    } else if !gaps.is_empty() {
        Finding::NotEnough(gaps)
    } else {
        Finding::Same { plan_changed: first.plan != now.plan }
    }
}

/// `None`: not enough to tell.
fn same_way(first: Way, now: Way) -> Option<bool> {
    if first == Way::Unclear || now == Way::Unclear {
        None
    } else if first != now {
        Some(false)
    } else {
        now.names_an_account().then_some(true)
    }
}

/// The email or the identifier of the person: one that both answers have, and none that
/// differs.
fn same_person(first: &Login, now: &Login) -> Option<bool> {
    let email = both(&first.email, &now.email).map(|(a, b)| a.to_lowercase() == b.to_lowercase());
    let id = both(&first.person_id, &now.person_id).map(|(a, b)| a == b);
    match (email, id) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (None, None) => None,
        _ => Some(true),
    }
}

/// The identifier decides when both answers have it: a name may be changed. A name alone
/// is enough only if there was no identifier when the user confirmed.
fn same_organisation(first: &Login, now: &Login) -> Option<bool> {
    if let Some((a, b)) = both(&first.organisation_id, &now.organisation_id) {
        return Some(a == b);
    }
    match both(&first.organisation, &now.organisation) {
        Some((a, b)) if a != b => Some(false),
        Some(_) if first.organisation_id.is_none() => Some(true),
        _ => None,
    }
}

fn both<'a>(a: &'a Option<String>, b: &'a Option<String>) -> Option<(&'a str, &'a str)> {
    Some((a.as_deref()?, b.as_deref()?))
}
