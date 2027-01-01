//! Every word that the window and the notices show for a state, in one place and in both languages. Each is
//! made when it is asked for: whoever keeps one asks again when the language is changed.

use crate::mark::{Class, End, For, Mark, State};
use crate::overview::{Counts, Entry, Group, Kind, Notice, What};
use crate::sources::Diagnostic;
use desk_words::{say, text};

impl State {
    pub fn words(&self) -> String {
        match self {
            State::NotKnown => text("Още не се знае", "Not known yet").into(),
            State::NotStarted => text("Не е пускана", "Not started").into(),
            State::Open => text("Отворена", "Open").into(),
            State::Works => text("Работи", "Working").into(),
            State::Waits { what, more } => {
                let what = what.words();
                let what = if what.is_empty() { what } else { format!(": {what}") };
                let more = if *more > 0 {
                    say!(" (и още {more})", " (and {more} more)")
                } else {
                    String::new()
                };
                say!("Чака те{what}{more}", "Needs you{what}{more}")
            }
            State::Over { how, background } => {
                let how = how.words();
                match background {
                    0 => how.into(),
                    n => say!(
                        "{how}, още работи на заден план: {n}",
                        "{how}, still working in the background: {n}"
                    ),
                }
            }
            State::Failed { why } => match why.as_deref().and_then(reason) {
                Some(why) => say!("Грешка: {why}", "Error: {why}"),
                None => text("Грешка", "Error").into(),
            },
            State::Closed { runs: false } => text("Приключила", "Ended").into(),
            State::Closed { runs: true } => {
                say!("Приключила, програмата още работи", "Ended, the program is still running")
            }
        }
    }
}

impl End {
    pub fn words(self) -> &'static str {
        match self {
            End::Done => text("Готово", "Done"),
            End::Interrupted => text("Спряна от теб", "Stopped by you"),
            End::Broken => text("Прекъсната", "Interrupted"),
            End::Unsaid => text("Спряла", "Stopped"),
        }
    }
}

impl For {
    fn words(&self) -> String {
        match self {
            For::Account { code } => account(code).into(),
            For::Permission { tool: Some(tool) } => {
                say!("разрешение за {tool}", "permission for {tool}")
            }
            For::Permission { tool: None } => text("разрешение", "permission").into(),
            For::Answer => text("отговор", "an answer").into(),
            For::Plan => text("план за одобрение", "a plan to approve").into(),
            For::Server => {
                text("отговор за външен инструмент", "an answer for an external tool").into()
            }
            For::Codex => text("искане от Codex", "a request from Codex").into(),
            For::Task => text("въпрос по задачата", "a question about the task").into(),
            For::Something => String::new(),
        }
    }
}

/// By the codes of `desk-accounts`. The whole explanation is in its README.
fn account(code: &str) -> &'static str {
    match code {
        "never-confirmed" | "not-enough" => text("потвърди акаунта", "confirm the account"),
        "other" => text("влязъл е друг акаунт", "another account is logged in"),
        "new-session" => text("сесията е с друг акаунт", "the session is with another account"),
        "logged-out" => text("никой не е влязъл", "nobody is logged in"),
        "refused" => text("влизането е отказано", "the login was refused"),
        "payer" => {
            text("може да плаща друг акаунт или ключ", "another account or a key may be paying")
        }
        _ => text("провери акаунта", "check the account"),
    }
}

/// The words of Claude Code for a failed turn, and one of ours. Another one is not shown.
fn reason(why: &str) -> Option<&'static str> {
    Some(match why {
        "rate_limit" => text("лимитът е достигнат", "the limit has been reached"),
        "authentication_failed" => text("влизането е отказано", "the login was refused"),
        "oauth_org_not_allowed" => {
            text("организацията не е разрешена", "the organisation is not allowed")
        }
        "account_on_hold" => text("акаунтът е спрян", "the account is on hold"),
        "cloud_credential_error" => {
            text("облачният вход не работи", "the cloud login does not work")
        }
        "billing_error" => text("проблем с плащането", "a problem with the payment"),
        "invalid_request" => text("заявката е отказана", "the request was refused"),
        "model_not_found" => text("моделът не е намерен", "the model was not found"),
        "no_connection" => text("няма връзка с услугата", "no connection to the service"),
        "too_long" => text("разговорът стана твърде дълъг", "the conversation became too long"),
        "no_answer" => text("Codex не отговори", "Codex did not answer"),
        "server_error" => text("грешка в услугата", "an error in the service"),
        "max_output_tokens" => text("отговорът стана твърде дълъг", "the answer became too long"),
        "server_ended" => text("Codex спря неочаквано", "Codex stopped unexpectedly"),
        "opencode_ended" => text("OpenCode спря неочаквано", "OpenCode stopped unexpectedly"),
        "process_ended" => text("Claude Code спря неочаквано", "Claude Code stopped unexpectedly"),
        _ => return None,
    })
}

impl Mark {
    pub fn words(&self) -> String {
        match self.kept {
            None => self.state.words(),
            Some(Class::Works) => text(
                "Още не се знае. Преди затварянето работеше",
                "Not known yet. Before the program was closed it was working",
            )
            .into(),
            Some(Class::Waits) => text(
                "Още не се знае. Преди затварянето те чакаше",
                "Not known yet. Before the program was closed it was waiting for you",
            )
            .into(),
            Some(Class::Open | Class::NotKnown) => text("Още не се знае", "Not known yet").into(),
            Some(Class::Over | Class::Failed | Class::Closed) => {
                say!("{} (отпреди)", "{} (from earlier)", self.state.words())
            }
        }
    }
}

