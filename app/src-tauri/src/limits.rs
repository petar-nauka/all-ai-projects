//! How much of its limits each account has used, for the field under the files. The limits are of the
//! account and not of the session, so any session of it may bring a number: a conversation with
//! Codex or Claude Code, the check of an account of Codex, and Claude Code in a terminal by its
//! status line, when the user has let it. Each number keeps its hour and where it came from.
//!
//! A conversation with Claude Code says by itself only how near a limit is, and for many a plan without a
//! number. So Claude Code is asked for the numbers, in a conversation that runs and has nothing to do:
//! after its greeting and at the end of a turn, when the last answer is some minutes old, and at a press.
//!
//! The last numbers stay in a file for the next start of the program: a percent, its hours and the name of
//! the account in the list, and nothing about who is logged in. They stand with their hour until the
//! first check of that account, and go when it is not the login that the user confirmed. Nothing here is
//! reckoned: what is left is said by the page. Nothing is asked by a clock.

use crate::accounts::read_codex;
use crate::keys::free_for_damaged;
use crate::secret_use::last_on_the_path;
use crate::terminals::{Wanted, wanted};
use crate::{Answered, Desk, text};
use desk_accounts::Now;
use desk_claude_state::{LIMITS_PROGRAM, Used, Window};
use desk_claude_talk::{Of, Usage};
use desk_core::profile::Client;
use desk_core::programs::now_ms;
use desk_words::say;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State};

/// The accounts of Claude Code whose sessions get our status line. Not in the database: it says
/// nothing about a project or a session.
const FILE: &str = "limits-line.json";
/// The last numbers, by account.
const TOLD: &str = "limits-told.json";
/// Several numbers come one after another, and are written once.
const TOGETHER: Duration = Duration::from_millis(500);
fn no_answer() -> &'static str {
    desk_words::text(
        "Последното четене на лимита не успя.",
        "The last reading of the limit failed.",
    )
}
/// An answer of Claude Code that is not older is not asked for again by itself.
const FRESH: Duration = Duration::from_secs(5 * 60);
/// After an answer without a number it is not asked by itself for so long.
const SILENT: Duration = Duration::from_secs(15 * 60);
/// How long an answer may take, before the page says that none has come.
const PATIENCE: Duration = Duration::from_secs(10);
/// Two hours of the same new beginning, in seconds: one is told whole, the other with a part of a second.
const SAME: i64 = 5 * 60;
/// The most rows that an account may have.
const ROWS: usize = 12;

/// Who told a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum From {
    ClaudeTerminal,
    ClaudeTalk,
    Codex,
}

/// Whether a limit is near, when it was told in words and not only as a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Near {
    Far,
    Little,
    Reached,
}

/// One limit, as it was told last.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct One {
    /// How long its window is: 300 are the five hours, 10080 the week. Nothing when not told.
    pub minutes: Option<i64>,
    /// The name of the model whose limit this is. Nothing: it is that of the whole account.
    pub model: Option<String>,
    /// In percent, as it was given. Nothing when no number was told.
    pub used: Option<f64>,
    pub near: Option<Near>,
    /// When it begins anew, in seconds since 1970.
    pub resets_at: Option<i64>,
    /// When it was told, in milliseconds since 1970.
    pub at: i64,
    pub from: From,
}

impl One {
    /// Out of an answer to our question.
    fn of_percent(told: desk_claude_talk::Percent, at: i64) -> Self {
        let (minutes, model) = match told.of {
            Of::FiveHours => (300, None),
            Of::Week => (10_080, None),
            Of::Model(name) => (10_080, Some(name)),
        };
        Self {
            minutes: Some(minutes),
            model,
            used: Some(told.used),
            near: None,
            resets_at: told.resets_at,
            at,
            from: From::ClaudeTalk,
        }
    }

    /// Its window has begun after the one of the other.
    fn is_later_than(&self, other: &Self) -> bool {
        matches!((self.resets_at, other.resets_at), (Some(new), Some(old)) if new > old + SAME)
    }

    fn of_claude(limit: &desk_claude_talk::Limit) -> Option<Self> {
        let minutes = match limit.kind.as_deref() {
            Some("five_hour") => 300,
            Some("seven_day") => 10_080,
            // Of one model, or of what is bought beside the subscription: the conversation says it.
            _ => return None,
        };
        // DOCUMENTED: `agent-sdk/python`, "RateLimitInfo", "Fraction of the rate limit consumed
        // (0.0 to 1.0)", read on 2026-12-30. Anything else is no number of it.
        let used = limit.used.filter(|used| (0.0..=1.0).contains(used));
        Some(Self {
            minutes: Some(minutes),
            used: used.map(|used| used * 100.0),
            near: match limit.status.as_str() {
                "allowed" => Some(Near::Far),
                "allowed_warning" => Some(Near::Little),
                "rejected" => Some(Near::Reached),
                _ => None,
            },
            resets_at: limit.resets_at,
            at: now_ms() as i64,
            from: From::ClaudeTalk,
            model: None,
        })
    }
}

#[derive(Default)]
struct Account {
    /// Who was logged in at the last check.
    who: Option<Now>,
    /// That login may work here: before it nothing is taken.
    good: bool,
    /// What stands here is out of the file, and no login was looked at since the program started.
    kept: bool,
    all: Vec<One>,
    /// The program answered, and this login has no such limits.
    none: bool,
    /// Why the last reading gave nothing. What was read before it stays, with its hour.
    why: Option<&'static str>,
    /// What Claude Code was asked last and has not answered. It goes with the login, so an answer about
    /// an earlier one is not taken.
    question: Option<Question>,
    /// When it gave numbers last, and when, after that, none.
    read: Option<Instant>,
    silent: Option<Instant>,
}

struct Question {
    number: u64,
    /// The session whose conversation was asked.
    session: i64,
    /// Nobody waits for it any more. If it comes, it is taken.
    late: bool,
}

#[derive(Default)]
struct Kept {
    accounts: HashMap<String, Account>,
    /// By session, what it said last. A status line is run again at many a change, also hours after
    /// the last answer, and a conversation is told again when something else in it changes: the same
    /// words once more are no news, and would hide a newer number that another session has told.
    said: HashMap<i64, Said>,
    /// The sessions whose last start has our status line.
    heard: BTreeSet<i64>,
    /// The sessions with a conversation in which Claude Code runs, each with its account.
    runs: BTreeMap<i64, String>,
    /// Counts the questions to Claude Code.
    questions: u64,
    /// The accounts that let it.
    lets: BTreeSet<String>,
}

