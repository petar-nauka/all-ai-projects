//! From the events to the states. No Windows and no clock of its own, so that every order
//! of events can be tried.

use crate::message::Passed;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// What a session is doing, as far as Claude Code has said it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum State {
    /// Nothing was heard yet. That its process is alive says nothing.
    #[default]
    NotKnown,
    /// Open, and nothing was asked of it yet.
    Ready,
    Works,
    /// For the person.
    Waits {
        what: For,
        /// How many more wait behind this one.
        more: usize,
    },
    /// The turn is over and the next word is the person's.
    Over {
        how: End,
        /// Tasks that go on by themselves. When one ends, the session may work again.
        background: usize,
    },
    /// The turn ended with an error. The kind, in the word of Claude Code.
    Failed {
        why: String,
    },
    /// The word of Claude Code for it. None when the process ended without one.
    Ended {
        why: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum For {
    /// To use this tool. The name is not known when only a notice came.
    Permission { tool: Option<String> },
    /// A question with choices.
    Answer,
    /// To approve a plan.
    Plan,
    /// A question of an MCP server.
    Server,
    /// Claude Code says only that it needs the person.
    Something,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Done,
    /// By the person.
    Interrupted,
    /// Its end was not told, but Claude Code has said since then that it is idle. An
    /// interruption looks so in versions that have no event for it.
    Unsaid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    pub state: State,
    /// When this state began, and when anything was last heard.
    pub since: SystemTime,
    pub heard: Option<SystemTime>,
    /// The number of the conversation. It can change while the process goes on, as after
    /// `/clear`: the last one is the one to return to.
    pub conversation: Option<String>,
    pub folder: Option<String>,
    /// The model that was asked in the last turn that has ended: the answer can name another. Older versions of Claude Code do not say it.
    pub model: Option<String>,
}

/// One start of Claude Code. It stays the same when the number of the conversation changes.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Ticket(pub(crate) String);

impl std::fmt::Debug for Ticket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Whoever knows it can speak for the session, so it stays out of every log.
        f.write_str("Ticket")
    }
}

/// The new standing of one session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub ticket: Ticket,
    pub standing: Standing,
}

/// What did not become a state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Counts {
    /// Events of a session that was not started here.
    pub strangers: u64,
    /// Lines that are no event.
    pub invalid: u64,
    /// Events that are not known, by name.
    pub unknown: BTreeMap<String, u64>,
    /// The last of them, as they were passed on.
    pub kept: VecDeque<String>,
}

/// How many files of one start are remembered, the last ones.
const FILES: usize = 200;
/// How many unknown events are kept whole.
const KEPT: usize = 100;

struct Session {
    /// Of the conversation itself, whatever waits.
    main: State,
    /// What waits, the oldest first, with the helper agent that asked.
    waits: Vec<(Option<String>, For)>,
    standing: Standing,
    /// Each file once, with when it was written last, that one at the end.
    wrote: VecDeque<(SystemTime, PathBuf)>,
}

#[derive(Default)]
pub(crate) struct Board {
    sessions: HashMap<String, Session>,
    counts: Counts,
}

impl Board {
    pub fn expect(&mut self, ticket: &str, conversation: Option<&str>, now: SystemTime) {
        let standing = Standing {
            state: State::NotKnown,
            since: now,
            heard: None,
            conversation: conversation.map(Into::into),
            folder: None,
            model: None,
        };
        let session =
            Session { main: State::NotKnown, waits: vec![], standing, wrote: VecDeque::new() };
        self.sessions.insert(ticket.into(), session);
    }

    pub fn forget(&mut self, ticket: &str) {
        self.sessions.remove(ticket);
    }

    /// Whether this start was made here. One that was not is counted.
    pub fn knows(&mut self, ticket: &str) -> bool {
        let known = self.sessions.contains_key(ticket);
        self.counts.strangers += u64::from(!known);
        known
    }