impl Group {
    pub fn words(self) -> &'static str {
        match self {
            Group::Waits => text("Чакат те", "Need you"),
            Group::Failed => text("Грешки", "Errors"),
            Group::Works => text("Работят", "Working"),
            Group::Review => text("Готови за преглед", "Ready for review"),
        }
    }
}

impl Entry {
    pub fn words(&self) -> String {
        match &self.what {
            What::Session { state } if self.kept => {
                say!("{} (отпреди)", "{} (from earlier)", state.words())
            }
            What::Session { state } => state.words(),
            What::TaskReview => text("Резултат за преглед", "A result to review").into(),
            What::TaskFailed => {
                text("Задачата спря с грешка", "The task stopped with an error").into()
            }
            What::TaskInterrupted => text(
                "Задачата беше прекъсната при затварянето",
                "The task was interrupted when the program was closed",
            )
            .into(),
        }
    }
}

impl Notice {
    /// The same word as the mark has.
    pub fn words(&self) -> &'static str {
        match self.kind {
            Kind::Waits => text("Чака те", "Needs you"),
            Kind::Failed => text("Грешка", "Error"),
            Kind::Over(how) => how.words(),
        }
    }

    /// The whole text by default: the project on a line of its own, and under it the session and
    /// the kind of the event.
    pub fn text(&self, project: &str, session: Option<&str>) -> String {
        match session {
            Some(session) => format!("{project}\n{session}: {}", self.words()),
            None => format!("{project}\n{}", self.words()),
        }
    }
}

impl Counts {
    /// For the tab: "" when nothing works and nothing waits.
    pub fn words(&self) -> String {
        let one = |n: usize, what: &str| (n > 0).then(|| format!("{what}: {n}"));
        let both = [
            one(self.works, text("работят", "working")),
            one(self.waits, text("чакат те", "need you")),
        ];
        both.into_iter().flatten().collect::<Vec<_>>().join(" · ")
    }
}

impl Diagnostic {
    pub fn words(&self) -> String {
        say!(
            "Задачи в работа: {} · подадени: {} · живи процеси: {} · в опашката: {}",
            "Tasks in progress: {} · handed over: {} · live processes: {} · in the queue: {}",
            self.in_work,
            self.handed,
            self.processes,
            self.in_queue
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_words::{Language, in_language};

    fn everything() -> Vec<String> {
        let asks = [
            For::Account { code: "other" },
            For::Permission { tool: Some("Bash".into()) },
            For::Permission { tool: None },
            For::Answer,
            For::Plan,
            For::Server,
            For::Codex,
            For::Task,
            For::Something,
        ];
        let ends = [End::Done, End::Interrupted, End::Broken, End::Unsaid];
        let mut states = vec![State::NotKnown, State::NotStarted, State::Open, State::Works];
        states.extend(asks.map(|what| State::Waits { what, more: 2 }));
        states.extend(ends.map(|how| State::Over { how, background: 0 }));
        states.extend(ends.map(|how| State::Over { how, background: 3 }));
        states.push(State::Failed { why: None });
        states.extend([true, false].map(|runs| State::Closed { runs }));
        let mut all: Vec<_> = states.iter().map(State::words).collect();
        let kept = [Class::Works, Class::Waits, Class::Open, Class::Over];
        all.extend(
            kept.map(|kept| Mark { state: State::Works, kept: Some(kept), since: None }.words()),
        );
        all.extend(CODES.map(|code| account(code).into()));
        all.extend(REASONS.map(|why| reason(why).unwrap().into()));
        let groups = [Group::Waits, Group::Failed, Group::Review, Group::Works];
        all.extend(groups.map(|group| group.words().into()));
        all.push(Counts { works: 2, waits: 1, ..Counts::default() }.words());
        all
    }

    const CODES: [&str; 7] =
        ["never-confirmed", "other", "new-session", "logged-out", "refused", "payer", "another"];
    const REASONS: [&str; 15] = [
        "rate_limit",
        "authentication_failed",
        "oauth_org_not_allowed",
        "account_on_hold",
        "cloud_credential_error",
        "billing_error",
        "invalid_request",
        "model_not_found",
        "no_connection",
        "too_long",
        "no_answer",
        "server_error",
        "max_output_tokens",
        "server_ended",
        "process_ended",
    ];

    #[test]
    fn every_word_is_there_in_both_languages() {
        let bulgarian = in_language(Language::Bulgarian, everything);
        let english = in_language(Language::English, everything);
        let cyrillic = |text: &str| text.chars().any(|c| ('\u{400}'..'\u{500}').contains(&c));
        for (one, other) in bulgarian.iter().zip(&english) {
            assert!(cyrillic(one), "{one}");
            assert!(!cyrillic(other) && !other.is_empty(), "{one}: {other}");
        }
    }

    #[test]
    fn a_state_in_english() {
        let said = |state: State| in_language(Language::English, || state.words());
        let asks = For::Permission { tool: Some("Bash".into()) };
        assert_eq!(
            said(State::Waits { what: asks, more: 1 }),
            "Needs you: permission for Bash (and 1 more)"
        );
        assert_eq!(said(State::Waits { what: For::Something, more: 0 }), "Needs you");
        let over = State::Over { how: End::Interrupted, background: 2 };
        assert_eq!(said(over), "Stopped by you, still working in the background: 2");
        let failed = State::Failed { why: Some("model_not_found".into()) };
        assert_eq!(said(failed), "Error: the model was not found");
    }
}