#[derive(Default)]
pub struct Limits {
    kept: Mutex<Kept>,
    root: PathBuf,
    /// The folder with the small program of the status line, when it is there.
    tools: Option<PathBuf>,
    bell: OnceLock<Box<dyn Fn() + Send + Sync>>,
    /// To the thread that writes the numbers down.
    writer: OnceLock<Sender<()>>,
}

#[derive(PartialEq)]
enum Said {
    Line(Vec<Window>),
    Claude(Vec<desk_claude_talk::Limit>),
    Codex(desk_conversation::Limits),
}

/// What the field under the files gets.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    all: Vec<One>,
    none: bool,
    why: Option<&'static str>,
    line: Line,
    talk: Talk,
}

/// The same for the page with all accounts.
#[derive(Debug, PartialEq, Serialize)]
pub struct OfAccount {
    account: String,
    #[serde(flatten)]
    shown: Shown,
}

/// How it stands with the question for the numbers. Only for a conversation with Claude Code is it
/// anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Talk {
    /// Claude Code does not run in this conversation.
    Off,
    Free,
    /// It was asked, and the answer is on its way.
    Asks,
    /// The last time it gave no number.
    Nothing,
}

/// What became of a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Press {
    /// Claude Code is asked, or was already.
    Asked,
    /// Something goes on in the conversation, so it was not.
    Works,
    /// Claude Code does not run in it.
    Off,
    /// Codex says that nobody is logged in, or not the one whom the user confirmed.
    Another,
    /// Codex did not say who is logged in.
    NoAnswer,
}

/// About the status line. Only for Claude Code in a terminal is it anything.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Line {
    /// The small program is there.
    can: bool,
    on: bool,
    /// The last start of this session has it. A session that runs gets it at its next start.
    heard: bool,
}

impl Limits {
    /// `root` is the folder of the data, `tools` that of the small program.
    pub fn open(root: &Path, tools: Option<PathBuf>) -> Self {
        // What cannot be read is as if nothing was ever let.
        let lets = std::fs::read(root.join(FILE)).ok();
        let lets = lets.and_then(|lets| serde_json::from_slice(&lets).ok());
        let kept = Kept {
            lets: lets.unwrap_or_default(),
            accounts: told_before(root),
            ..Kept::default()
        };
        Self {
            kept: Mutex::new(kept),
            root: root.into(),
            tools,
            ..Self::default()
        }
    }

    /// From now on the numbers are written down, by a thread of its own: who tells one waits for no disk.
    pub fn write_down(self: &Arc<Self>) {
        let (writer, news) = channel();
        if self.writer.set(writer).is_err() {
            return;
        }
        let limits = Arc::clone(self);
        std::thread::spawn(move || {
            let mut last = None;
            while news.recv().is_ok() {
                std::thread::sleep(TOGETHER);
                while news.try_recv().is_ok() {}
                let now = limits.told();
                if last.as_ref() != Some(&now) && limits.write(&now).is_ok() {
                    last = Some(now);
                }
            }
        });
    }

    /// What goes into the file.
    fn told(&self) -> BTreeMap<String, Vec<One>> {
        let kept = self.lock();
        let some = kept.accounts.iter().filter(|(_, one)| !one.all.is_empty());
        some.map(|(account, one)| (account.clone(), one.all.clone()))
            .collect()
    }

    fn write(&self, told: &BTreeMap<String, Vec<One>>) -> std::io::Result<()> {
        write_whole(&self.root.join(TOLD), &serde_json::to_vec(told)?)
    }