    pub fn standing(&self, ticket: &str) -> Option<Standing> {
        self.sessions.get(ticket).map(|s| s.standing.clone())
    }

    pub fn wrote(&self, ticket: &str, since: SystemTime) -> Vec<PathBuf> {
        let all = self.sessions.get(ticket).map(|session| &session.wrote);
        let since = all.into_iter().flatten().filter(|(at, _)| *at >= since);
        since.map(|(_, file)| file.clone()).collect()
    }

    pub fn counts(&self) -> &Counts {
        &self.counts
    }

    /// The process is gone. If Claude Code said so itself, its word stays.
    pub fn ended(&mut self, ticket: &str, now: SystemTime) -> Option<Change> {
        let session = self.sessions.get_mut(ticket)?;
        if !matches!(session.main, State::Ended { .. }) {
            session.main = State::Ended { why: None };
        }
        session.waits.clear();
        session.settle(now).then(|| session.change(ticket))
    }

    pub fn take(&mut self, line: &str, now: SystemTime) -> Option<Change> {
        let Some(passed) = Passed::read(line) else {
            self.counts.invalid += 1;
            return None;
        };
        let Some(session) = self.sessions.get_mut(&passed.ticket) else {
            self.counts.strangers += 1;
            return None;
        };
        if !session.take(&passed) {
            let name = match (&*passed.event, &passed.why) {
                ("Notification", Some(why)) => format!("Notification {why}"),
                _ => passed.event.clone(),
            };
            *self.counts.unknown.entry(name).or_default() += 1;
            self.counts.kept.push_back(line.into());
            if self.counts.kept.len() > KEPT {
                self.counts.kept.pop_front();
            }
        }
        session.standing.heard = Some(now);
        for file in &passed.wrote {
            // One without its folder is written from the folder of the program.
            let file = Path::new(&passed.folder).join(file);
            session.wrote.retain(|(_, known)| *known != file);
            session.wrote.push_back((now, file));
            if session.wrote.len() > FILES {
                session.wrote.pop_front();
            }
        }
        let mut changed = session.settle(now);
        // A helper agent has the number of the conversation too; its folder can be another.
        if passed.helper.is_none() {
            let (conversation, folder) = (Some(passed.conversation), Some(passed.folder));
            changed |= session.standing.conversation != conversation;
            session.standing.conversation = conversation;
            session.standing.folder = folder;
            if passed.model.is_some() {
                changed |= session.standing.model != passed.model;
                session.standing.model = passed.model;
            }
        }
        changed.then(|| session.change(&passed.ticket))
    }
}

impl Session {
    fn change(&self, ticket: &str) -> Change {
        Change { ticket: Ticket(ticket.into()), standing: self.standing.clone() }
    }

    /// Whether the state is another one now.
    fn settle(&mut self, now: SystemTime) -> bool {
        let state = match self.waits.first() {
            Some((_, what)) => State::Waits { what: what.clone(), more: self.waits.len() - 1 },
            None => self.main.clone(),
        };
        let changed = state != self.standing.state;
        if changed {
            self.standing.state = state;
            self.standing.since = now;
        }
        changed
    }

    /// The conversation itself has moved on, so nothing of its own waits any more.
    fn main(&mut self, state: State) {
        self.main = state;
        self.answered(None);
    }

    /// What this one asked for is settled, one way or the other.
    fn answered(&mut self, helper: Option<&str>) {
        self.waits.retain(|(who, _)| who.as_deref() != helper);
    }

    fn wait(&mut self, helper: Option<&str>, what: For) {
        if helper.is_none() {
            self.main = State::Works;
        }
        self.waits.push((helper.map(Into::into), what));
    }

