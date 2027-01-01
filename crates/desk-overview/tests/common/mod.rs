//! Made-up sessions. The words of the sources are built with the types of their libraries.
#![allow(dead_code)]

use desk_accounts as accounts;
use desk_claude_state as claude;
use desk_overview::*;
use desk_tasks as tasks;
use std::time::{Duration, UNIX_EPOCH};

pub use claude::State as Claude;
pub use tasks::State as Task;

pub const NOW: Time = 1_798_329_600_000;

/// Sessions with these numbers, all in one project.
pub fn desk(project: i64, sessions: &[i64]) -> Overview {
    let mut desk = Overview::new();
    desk.set_sessions(places(project, sessions));
    desk
}

pub fn places(project: i64, sessions: &[i64]) -> Vec<Place> {
    let one = |&session| Place { session, project, account: "claude-work".into() };
    sessions.iter().map(one).collect()
}

pub fn standing(state: Claude, at: Time) -> claude::Standing {
    let since = UNIX_EPOCH + Duration::from_millis(at as u64);
    claude::Standing {
        state,
        since,
        heard: Some(since),
        conversation: None,
        folder: None,
        model: None,
    }
}

pub fn permission() -> Claude {
    Claude::Waits { what: claude::For::Permission { tool: Some("Bash".into()) }, more: 0 }
}

pub fn done() -> Claude {
    Claude::Over { how: claude::End::Done, background: 0 }
}

pub fn failed() -> Claude {
    Claude::Failed { why: "rate_limit".into() }
}

pub fn alive(turn: Option<Turn>, waiting: usize, last: Option<LastTurn>) -> Conversation {
    Conversation { server: Server::Alive, turn, waiting, last, why: None }
}

pub const ANA: &str = r#"{"loggedIn":true,"authMethod":"claude.ai","apiProvider":"firstParty","email":"ana@example.com","orgId":"o-1","orgName":"Example Lab","subscriptionType":"team"}"#;

fn check(confirmed: Option<&str>, now: &str, variables: &[&str], open: bool) -> accounts::Answer {
    let first = confirmed
        .map(|text| accounts::Confirmed::new(&accounts::read_claude(text), NOW).expect("a login"));
    accounts::check(&accounts::Question {
        client: accounts::Client::ClaudeCode,
        confirmed: first.as_ref(),
        now: &accounts::read_claude(now),
        variables,
        session: if open {
            accounts::Session::Open(first.as_ref())
        } else {
            accounts::Session::New
        },
    })
}

pub fn right_account() -> accounts::Answer {
    check(Some(ANA), ANA, &[], false)
}

pub fn other_account() -> accounts::Answer {
    check(Some(ANA), &ANA.replace("ana@", "ina@"), &[], false)
}

pub fn never_confirmed() -> accounts::Answer {
    check(None, ANA, &[], false)
}

/// One answer for each code of `desk-accounts`, except "refused", which has no text.
pub fn every_answer() -> Vec<accounts::Answer> {
    vec![
        right_account(),
        check(Some(ANA), &ANA.replace("team", "max"), &[], false),
        never_confirmed(),
        check(Some(ANA), "", &[], false),
        other_account(),
        check(Some(ANA), &ANA.replace("ana@", "ina@"), &[], true),
        check(Some(ANA), r#"{"loggedIn":false}"#, &[], false),
        check(Some(ANA), ANA, &["ANTHROPIC_API_KEY"], false),
    ]
}

pub fn task(number: i64, session: i64, state: Task, at: Time) -> tasks::Task {
    tasks::Task {
        number,
        project: 1,
        name: "Класиране".into(),
        goal: "Промени класирането".into(),
        expected: "Разлики".into(),
        files: vec!["src/search".into()],
        accept: vec!["Тестовете минават".into()],
        depends: vec![],
        given_by: tasks::By::Person,
        worker: tasks::Worker { session, account: "codex-work".into() },
        own_copy: false,
        state,
        handed: false,
        aside: false,
        attempt: 1,
        question: (state == Task::Waiting).then(|| "Да включим ли съвместими продукти?".into()),
        cause: (state == Task::Interrupted).then_some(tasks::Cause::Person),
        failure: (state == Task::Failed).then(|| "src/search/ranking.php".into()),
        note: None,
        outcome: None,
        checked_by: None,
        began: None,
        checks: vec![],
        unfollowed: false,
        changed_at: at,
    }
}

pub fn look(desk: &Overview, session: i64) -> Look {
    desk.mark(session).expect("a session").state.look()
}

pub fn class(desk: &Overview, session: i64) -> Class {
    desk.mark(session).expect("a session").state.class()
}

pub fn words(desk: &Overview, session: i64) -> String {
    desk.mark(session).expect("a session").words()
}

pub fn kind(heard: Heard) -> Option<Kind> {
    heard.notice.map(|notice| notice.kind)
}

pub fn keys(desk: &Overview) -> Vec<String> {
    desk.entries().into_iter().map(|entry| entry.key).collect()
}