    /// The account went off the list, and its numbers with it.
    pub fn forget(&self, account: &str) {
        let gone = self.lock().accounts.remove(account);
        if gone.is_some() {
            self.changed();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// From now on this is called when something here has changed.
    pub fn ring(&self, bell: impl Fn() + Send + Sync + 'static) {
        let _ = self.bell.set(Box::new(bell));
    }

    fn changed(&self) {
        if let Some(writer) = self.writer.get() {
            // Nobody hears it only when the program ends.
            let _ = writer.send(());
        }
        if let Some(bell) = self.bell.get() {
            bell();
        }
    }

    /// After each check: who is logged in, and whether that one may work. What was told about
    /// another login goes, also when it is only not known who this one is.
    pub fn login(&self, account: &str, now: &Now, good: bool) {
        let mut kept = self.lock();
        let one = kept.accounts.entry(account.into()).or_default();
        if one.who.as_ref() == Some(now) {
            one.good |= good;
            return;
        }
        // Of the login that the user confirmed: before another one is confirmed the check says no.
        let all = if one.kept && good {
            std::mem::take(&mut one.all)
        } else {
            vec![]
        };
        *one = Account {
            who: Some(now.clone()),
            good,
            all,
            ..Account::default()
        };
        drop(kept);
        self.changed();
    }

    /// Before a start of Claude Code in a terminal: whether it gets our status line. Then the
    /// folder of the small program is on its PATH.
    pub fn starts(
        &self,
        session: i64,
        account: &str,
        variables: &mut Vec<(OsString, OsString)>,
    ) -> bool {
        let mut kept = self.lock();
        kept.said.remove(&session);
        let tools = self.tools.as_ref().filter(|_| kept.lets.contains(account));
        if let Some(tools) = tools {
            last_on_the_path(variables, tools);
            kept.heard.insert(session)
        } else {
            kept.heard.remove(&session)
        };
        tools.is_some()
    }

    /// What the status line of a session said.
    pub fn status_line(&self, session: i64, account: &str, windows: Vec<Window>) {
        let mut kept = self.lock();
        let before = match kept.said.insert(session, Said::Line(windows.clone())) {
            Some(Said::Line(before)) => before,
            _ => vec![],
        };
        let news = windows.into_iter().filter(|one| !before.contains(one));
        let news: Vec<_> = news
            .map(|one| One {
                minutes: Some(one.minutes.into()),
                used: Some(one.used),
                near: None,
                resets_at: Some(one.resets_at),
                at: now_ms() as i64,
                from: From::ClaudeTerminal,
                model: None,
            })
            .collect();
        drop(kept);
        self.each(account, news);
    }

    /// What a conversation with Claude Code knows now.
    pub fn claude_talk(&self, session: i64, account: &str, limits: Vec<desk_claude_talk::Limit>) {
        let mut kept = self.lock();
        let before = match kept.said.insert(session, Said::Claude(limits.clone())) {
            Some(Said::Claude(before)) => before,
            _ => vec![],
        };
        drop(kept);
        let news = limits.iter().filter(|one| !before.contains(one));
        self.each(account, news.filter_map(One::of_claude).collect());
    }

    /// Whether Claude Code runs in the conversation of a session. A question to one that has ended has no
    /// answer, and another conversation may be asked.
    pub fn claude_runs(&self, session: i64, account: &str, runs: bool) {
        let mut kept = self.lock();
        let changed = if runs {
            kept.runs.insert(session, account.into()).is_none()
        } else {
            if let Some(one) = kept.accounts.get_mut(account) {
                one.question.take_if(|asked| asked.session == session);
            }
            kept.runs.remove(&session).is_some()
        };
        drop(kept);
        if changed {
            self.changed();
        }
    }

    /// The number for a question to Claude Code in the conversation of a session, when it may be asked
    /// now: one at a time for an account, and by itself not soon after the last. Then comes
    /// [`Limits::asked`] or [`Limits::not_asked`].
    fn asks(&self, session: i64, account: &str, by_hand: bool) -> Option<u64> {
        let mut kept = self.lock();
        let number = kept.questions + 1;
        let one = kept.accounts.get_mut(account).filter(|one| one.good)?;
        let since = |at: Option<Instant>, longest| at.is_some_and(|at| at.elapsed() < longest);
        let waits = one.question.as_ref().is_some_and(|asked| !asked.late);
        if waits || !by_hand && (since(one.read, FRESH) || since(one.silent, SILENT)) {
            return None;
        }
        one.question = Some(Question {
            number,
            session,
            late: false,
        });
        kept.questions = number;
        Some(number)
    }

    /// It could not be asked now, so nothing is known by that.
    fn not_asked(&self, account: &str, number: u64) {
        let mut kept = self.lock();
        if let Some(one) = kept.accounts.get_mut(account) {
            one.question.take_if(|asked| asked.number == number);
        }
    }

    /// It was asked. From now on the page says so, and for some seconds waits for the answer.
    fn asked(self: &Arc<Self>, account: &str, number: u64) {
        self.changed();
        let (limits, account) = (Arc::clone(self), account.to_owned());
        std::thread::spawn(move || {
            std::thread::sleep(PATIENCE);
            limits.waited(&account, number);
        });
    }

    fn waited(&self, account: &str, number: u64) {
        let mut kept = self.lock();
        let Some(one) = kept.accounts.get_mut(account) else {
            return;
        };
        let Some(asked) = one.question.as_mut().filter(|asked| asked.number == number) else {
            return;
        };
        asked.late = true;
        one.silent = Some(Instant::now());
        drop(kept);
        self.changed();
    }

    /// The last answer that a conversation has. It is told again when something else changes there, and
    /// only the first time is it one to a question that stands.
    pub fn claude_answered(&self, account: &str, answer: Option<(u64, Option<Usage>)>) {
        let Some((number, usage)) = answer else {
            return;
        };
        let mut kept = self.lock();
        let Some(one) = kept.accounts.get_mut(account).filter(|one| one.good) else {
            return;
        };
        if one
            .question
            .take_if(|asked| asked.number == number)
            .is_none()
        {
            return;
        }
        let none = usage.as_ref().is_some_and(|usage| !usage.has_limits);
        let at = now_ms() as i64;
        let told = usage.map(|usage| usage.limits).unwrap_or_default();
        let news: Vec<_> = told
            .into_iter()
            .map(|told| One::of_percent(told, at))
            .collect();
        if news.is_empty() {
            (one.silent, one.none) = (Some(Instant::now()), none);
            drop(kept);
            return self.changed();
        }
        (one.read, one.silent) = (Some(Instant::now()), None);
        drop(kept);
        self.each(account, news);
    }

    /// What a conversation with Codex knows: the whole of it. Nothing while its account is held.
    pub fn codex_talk(
        &self,
        session: i64,
        account: &str,
        limits: Option<desk_conversation::Limits>,
    ) {
        let mut kept = self.lock();
        let Some(limits) = limits else {
            kept.said.remove(&session);
            return;
        };
        let now = Said::Codex(limits.clone());
        if kept.said.get(&session) == Some(&now) {
            return;
        }
        kept.said.insert(session, now);
        drop(kept);
        let usual = limits.all.into_iter().next();
        let windows = usual.into_iter().flat_map(|l| [l.primary, l.secondary]);
        let all = windows.flatten().map(|w| One {
            minutes: w.minutes,
            used: Some(w.used_percent as f64),
            near: None,
            resets_at: w.resets_at,
            at: w.at * 1000,
            from: From::Codex,
            model: None,
        });
        let why = limits.why.is_some().then_some(no_answer());
        self.whole(account, all.collect(), why);
    }

    /// Each takes the place of the one with the same window and of the same model.
    fn each(&self, account: &str, news: Vec<One>) {
        let mut kept = self.lock();
        let Some(one) = kept.accounts.get_mut(account).filter(|one| one.good) else {
            return;
        };
        if news.is_empty() {
            return;
        }
        for new in news {
            let same = |old: &&mut One| (old.minutes, &old.model) == (new.minutes, &new.model);
            let old = one.all.iter_mut().find(same);
            match old {
                // A word without a number does not hide the number, which says how old it is.
                Some(old) if new.used.is_none() && !new.is_later_than(old) => {
                    if !old.is_later_than(&new) {
                        old.near = new.near;
                    }
                }
                Some(old) => *old = new,
                None => one.all.push(new),
            }
        }
        one.all
            .sort_by(|a, b| (a.minutes, &a.model).cmp(&(b.minutes, &b.model)));
        one.all.truncate(ROWS);
        (one.none, one.why) = (false, None);
        drop(kept);
        self.changed();
    }

    /// The answer of Codex outside a conversation, asked after the check of the account.
    pub fn codex_read(
        &self,
        account: &str,
        who: &Now,
        answer: Result<Vec<desk_codex::Limit>, desk_codex::Error>,
    ) {
        if self
            .lock()
            .accounts
            .get(account)
            .and_then(|a| a.who.as_ref())
            != Some(who)
        {
            // The login has changed while it answered.
            return;
        }
        let at = now_ms() as i64;
        let (all, why) = match answer {
            Ok(all) => (all, None),
            // Codex reads them only for a login with a subscription.
            Err(desk_codex::Error::Refused {
                code: -32600,
                message,
                ..
            }) if message.contains("authentication required") => (vec![], None),
            Err(_) => (vec![], Some(no_answer())),
        };
        let usual = all.into_iter().next();
        let windows = usual.into_iter().flat_map(|l| [l.primary, l.secondary]);
        let all = windows.flatten().map(|w| One {
            minutes: w.minutes,
            used: Some(w.used_percent as f64),
            near: None,
            resets_at: w.resets_at,
            at,
            from: From::Codex,
            model: None,
        });
        self.whole(account, all.collect(), why);
    }

    fn whole(&self, account: &str, all: Vec<One>, why: Option<&'static str>) {
        let mut kept = self.lock();
        let Some(one) = kept.accounts.get_mut(account).filter(|one| one.good) else {
            return;
        };
        if why.is_none() {
            one.none = all.is_empty();
            one.all = all;
        }
        one.why = why;
        drop(kept);
        self.changed();
    }

    fn shown(&self, session: i64, account: &str) -> Shown {
        let kept = self.lock();
        let runs = kept.runs.contains_key(&session);
        self.of(&kept, account, runs, kept.heard.contains(&session))
    }

    /// For the page with all accounts, in the order of the list.
    fn of_each(&self, accounts: impl IntoIterator<Item = String>) -> Vec<OfAccount> {
        let kept = self.lock();
        let of = |account: String| {
            let runs = kept.runs.values().any(|other| *other == account);
            let shown = self.of(&kept, &account, runs, false);
            OfAccount { account, shown }
        };
        accounts.into_iter().map(of).collect()
    }

    /// The sessions with a conversation of this account in which Claude Code runs.
    fn running(&self, account: &str) -> Vec<i64> {
        let kept = self.lock();
        let own = kept.runs.iter().filter(|(_, other)| *other == account);
        own.map(|(session, _)| *session).collect()
    }

    /// Whether this login was let to work since the program started, also by a "yes" for one session.
    pub fn is_let(&self, account: &str, now: &Now) -> bool {
        let kept = self.lock();
        let one = kept.accounts.get(account);
        one.is_some_and(|one| one.good && one.who.as_ref() == Some(now))
    }

    fn of(&self, kept: &Kept, account: &str, runs: bool, heard: bool) -> Shown {
        let known = kept.accounts.get(account);
        let known = known.filter(|one| one.good || one.kept);
        Shown {
            all: known.map(|one| one.all.clone()).unwrap_or_default(),
            none: known.is_some_and(|one| one.none),
            why: known.and_then(|one| one.why),
            line: Line {
                can: self.tools.is_some(),
                on: kept.lets.contains(account),
                heard,
            },
            talk: match known {
                _ if !runs => Talk::Off,
                Some(one) if one.question.as_ref().is_some_and(|asked| !asked.late) => Talk::Asks,
                Some(one) if one.silent.is_some() => Talk::Nothing,
                _ => Talk::Free,
            },
        }
    }

    /// The yes of the user to our status line, or that it goes. It holds from the next start.
    pub fn let_line(&self, account: &str, on: bool) -> std::io::Result<()> {
        let mut kept = self.lock();
        let mut lets = kept.lets.clone();
        if on {
            lets.insert(account.into());
        } else {
            lets.remove(account);
        }
        write_whole(&self.root.join(FILE), &serde_json::to_vec(&lets)?)?;
        kept.lets = lets;
        drop(kept);
        self.changed();
        Ok(())
    }
}

/// Whole or not at all, also at a sudden end.
fn write_whole(file: &Path, words: &[u8]) -> std::io::Result<()> {
    let new = file.with_extension("new");
    std::fs::write(&new, words)?;
    std::fs::rename(new, file)
}

/// The numbers of the last time. A file that does not open goes aside, and nothing waits for it.
fn told_before(root: &Path) -> HashMap<String, Account> {
    let file = root.join(TOLD);
    let Ok(words) = std::fs::read(&file) else {
        return HashMap::new();
    };
    let Ok(told) = serde_json::from_slice::<BTreeMap<String, Vec<One>>>(&words) else {
        // When it cannot go aside, the next number is written over it.
        let _ = std::fs::rename(&file, free_for_damaged(root, "limits-told"));
        return HashMap::new();
    };
    let now = now_ms() as i64;
    let of = |(account, mut all): (String, Vec<One>)| {
        // The clock of the computer went back: such an hour would make an old number look new.
        all.retain(|one| one.at <= now);
        all.truncate(ROWS);
        let one = Account {
            kept: true,
            all,
            ..Account::default()
        };
        (account, one)
    };
    told.into_iter().map(of).collect()
}

/// The folder with the program of the status line: of a trial, or beside the program of the window.
pub fn program_in(folders: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    let name = format!("{LIMITS_PROGRAM}.exe");
    folders
        .into_iter()
        .find(|folder| folder.join(&name).is_file())
}

/// Everything that the status lines tell, one after another, until nobody can tell more.
pub fn hear(desk: &Desk, told: std::sync::mpsc::Receiver<Used>) {
    for Used { ticket, windows } in told {
        let Some(session) = desk.picture.session_of(&ticket) else {
            continue;
        };
        // With a login of Windows they are not of the one in the folder.
        let account = account_of(desk, session);
        if let Some(account) = account.filter(|_| !desk.other_models.has_windows(session)) {
            desk.limits.status_line(session, &account, windows);
        }
    }
}

fn account_of(desk: &Desk, session: i64) -> Option<String> {
    desk.database().ok()?.profile_of(session).ok()
}

/// The account of the session of this place.
pub fn account_at(desk: &Desk, place: &str) -> Option<String> {
    let Some(Wanted::Session(session)) = wanted(place) else {
        return None;
    };
    account_of(desk, session)
}

/// The page asks for `limits_of` when it hears this.
pub fn tell(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval("window.dispatchEvent(new Event('desk-limits'))");
    }
}

#[tauri::command(async)]
pub fn limits_of(desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Shown> {
    let account = desk.projects()?.profile_of(id).map_err(text)?;
    Ok(desk.limits.shown(id, &account))
}

/// Asks Claude Code in the conversation of this session, when that may be now. Not from here is it asked
/// in the middle of a turn: the bridge says no.
pub fn ask_claude(
    app: &AppHandle,
    desk: &Desk,
    session: i64,
    account: &str,
    by_hand: bool,
) -> Press {
    let Some(number) = desk.limits.asks(session, account, by_hand) else {
        return Press::Asked;
    };
    if !desk_claude_talk::ask_limits(app, "main", &format!("session-{session}"), number) {
        desk.limits.not_asked(account, number);
        return Press::Works;
    }
    desk.limits.asked(account, number);
    Press::Asked
}

/// „Прочети пак“ in front of a conversation with Claude Code.
#[tauri::command(async)]
pub fn ask_limits(app: AppHandle, desk: State<'_, Arc<Desk>>, id: i64) -> Answered<Press> {
    let account = desk.projects()?.profile_of(id).map_err(text)?;
    if !desk.limits.lock().runs.contains_key(&id) {
        return Ok(Press::Off);
    }
    Ok(ask_claude(&app, &desk, id, &account, true))
}

/// Of every account on the list. Nobody is asked anything for it.
#[tauri::command(async)]
pub fn limits_of_all(desk: State<'_, Arc<Desk>>) -> Answered<Vec<OfAccount>> {
    let all = desk.projects()?.profiles().map_err(text)?;
    let on = all.into_iter().filter(|one| one.off_since.is_none());
    Ok(desk.limits.of_each(on.map(|one| one.id)))
}

/// „Прочети“ on the page with all accounts. Claude Code is asked in a conversation of the account that
/// runs, and nowhere else. Codex is asked by a short server, which opens no conversation.
#[tauri::command]
pub async fn read_limits_of(
    app: AppHandle,
    desk: State<'_, Arc<Desk>>,
    account: String,
) -> Answered<Press> {
    let desk = Arc::clone(&desk);
    tauri::async_runtime::spawn_blocking(move || read_of(&app, &desk, &account))
        .await
        .map_err(|_| {
            desk_words::text(
                "Четенето на лимита прекъсна. Опитай пак.",
                "The reading of the limit was interrupted. Try again.",
            )
            .to_string()
        })?
}

fn read_of(app: &AppHandle, desk: &Desk, account: &str) -> Answered<Press> {
    let profile = desk.profile(account).map_err(text)?;
    if profile.off_since.is_some() || profile.other.is_some() {
        return Ok(Press::Off);
    }
    if profile.client == Client::Codex {
        return read_codex(desk, &profile).map_err(text);
    }
    let mut press = Press::Off;
    for session in desk.limits.running(account) {
        press = ask_claude(app, desk, session, account, true);
        if press == Press::Asked {
            break;
        }
    }
    Ok(press)
}

#[tauri::command(async)]
pub fn let_limits_line(desk: State<'_, Arc<Desk>>, id: i64, on: bool) -> Answered<Shown> {
    let account = desk.projects()?.profile_of(id).map_err(text)?;
    lets_line(&desk, &account, on)?;
    Ok(desk.limits.shown(id, &account))
}

/// The same from the page with all accounts, which hears of it as of every change.
#[tauri::command(async)]
pub fn let_limits_line_of(desk: State<'_, Arc<Desk>>, account: String, on: bool) -> Answered<()> {
    lets_line(&desk, &account, on)
}

fn lets_line(desk: &Desk, account: &str, on: bool) -> Answered<()> {
    let client = desk.profile(account).map_err(text)?.client;
    if client != Client::ClaudeCode {
        return Err(desk_words::text(
            "Това е само за Claude Code.",
            "This is only for Claude Code.",
        )
        .into());
    }
    let kept = desk.limits.let_line(account, on);
    kept.map_err(|e| {
        say!(
            "Изборът не се запази ({e}).",
            "The choice was not saved ({e})."
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_accounts::{read_claude, read_codex};

    const FIVE: u32 = 300;
    const WEEK: u32 = 10_080;

    fn somebody(email: &str) -> Now {
        read_claude(&format!(
            r#"{{"loggedIn":true,"authMethod":"claude.ai","apiProvider":"firstParty","email":"{email}","orgId":"o","orgName":"Example","subscriptionType":"max"}}"#
        ))
    }

    /// With both windows of an account that may work.
    fn place() -> (tempfile::TempDir, Limits) {
        let place = tempfile::tempdir().unwrap();
        let limits = Limits::open(place.path(), Some(place.path().join("tools")));
        limits.login("a", &somebody("ana@example.com"), true);
        (place, limits)
    }

    fn window(minutes: u32, used: f64) -> Window {
        Window {
            minutes,
            used,
            resets_at: 2_000_000_000,
        }
    }

    fn numbers(limits: &Limits, account: &str) -> Vec<(Option<i64>, Option<f64>)> {
        let all = limits.shown(1, account).all;
        all.iter().map(|one| (one.minutes, one.used)).collect()
    }

    #[test]
    fn a_session_tells_for_its_account_and_for_no_other() {
        let (_place, limits) = place();
        limits.login("b", &somebody("boris@example.com"), true);
        limits.status_line(1, "a", vec![window(WEEK, 12.0), window(FIVE, 42.5)]);
        assert_eq!(
            numbers(&limits, "a"),
            [(Some(300), Some(42.5)), (Some(10_080), Some(12.0))]
        );
        assert_eq!(numbers(&limits, "b"), []);
        // Each by itself: the other stays, with its own hour.
        limits.status_line(1, "a", vec![window(FIVE, 43.0)]);
        assert_eq!(
            numbers(&limits, "a"),
            [(Some(300), Some(43.0)), (Some(10_080), Some(12.0))]
        );
    }

    #[test]
    fn the_same_words_once_more_are_no_news_and_hide_nothing_newer() {
        let (_place, limits) = place();
        limits.status_line(1, "a", vec![window(FIVE, 30.0)]);
        limits.status_line(2, "a", vec![window(FIVE, 50.0)]);
        limits.status_line(1, "a", vec![window(FIVE, 30.0)]);
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(50.0))]);
        limits.status_line(1, "a", vec![window(FIVE, 55.0)]);
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(55.0))]);
        // After a new start its first words are news.
        limits.starts(2, "a", &mut vec![]);
        limits.status_line(2, "a", vec![window(FIVE, 50.0)]);
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(50.0))]);
    }

    #[test]
    fn nothing_of_a_login_stays_after_another_and_nothing_is_taken_before_it_may_work() {
        let (_place, limits) = place();
        limits.status_line(1, "a", vec![window(FIVE, 30.0)]);
        // The same one again changes nothing.
        limits.login("a", &somebody("ana@example.com"), false);
        assert_eq!(numbers(&limits, "a").len(), 1);
        limits.login("a", &somebody("boris@example.com"), false);
        assert_eq!(numbers(&limits, "a"), []);
        limits.status_line(1, "a", vec![window(FIVE, 31.0)]);
        assert_eq!(
            numbers(&limits, "a"),
            [],
            "nobody has said that this one may work"
        );
        limits.login("a", &somebody("boris@example.com"), true);
        limits.status_line(1, "a", vec![window(FIVE, 32.0)]);
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(32.0))]);
        limits.login("a", &Now::LoggedOut, false);
        assert_eq!(numbers(&limits, "a"), []);
    }

    fn talk(kind: &str, status: &str, used: Option<f64>) -> desk_claude_talk::Limit {
        desk_claude_talk::Limit {
            status: status.into(),
            kind: Some(kind.into()),
            used,
            resets_at: Some(2_000_000_000),
            needs_credits: false,
        }
    }

    #[test]
    fn a_conversation_with_claude_gives_a_part_of_one_and_only_a_sure_one_is_a_percent() {
        let (_place, limits) = place();
        let one = talk("five_hour", "allowed_warning", Some(0.91));
        limits.claude_talk(3, "a", vec![one.clone()]);
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(91.0))]);
        // Something else has changed in the conversation, and another session has said more.
        limits.status_line(1, "a", vec![window(FIVE, 95.0)]);
        limits.claude_talk(3, "a", vec![one]);
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(95.0))]);
        // A word without a number leaves the number as it was, and says how near it is.
        limits.claude_talk(3, "a", vec![talk("five_hour", "rejected", None)]);
        let shown = limits.shown(1, "a").all;
        assert_eq!(
            (shown[0].used, shown[0].near),
            (Some(95.0), Some(Near::Reached))
        );
        for strange in [Some(42.0), Some(-1.0), None] {
            limits.claude_talk(3, "a", vec![talk("seven_day", "allowed", strange)]);
            assert_eq!(
                numbers(&limits, "a")[1],
                (Some(10_080), None),
                "{strange:?}"
            );
        }
        limits.claude_talk(3, "a", vec![talk("seven_day_opus", "allowed", Some(0.5))]);
        assert_eq!(
            numbers(&limits, "a").len(),
            2,
            "the limit of one model is another thing"
        );
    }

    fn percent(of: Of, used: f64) -> desk_claude_talk::Percent {
        desk_claude_talk::Percent {
            of,
            used,
            resets_at: Some(2_000_000_000),
        }
    }

    fn usage(limits: Vec<desk_claude_talk::Percent>) -> Option<Usage> {
        Some(Usage {
            has_limits: true,
            limits,
        })
    }

    fn stands(limits: &Limits, session: i64) -> Talk {
        limits.shown(session, "a").talk
    }

    #[test]
    fn a_number_that_was_asked_for_stays_beside_the_words_without_one() {
        let (_place, limits) = place();
        limits.claude_talk(3, "a", vec![talk("five_hour", "allowed", None)]);
        assert_eq!(numbers(&limits, "a"), [(Some(300), None)]);
        let asked = limits.asks(3, "a", false).unwrap();
        let all = vec![
            percent(Of::FiveHours, 21.0),
            percent(Of::Week, 8.0),
            percent(Of::Model("Fable".into()), 2.0),
        ];
        limits.claude_answered("a", Some((asked, usage(all))));
        let told = |limits: &Limits| -> Vec<_> {
            let all = limits.shown(3, "a").all;
            all.into_iter().map(|one| (one.model, one.used)).collect()
        };
        let all = [
            (None, Some(21.0)),
            (None, Some(8.0)),
            (Some("Fable".into()), Some(2.0)),
        ];
        assert_eq!(told(&limits), all);
        // The next turn says again only that it is not reached, with an hour that is a second away.
        let mut word = talk("five_hour", "allowed", None);
        word.resets_at = Some(2_000_000_001);
        limits.claude_talk(3, "a", vec![word.clone()]);
        assert_eq!(told(&limits), all);
        // One of an earlier window changes nothing, and one of a later has begun anew.
        word.resets_at = Some(2_000_000_000 - 5 * 3600);
        word.status = "rejected".into();
        limits.claude_talk(3, "a", vec![word.clone()]);
        assert_eq!(limits.shown(3, "a").all[0].near, Some(Near::Far));
        word.resets_at = Some(2_000_000_000 + 5 * 3600);
        word.status = "allowed".into();
        limits.claude_talk(3, "a", vec![word]);
        assert_eq!(told(&limits)[0], (None, None));
        assert_eq!(told(&limits)[1..], all[1..]);
    }

    #[test]
    fn it_is_asked_once_for_an_account_and_not_again_soon_but_a_press_asks() {
        let (_place, limits) = place();
        assert_eq!(limits.asks(3, "nobody", true), None, "nobody has let it");
        let first = limits.asks(3, "a", false).unwrap();
        for by_hand in [false, true] {
            assert_eq!(limits.asks(4, "a", by_hand), None, "one is on its way");
        }
        // It could not be asked: that says nothing about the numbers.
        limits.not_asked("a", first);
        let second = limits.asks(4, "a", false).unwrap();
        assert_ne!(first, second);
        // It refused.
        limits.claude_answered("a", Some((second, None)));
        assert_eq!(limits.asks(3, "a", false), None);
        let third = limits.asks(3, "a", true).unwrap();
        limits.claude_answered("a", Some((third, usage(vec![percent(Of::Week, 8.0)]))));
        assert_eq!(limits.asks(3, "a", false), None, "it is of now");
        assert!(limits.asks(3, "a", true).is_some());
    }

    #[test]
    fn an_answer_is_taken_once_and_only_for_the_login_that_was_asked_about() {
        let (_place, limits) = place();
        let first = limits.asks(3, "a", false).unwrap();
        let answer = |used| usage(vec![percent(Of::FiveHours, used)]);
        limits.claude_answered("a", Some((first, answer(21.0))));
        // Another session has told a newer one, and the conversation is told again.
        limits.status_line(1, "a", vec![window(FIVE, 30.0)]);
        limits.claude_answered("a", Some((first, answer(21.0))));
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(30.0))]);
        limits.claude_answered("a", None);
        let second = limits.asks(3, "a", true).unwrap();
        // The earlier answer once more, while the next question waits for its own.
        limits.claude_answered("a", Some((first, answer(21.0))));
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(30.0))]);
        limits.login("a", &somebody("boris@example.com"), true);
        limits.claude_answered("a", Some((second, answer(99.0))));
        assert_eq!(numbers(&limits, "a"), []);
        assert!(
            limits.asks(3, "a", false).is_some(),
            "of this one nothing is known"
        );
    }

    #[test]
    fn the_page_hears_how_it_stands_with_the_question() {
        let (_place, limits) = place();
        assert_eq!(stands(&limits, 3), Talk::Off);
        limits.claude_runs(3, "a", true);
        assert_eq!(
            (stands(&limits, 3), stands(&limits, 4)),
            (Talk::Free, Talk::Off)
        );
        let first = limits.asks(3, "a", false).unwrap();
        assert_eq!(stands(&limits, 3), Talk::Asks);
        limits.waited("a", first);
        assert_eq!(stands(&limits, 3), Talk::Nothing);
        assert_eq!(
            limits.asks(3, "a", false),
            None,
            "not by itself, soon after a silence"
        );
        // It comes after all.
        limits.claude_answered("a", Some((first, usage(vec![percent(Of::Week, 8.0)]))));
        assert_eq!(stands(&limits, 3), Talk::Free);
        limits.waited("a", first);
        assert_eq!(
            stands(&limits, 3),
            Talk::Free,
            "the clock of a question that was answered"
        );
        // The conversation that was asked has ended: another may be asked at once.
        limits.claude_runs(4, "a", true);
        limits.asks(3, "a", true).unwrap();
        limits.claude_runs(3, "a", false);
        assert_eq!(
            (stands(&limits, 3), stands(&limits, 4)),
            (Talk::Off, Talk::Free)
        );
        assert!(limits.asks(4, "a", true).is_some());
    }

    #[test]
    fn a_login_without_limits_is_said_and_an_answer_without_a_number_is_not_that() {
        let (_place, limits) = place();
        limits.claude_runs(3, "a", true);
        for has_limits in [true, false] {
            let asked = limits.asks(3, "a", true).unwrap();
            let answer = Usage {
                has_limits,
                limits: vec![],
            };
            limits.claude_answered("a", Some((asked, Some(answer))));
            let shown = limits.shown(3, "a");
            assert_eq!((shown.none, shown.talk), (!has_limits, Talk::Nothing));
        }
    }

    #[test]
    fn an_account_has_no_more_rows_than_a_page_can_show() {
        let (_place, limits) = place();
        for n in 0..5 {
            let asked = limits.asks(3, "a", true).unwrap();
            let of = |m: i32| percent(Of::Model(format!("Model {n} {m}")), 1.0);
            let mut all: Vec<_> = (0..8).map(of).collect();
            all.push(percent(Of::FiveHours, 21.0));
            limits.claude_answered("a", Some((asked, usage(all))));
        }
        let all = limits.shown(3, "a").all;
        assert_eq!((all.len(), all[0].minutes), (ROWS, Some(300)));
    }

    /// As if the program was started again. What the thread does is done here by hand.
    fn again(place: &tempfile::TempDir, limits: &Limits) -> Limits {
        limits.write(&limits.told()).unwrap();
        Limits::open(place.path(), None)
    }

    #[test]
    fn the_last_numbers_are_there_after_a_restart_until_the_login_is_not_the_confirmed_one() {
        let (place, limits) = place();
        limits.login("b", &somebody("boris@example.com"), true);
        limits.status_line(1, "a", vec![window(FIVE, 42.0), window(WEEK, 12.0)]);
        limits.status_line(2, "b", vec![window(FIVE, 91.0)]);
        let before = limits.shown(1, "a").all;
        let limits = again(&place, &limits);
        assert_eq!(limits.shown(1, "a").all, before, "with the hour of then");
        let kept = std::fs::read_to_string(place.path().join(TOLD)).unwrap();
        assert!(!kept.contains("example"), "{kept}");
        // Nothing is asked or taken for an account before its login was looked at.
        assert_eq!(limits.asks(3, "a", true), None);
        limits.status_line(1, "a", vec![window(FIVE, 50.0)]);
        assert_eq!(limits.shown(1, "a").all, before);
        assert!(!limits.is_let("a", &somebody("ana@example.com")));
        limits.login("a", &somebody("ana@example.com"), true);
        limits.login("b", &somebody("vera@example.com"), false);
        assert_eq!(limits.shown(1, "a").all, before);
        assert_eq!(numbers(&limits, "b"), []);
        assert!(limits.is_let("a", &somebody("ana@example.com")));
        assert!(!limits.is_let("a", &somebody("boris@example.com")));
        // From here on it is as every other.
        limits.login("a", &somebody("boris@example.com"), true);
        assert_eq!(numbers(&limits, "a"), []);
    }

    #[test]
    fn an_account_off_the_list_takes_its_numbers_with_it() {
        let (place, limits) = place();
        limits.status_line(1, "a", vec![window(FIVE, 42.0)]);
        let limits = again(&place, &limits);
        limits.forget("a");
        assert_eq!(numbers(&limits, "a"), []);
        assert_eq!(numbers(&again(&place, &limits), "a"), []);
    }

    #[test]
    fn a_damaged_file_goes_aside_and_a_number_from_the_future_is_not_shown() {
        let (place, limits) = place();
        for damaged in ["{\"a\":[{\"minutes\":3", "[]", "{\"a\":[{}]}"] {
            std::fs::write(place.path().join(TOLD), damaged).unwrap();
            assert_eq!(numbers(&Limits::open(place.path(), None), "a"), []);
            assert!(!place.path().join(TOLD).exists());
        }
        let aside = std::fs::read_to_string(place.path().join("limits-told.damaged-2.json"));
        assert_eq!(aside.unwrap(), "[]");
        limits.status_line(1, "a", vec![window(FIVE, 42.0), window(WEEK, 12.0)]);
        let mut told = limits.told();
        told.get_mut("a").unwrap()[0].at += 3_600_000;
        limits.write(&told).unwrap();
        let limits = Limits::open(place.path(), None);
        assert_eq!(numbers(&limits, "a"), [(Some(10_080), Some(12.0))]);
    }

    #[test]
    fn the_numbers_are_written_down_by_themselves() {
        let (place, limits) = place();
        let limits = Arc::new(limits);
        limits.write_down();
        limits.status_line(1, "a", vec![window(FIVE, 42.0)]);
        let there = || numbers(&Limits::open(place.path(), None), "a").len() == 1;
        let until = Instant::now() + Duration::from_secs(10);
        while !there() {
            assert!(Instant::now() < until, "nothing was written");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn the_page_with_all_accounts_has_each_in_its_order_and_what_runs_of_it() {
        let (_place, limits) = place();
        limits.status_line(1, "a", vec![window(FIVE, 42.0)]);
        limits.claude_runs(4, "a", true);
        limits.claude_runs(5, "a", true);
        limits.let_line("b", true).unwrap();
        let all = limits.of_each(["b", "a"].map(String::from));
        let seen = |one: &OfAccount| {
            let Shown {
                all, line, talk, ..
            } = &one.shown;
            (one.account.clone(), all.len(), line.on, *talk)
        };
        let [b, a] = [&all[0], &all[1]].map(seen);
        assert_eq!(b, ("b".into(), 0, true, Talk::Off));
        assert_eq!(a, ("a".into(), 1, false, Talk::Free));
        assert_eq!(limits.running("a"), [4, 5]);
        limits.claude_runs(4, "a", false);
        assert_eq!(
            (limits.running("a"), limits.running("b")),
            (vec![5], vec![])
        );
    }

    #[test]
    fn a_conversation_with_codex_keeps_the_hour_that_codex_gave() {
        let (_place, limits) = place();
        let told = |used_percent, at| desk_conversation::Limits {
            all: vec![desk_conversation::Limit {
                primary: Some(desk_conversation::Window {
                    used_percent,
                    resets_at: Some(2_000_000_000),
                    minutes: Some(300),
                    at,
                }),
                ..Default::default()
            }],
            ..Default::default()
        };
        limits.codex_talk(4, "a", Some(told(38, 1_900_000_000)));
        let shown = limits.shown(1, "a").all;
        assert_eq!(
            (shown[0].used, shown[0].at),
            (Some(38.0), 1_900_000_000_000)
        );
        // Another one says more, and the first is told again without a new word about this.
        limits.codex_talk(5, "a", Some(told(50, 1_900_000_100)));
        limits.codex_talk(4, "a", Some(told(38, 1_900_000_000)));
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(50.0))]);
        // Held: what is known of the account is not touched by it.
        limits.codex_talk(4, "a", None);
        assert_eq!(numbers(&limits, "a"), [(Some(300), Some(50.0))]);
    }

    #[test]
    fn a_reading_of_codex_that_fails_keeps_the_number_and_one_without_limits_says_so() {
        let (_place, limits) = place();
        let who = read_codex(
            r#"{"account":{"type":"chatgpt","email":"ana@example.com","planType":"business","workspaceName":"Example Lab"},"requiresOpenaiAuth":true}"#,
        );
        limits.login("c", &who, true);
        let limit = |used| desk_codex::Limit {
            id: "codex".into(),
            name: None,
            primary: Some(desk_codex::Window {
                used_percent: used,
                resets_at: Some(2_000_000_000),
                minutes: Some(300),
            }),
            secondary: None,
            own: None,
            credits: None,
            reached: None,
            spending_reached: None,
        };
        limits.codex_read("c", &who, Ok(vec![limit(38)]));
        assert_eq!(numbers(&limits, "c"), [(Some(300), Some(38.0))]);
        limits.codex_read(
            "c",
            &who,
            Err(desk_codex::Error::Form("account/rateLimits/read")),
        );
        let shown = limits.shown(1, "c");
        assert_eq!(
            (shown.all.len(), shown.why, shown.none),
            (1, Some(no_answer()), false)
        );
        // The answer about another login comes too late.
        limits.codex_read("c", &Now::LoggedOut, Ok(vec![limit(99)]));
        assert_eq!(numbers(&limits, "c"), [(Some(300), Some(38.0))]);
        limits.codex_read("c", &who, Ok(vec![]));
        let shown = limits.shown(1, "c");
        assert_eq!((shown.all.len(), shown.why, shown.none), (0, None, true));
    }

    #[test]
    fn the_status_line_is_off_until_the_user_lets_it_and_that_is_kept() {
        let (place, limits) = place();
        let line = |limits: &Limits| {
            let line = limits.shown(1, "a").line;
            (line.can, line.on, line.heard)
        };
        let mut path = vec![("Path".into(), r"C:\Windows".into())];
        assert!(!limits.starts(1, "a", &mut path));
        assert_eq!(
            (line(&limits), path[0].1.to_str()),
            ((true, false, false), Some(r"C:\Windows"))
        );

        limits.let_line("a", true).unwrap();
        assert_eq!(
            line(&limits),
            (true, true, false),
            "the session that runs has none"
        );
        assert!(limits.starts(1, "a", &mut path));
        assert_eq!(line(&limits), (true, true, true));
        assert!(path[0].1.to_str().unwrap().ends_with("tools"));
        assert!(!limits.starts(2, "b", &mut path), "only this account");

        let again = Limits::open(place.path(), None);
        assert_eq!(line(&again), (false, true, false));
        assert!(
            !again.starts(1, "a", &mut path),
            "without the small program there is none"
        );
        limits.let_line("a", false).unwrap();
        assert!(!limits.starts(1, "a", &mut path));
        assert_eq!(line(&limits), (true, false, false));
    }
}