    /// False for an event that is not known.
    fn take(&mut self, passed: &Passed) -> bool {
        let helper = passed.helper.as_deref();
        let why = passed.why.as_deref();
        let event = passed.event.as_str();
        if matches!(self.main, State::Ended { .. }) && event != "SessionStart" {
            // Late, from a program that ran beside the last one.
            return crate::settings::EVENTS.iter().any(|(e, _)| *e == event)
                || event == "Interrupt";
        }
        match event {
            // In the middle of a turn, when the memory of the conversation was made shorter.
            "SessionStart" if why == Some("compact") => {}
            "SessionStart" => {
                self.main = State::Ready;
                self.waits.clear();
            }
            "UserPromptSubmit" => {
                self.main(State::Works);
                // The person could write, so no question is open on the screen. Claude Code
                // also writes to itself, when a task ends; that says nothing about it.
                if matches!(why, None | Some("user")) {
                    self.waits.clear();
                }
            }
            "PreToolUse" | "PermissionRequest" => {
                let what = match passed.tool.as_deref() {
                    Some("AskUserQuestion") => For::Answer,
                    Some("ExitPlanMode") => For::Plan,
                    // Asked for only with those two tools. Another one asks nothing yet.
                    _ if event == "PreToolUse" => return true,
                    tool => For::Permission { tool: tool.map(Into::into) },
                };
                let same = (passed.helper.clone(), what);
                // The two tools can come with both events.
                let twice = matches!(same.1, For::Answer | For::Plan) && self.waits.contains(&same);
                if !twice {
                    self.wait(helper, same.1);
                }
            }
            "PostToolBatch" if helper.is_none() => self.main(State::Works),
            "PostToolBatch" | "SubagentStop" => self.answered(helper),
            "PostToolUseFailure" if passed.interrupted && helper.is_none() => {
                self.main(State::Over { how: End::Interrupted, background: 0 });
            }
            "PostToolUseFailure" => {}
            "Elicitation" => self.wait(helper, For::Server),
            "ElicitationResult" => {
                self.waits.retain(|(who, what)| who.as_deref() != helper || *what != For::Server);
            }
            "Notification" => return self.notice(why),
            "Stop" => self
                .main(State::Over { how: End::Done, background: passed.background.unwrap_or(0) }),
            "StopFailure" => {
                self.main(State::Failed { why: why.unwrap_or("unknown").into() });
            }
            "Interrupt" => {
                self.main = State::Over { how: End::Interrupted, background: 0 };
                self.waits.clear();
            }
            "SessionEnd" => {
                self.waits.clear();
                self.main = match why {
                    // Another conversation begins in the same process.
                    Some("clear" | "resume") => State::Ready,
                    _ => State::Ended { why: why.map(Into::into) },
                };
            }
            _ => return false,
        }
        true
    }

    /// Notices come late, so they only fill in what no event has said.
    fn notice(&mut self, kind: Option<&str>) -> bool {
        let what = match kind {
            Some("permission_prompt" | "worker_permission_prompt") => {
                For::Permission { tool: None }
            }
            Some("elicitation_dialog" | "elicitation_url_dialog") => For::Server,
            Some("agent_needs_input") => For::Something,
            Some("idle_prompt") => {
                if !self.waits.is_empty() || self.main == State::Works {
                    self.waits.clear();
                    self.main = State::Over { how: End::Unsaid, background: 0 };
                }
                return true;
            }
            Some(
                "elicitation_complete"
                | "elicitation_response"
                | "auth_success"
                | "agent_completed"
                | "quota_auto_resume_fired"
                | "quota_auto_resume_stale"
                | "quota_auto_resume_disabled"
                | "plugin_notification"
                | "push_notification"
                | "computer_use_enter"
                | "computer_use_exit"
                | "model_refusal_fallback",
            ) => return true,
            _ => return false,
        };
        if self.waits.is_empty() {
            self.waits.push((None, what));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// One session, and events given one second apart.
    struct Told {
        board: Board,
        seconds: u64,
    }

    impl Told {
        fn new() -> Self {
            let mut board = Board::default();
            board.expect("t", Some("first"), SystemTime::UNIX_EPOCH);
            Self { board, seconds: 0 }
        }

        fn give(&mut self, passed: Passed) -> Option<Change> {
            self.seconds += 1;
            let now = SystemTime::UNIX_EPOCH + Duration::from_secs(self.seconds);
            self.board.take(&serde_json::to_string(&passed).unwrap(), now)
        }

        /// `event`, `event:word` or `event(tool)`, with `helper/` before it for a helper.
        fn say(&mut self, text: &str) -> State {
            let (helper, text) = match text.split_once('/') {
                Some((helper, rest)) => (Some(helper.to_owned()), rest),
                None => (None, text),
            };
            let (text, tool) = match text.split_once('(') {
                Some((event, tool)) => (event, Some(tool.trim_end_matches(')').to_owned())),
                None => (text, None),
            };
            let (event, why) = match text.split_once(':') {
                Some((event, why)) => (event, Some(why.to_owned())),
                None => (text, None),
            };
            self.give(Passed { event: event.into(), helper, tool, why, ..plain() });
            self.state()
        }

        fn state(&self) -> State {
            self.board.standing("t").unwrap().state
        }
    }

    fn plain() -> Passed {
        let folder = r"C:\p".into();
        Passed { ticket: "t".into(), conversation: "first".into(), folder, ..Default::default() }
    }

    fn permission(tool: &str, more: usize) -> State {
        State::Waits { what: For::Permission { tool: Some(tool.into()) }, more }
    }

    fn over(how: End) -> State {
        State::Over { how, background: 0 }
    }

    #[test]
    fn silence_is_not_known_and_never_work() {
        assert_eq!(Told::new().state(), State::NotKnown);
    }

    #[test]
    fn a_turn_with_a_permission() {
        let mut told = Told::new();
        assert_eq!(told.say("SessionStart:startup"), State::Ready);
        assert_eq!(told.say("UserPromptSubmit:user"), State::Works);
        assert_eq!(told.say("PermissionRequest(Bash)"), permission("Bash", 0));
        assert_eq!(told.say("Notification:permission_prompt"), permission("Bash", 0));
        assert_eq!(told.say("PostToolBatch"), State::Works);
        assert_eq!(told.say("Stop"), over(End::Done));
        assert_eq!(told.say("Notification:idle_prompt"), over(End::Done));
        assert_eq!(
            told.say("SessionEnd:prompt_input_exit"),
            State::Ended { why: Some("prompt_input_exit".into()) }
        );
    }

    #[test]
    fn two_requests_of_one_step_are_counted() {
        let mut told = Told::new();
        told.say("PermissionRequest(Bash)");
        assert_eq!(told.say("PermissionRequest(Edit)"), permission("Bash", 1));
        assert_eq!(told.say("PostToolBatch"), State::Works);
    }

    #[test]
    fn a_question_and_a_plan_are_said_once_though_two_events_come() {
        for (tool, what) in [("AskUserQuestion", For::Answer), ("ExitPlanMode", For::Plan)] {
            let mut told = Told::new();
            let waits = State::Waits { what, more: 0 };
            assert_eq!(told.say(&format!("PreToolUse({tool})")), waits);
            assert_eq!(told.say(&format!("PermissionRequest({tool})")), waits);
            assert_eq!(told.say("PostToolBatch"), State::Works);
        }
        // Any other tool that is about to run asks nothing.
        assert_eq!(Told::new().say("PreToolUse(Bash)"), State::NotKnown);
    }

    #[test]
    fn helpers_ask_for_themselves() {
        let mut told = Told::new();
        told.say("UserPromptSubmit:user");
        assert_eq!(told.say("a/PermissionRequest(Bash)"), permission("Bash", 0));
        // Another helper and the conversation itself go on; the first still waits.
        assert_eq!(told.say("b/PostToolBatch"), permission("Bash", 0));
        assert_eq!(told.say("PostToolBatch"), permission("Bash", 0));
        assert_eq!(told.say("Stop"), permission("Bash", 0));
        // Its answer shows what is under it.
        assert_eq!(told.say("a/PostToolBatch"), over(End::Done));
        told.say("a/PermissionRequest(Bash)");
        assert_eq!(told.say("a/SubagentStop"), over(End::Done));
        // A helper is not the conversation: its work does not make that work.
        assert_eq!(told.say("a/PostToolBatch"), over(End::Done));
        assert_eq!(told.say("a/PostToolUseFailure"), over(End::Done));
    }

    #[test]
    fn a_new_word_of_the_person_ends_every_waiting() {
        let mut told = Told::new();
        told.say("a/PermissionRequest(Bash)");
        assert_eq!(told.say("UserPromptSubmit:system"), permission("Bash", 0));
        assert_eq!(told.say("UserPromptSubmit:user"), State::Works);
    }

    #[test]
    fn an_interruption_is_seen_as_well_as_the_version_allows() {
        // 2.1.335 and later say it.
        let mut told = Told::new();
        told.say("PermissionRequest(Bash)");
        assert_eq!(told.say("Interrupt:permission_denied"), over(End::Interrupted));
        // An earlier one says it only for a tool that ran.
        let mut told = Told::new();
        told.say("UserPromptSubmit");
        assert_eq!(told.say("PostToolUseFailure"), State::Works);
        told.give(Passed { event: "PostToolUseFailure".into(), interrupted: true, ..plain() });
        assert_eq!(told.state(), over(End::Interrupted));
        // Else only the notice that it is idle.
        for before in ["UserPromptSubmit", "PermissionRequest(Bash)"] {
            let mut told = Told::new();
            told.say(before);
            assert_eq!(told.say("Notification:idle_prompt"), over(End::Unsaid));
        }
    }

    #[test]
    fn failures_and_what_goes_on_after_a_turn() {
        let mut told = Told::new();
        told.say("PermissionRequest(Bash)");
        assert_eq!(told.say("StopFailure:rate_limit"), State::Failed { why: "rate_limit".into() });
        assert_eq!(
            told.say("Notification:idle_prompt"),
            State::Failed { why: "rate_limit".into() }
        );
        assert_eq!(told.say("StopFailure"), State::Failed { why: "unknown".into() });
        told.give(Passed { event: "Stop".into(), background: Some(2), ..plain() });
        assert_eq!(told.state(), State::Over { how: End::Done, background: 2 });
    }

    #[test]
    fn the_model_is_the_one_of_the_last_turn_and_not_of_a_helper() {
        let mut told = Told::new();
        let model = |told: &Told| told.board.standing("t").unwrap().model;
        let stop =
            |model: &str| Passed { event: "Stop".into(), model: Some(model.into()), ..plain() };
        told.say("UserPromptSubmit");
        assert_eq!(model(&told), None);
        told.give(stop("glm-5.4"));
        assert_eq!(model(&told).as_deref(), Some("glm-5.4"));
        // One that does not say it, and one of a helper.
        told.say("Stop");
        told.give(Passed { helper: Some("a1".into()), ..stop("small") });
        assert_eq!(model(&told).as_deref(), Some("glm-5.4"));
        told.give(stop("hf.co/maker/name:4b"));
        assert_eq!(model(&told).as_deref(), Some("hf.co/maker/name:4b"));
        told.give(stop("a sentence"));
        assert_eq!(told.board.counts().invalid, 1);
        assert_eq!(model(&told).as_deref(), Some("hf.co/maker/name:4b"));
    }

    #[test]
    fn servers_ask_too() {
        let mut told = Told::new();
        told.say("UserPromptSubmit");
        let waits = State::Waits { what: For::Server, more: 0 };
        assert_eq!(told.say("Elicitation"), waits);
        assert_eq!(told.say("ElicitationResult"), State::Works);
        assert_eq!(told.say("Notification:elicitation_dialog"), waits);
    }

    #[test]
    fn a_notice_fills_in_what_no_event_said() {
        let mut told = Told::new();
        told.say("UserPromptSubmit");
        let waits = State::Waits { what: For::Permission { tool: None }, more: 0 };
        assert_eq!(told.say("Notification:permission_prompt"), waits);
        assert_eq!(told.say("PostToolBatch"), State::Works);
        told.say("Stop");
        let waits = State::Waits { what: For::Something, more: 0 };
        assert_eq!(told.say("Notification:agent_needs_input"), waits);
    }

    #[test]
    fn a_shorter_memory_changes_nothing_and_a_new_conversation_does() {
        let mut told = Told::new();
        told.say("UserPromptSubmit");
        assert_eq!(told.say("SessionStart:compact"), State::Works);
        assert_eq!(told.say("SessionEnd:clear"), State::Ready);
        let second = Passed {
            event: "SessionStart".into(),
            conversation: "second".into(),
            why: Some("clear".into()),
            ..plain()
        };
        // The state is the same, but the number to return to is not, and that is told.
        let change = told.give(second).unwrap();
        assert_eq!(change.standing.conversation.as_deref(), Some("second"));
        assert_eq!(change.standing.state, State::Ready);
    }

    #[test]
    fn the_end_is_the_end() {
        let mut told = Told::new();
        told.say("a/PermissionRequest(Bash)");
        let now = SystemTime::UNIX_EPOCH;
        assert!(told.board.ended("t", now).is_some());
        assert_eq!(told.state(), State::Ended { why: None });
        assert!(told.board.ended("t", now).is_none());
        // Late ones of a program that ran beside.
        for late in ["Stop", "UserPromptSubmit", "a/PermissionRequest(Bash)", "Interrupt:user"] {
            assert_eq!(told.say(late), State::Ended { why: None });
        }
        assert!(told.board.counts().unknown.is_empty());
        // The word of Claude Code is not replaced by that of Windows.
        let mut told = Told::new();
        let said = told.say("SessionEnd:logout");
        assert!(told.board.ended("t", now).is_none());
        assert_eq!(told.state(), said);
    }

    #[test]
    fn what_is_not_known_is_kept_and_counted() {
        let mut told = Told::new();
        told.say("UserPromptSubmit");
        for _ in 0..KEPT + 5 {
            assert_eq!(told.say("SomethingNew:odd"), State::Works);
        }
        told.say("Notification:odd");
        let counts = told.board.counts();
        assert_eq!(counts.unknown["SomethingNew"], KEPT as u64 + 5);
        assert_eq!(counts.unknown["Notification odd"], 1);
        assert_eq!(counts.kept.len(), KEPT);
        assert!(counts.kept[0].contains("SomethingNew") && counts.kept[0].contains("odd"));
    }

    #[test]
    fn strangers_and_nonsense_are_counted_and_change_nothing() {
        let mut told = Told::new();
        let before = told.board.standing("t");
        told.give(Passed { ticket: "x".into(), event: "Stop".into(), ..plain() });
        let sentence = Passed { event: "Not a word".into(), ..plain() };
        told.give(sentence);
        let sentence = Some("rm -rf /".into());
        told.give(Passed { event: "Stop".into(), tool: sentence, ..plain() });
        for line in [
            "",
            "{",
            "[]",
            "null",
            r#"{"ticket":"t"}"#,
            r#"{"ticket":"t","event":"Stop","conversation":"c","folder":"f","prompt":"x"}"#,
        ] {
            assert!(told.board.take(line, SystemTime::now()).is_none(), "{line}");
        }
        assert_eq!(told.board.counts().strangers, 1);
        assert_eq!(told.board.counts().invalid, 8);
        assert_eq!(told.board.standing("t"), before);
    }
}
