//! The earlier conversations that Codex holds for the account and the project of a place: a list
//! of them, and one of them put into the place to be read. Codex is asked only while the list is
//! open. Nothing of the list is written down here, and no error says a word of what is in it.

use super::{Inner, LastTurn, POLITE, Talk, Talks, lock, said};
use crate::view::{Entry, Open, Top};
use desk_codex::{CHECKED_VERSIONS, Codex, Error, Origin, Past, PastTalk, State};
use desk_talk::search::in_one_line;
use desk_talk::{Earlier, Held, Rests, Server};
use desk_words::{name, say, text};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// So many letters of a name or of the first words are shown.
const LETTERS: usize = 200;

/// A row of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PastOne {
    pub id: String,
    /// The name of the conversation, or the first words in it, in one line. Can be empty.
    pub words: String,
    /// They are a name.
    pub named: bool,
    /// In seconds since 1970.
    pub at: i64,
    pub model: Option<String>,
    /// `terminal`, `exec` or `codex`; nothing for the usual ones.
    pub from: Option<&'static str>,
    /// It began as a copy of another one.
    pub copy: bool,
    /// It stands in another place of the program, so it is not opened here.
    pub elsewhere: bool,
}

/// One part of the list, the newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PastList {
    pub all: Vec<PastOne>,
    /// Gives the next part.
    pub next: Option<String>,
    /// So many came that are not of the folder of the project. They are not shown.
    pub strays: usize,
    /// So many could not be read.
    pub unread: usize,
}

/// What became of a press on a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "is")]
pub enum Picked {
    /// It stands in the place.
    Opened,
    /// Nothing has changed: a turn goes on, or so many requests wait, and the person is asked.
    /// `brought`: a part of the text came from another computer, so the list does not have it.
    Asks { turn: bool, waiting: usize, brought: bool },
}

/// A server that only reads the list, for a place in which Codex is not started.
#[derive(Default)]
pub(super) struct Reader {
    /// Counts the closings of the list: a server that started for one that is closed is ended.
    closed: u64,
    codex: Option<Arc<Codex>>,
}

/// Servers that are ending by themselves.
pub(super) type Leaving = Vec<(Arc<Codex>, JoinHandle<()>)>;

impl Talk {
    /// A part of the list. `others` are the conversations of the other places.
    fn past(&self, after: Option<&str>, others: &[String]) -> Result<PastList, String> {
        let folders = self.folders();
        let names: Vec<&Path> = folders.iter().map(PathBuf::as_path).collect();
        let page = self.reader()?.past(&names, after).map_err(|e| no_list(&e))?;
        let given = page.all.len();
        // Codex was asked for this folder alone; nobody relies on it.
        let mine = page.all.into_iter().filter(|one| is_one_of(&folders, &one.folder));
        let all: Vec<_> = mine.map(|one| row(one, others)).collect();
        Ok(PastList { strays: given - all.len(), all, next: page.next, unread: page.unread })
    }

    /// The names of the folder of the project: the given one, and the one behind a link.
    pub(super) fn folders(&self) -> Vec<PathBuf> {
        let project = &self.what().project;
        let mut all = vec![project.clone()];
        let real = project.canonicalize().ok().map(|real| plain(&real));
        all.extend(real.map(PathBuf::from).filter(|real| !is_one_of(&all, real)));
        all
    }

    /// The server of the conversation when it runs. Otherwise one that is started only for the
    /// list: no conversation is opened in it, and neither the account nor a model is asked.
    fn reader(&self) -> Result<Arc<Codex>, String> {
        let end = Instant::now() + self.what().start.patience;
        loop {
            let inner = self.lock();
            match (&inner.codex, &inner.top.server) {
                (Some(codex), _) if !inner.ending => return Ok(Arc::clone(codex)),
                (None, Server::Starting) | (Some(_), _) => {}
                _ => break,
            }
            drop(inner);
            if Instant::now() > end {
                return Err(text(
                    "Codex още се пуска или спира. Опитай пак след малко.",
                    "Codex is still starting or stopping. Try again in a little while.",
                )
                .into());
            }
            thread::sleep(Duration::from_millis(50));
        }
        let _alone = lock(&self.starts_reader);
        let (closed, known) = {
            let reader = lock(&self.reader);
            (reader.closed, reader.codex.clone())
        };
        if let Some(known) = known.filter(|codex| codex.state() == State::Alive) {
            return Ok(known);
        }
        if !self.look() {
            return Err(super::missing().into());
        }
        // What it says by itself is about nothing here.
        let what = self.what();
        let (let_in, _) = self.is_let_in(&what.start);
        let (codex, _) = Codex::start_as(&what.start, &self.me, let_in).map_err(|e| no_list(&e))?;
        let codex = Arc::new(codex);
        let mut reader = lock(&self.reader);
        if reader.closed != closed {
            codex.end();
            return Err(text("Списъкът беше затворен.", "The list was closed.").into());
        }
        reader.codex = Some(Arc::clone(&codex));
        Ok(codex)
    }

    /// The list is closed: a server that ran only for it ends, and so does a search.
    pub(super) fn past_over(&self) {
        self.said_over();
        let mut reader = lock(&self.reader);
        reader.closed += 1;
        if let Some(codex) = reader.codex.take() {
            self.leaves(codex, None, POLITE);
        }
    }

    /// Lets a server end by itself, away from here. The turn that it works at is stopped first,
    /// so that Codex writes down how it ended. For each of the two it has so long.
    pub(super) fn leaves(
        &self,
        codex: Arc<Codex>,
        turn: Option<(String, String)>,
        longest: Duration,
    ) {
        let one = Arc::clone(&codex);
        let ends = thread::spawn(move || {
            if let Some((conversation, turn)) = turn {
                let (over, stopped) = channel();
                let same = Arc::clone(&one);
                thread::spawn(move || {
                    let _ = same.interrupt(&conversation, &turn);
                    let _ = over.send(());
                });
                let _ = stopped.recv_timeout(longest);
            }
            one.close(longest);
        });
        let mut leaving = lock(&self.leaving);
        leaving.retain(|(_, ends)| !ends.is_finished());
        leaving.push((codex, ends));
    }

    /// Before another server of this place starts: two at once could write the same conversation.
    pub(super) fn wait_for_those_that_leave(&self) {
        let leaving = std::mem::take(&mut *lock(&self.leaving));
        for (_, ends) in leaving {
            let _ = ends.join();
        }
    }

    /// The place is closed, and nothing is waited for.
    pub(super) fn end_the_others(&self) {
        self.said_over();
        let mut reader = lock(&self.reader);
        reader.closed += 1;
        let leaving = lock(&self.leaving);
        reader.codex.take().iter().chain(leaving.iter().map(|(c, _)| c)).for_each(|c| c.end());
    }

    /// Puts an earlier conversation in the place, to be read. It is read before anything changes,
    /// so with an error all is as it was. `sure`: the person has answered [`Picked::Asks`].
    fn open_past(&self, id: &str, sure: bool) -> Result<Picked, String> {
        let run = {
            let inner = self.lock();
            if inner.is_ours(id) {
                return Ok(Picked::Opened);
            }
            if let Some(asks) = inner.busy().filter(|_| !sure) {
                return Ok(asks);
            }
            inner.run
        };
        let talk = self.reader()?.read_past(id).map_err(|e| not_read(&e))?;
        if talk.of.id != id {
            return Err(not_understood().into());
        }
        if !is_one_of(&self.folders(), &talk.of.folder) {
            return Err(text(
                "Този разговор е воден в друга папка и не се отваря тук.",
                "This conversation was held in another folder and does not open here.",
            )
            .into());
        }

        let meanwhile = text(
            "Междувременно разговорът тук се промени. Нищо не е сменено.",
            "Meanwhile the conversation here changed. Nothing has been switched.",
        );
        let mut inner = self.lock();
        if inner.run != run {
            return Err(meanwhile.into());
        }
        // It can have begun while the other one was read.
        if let Some(asks) = inner.busy().filter(|_| !sure) {
            return Ok(asks);
        }
        let (left, run) = inner.leave();
        // The host hears how the one before ended, and the disk gets it as it stands.
        inner.flush();
        drop(inner);
        if let Some((codex, turn)) = left {
            self.leaves(codex, turn, POLITE);
        }
        self.keep(false);
        let mut inner = self.lock();
        if inner.run != run {
            return Err(meanwhile.into());
        }
        inner.put(talk);
        inner.flush();
        drop(inner);
        let _ = self.keep_queue();
        self.past_over();
        Ok(Picked::Opened)
    }

    /// The conversation that stands here, or that the host has for this place.
    fn holds(&self) -> Option<String> {
        let inner = self.lock();
        let open = inner.top.conversation.as_ref().map(|open| open.id.clone());
        open.or_else(|| self.what().conversation.clone())
    }

    pub(super) fn home(&self) -> Option<OsString> {
        let what = self.what();
        let mut all = what.start.variables.iter();
        all.find(|(n, _)| n.eq_ignore_ascii_case("CODEX_HOME")).map(|(_, v)| v.clone())
    }
}

/// A server that is left, and the conversation and the turn that it works at.
pub(super) type Left = (Arc<Codex>, Option<(String, String)>);

impl Inner {
    /// Why the conversation is not changed for another one without a question.
    fn busy(&self) -> Option<Picked> {
        let (turn, waiting) = (self.top.turn.is_some(), self.sheet.waiting());
        let brought = self.sheet.entries().iter().any(|e| matches!(e, Entry::Brought { .. }));
        (turn || waiting > 0 || brought).then_some(Picked::Asks { turn, waiting, brought })
    }

    /// Ends what goes on in this conversation. Its server is given back, and nothing that it still
    /// says is heard. With the number of the start from now on.
    pub(super) fn leave(&mut self) -> (Option<Left>, u64) {
        self.sheet.none_waits();
        self.top().waiting = 0;
        let turn = self.turn.clone().or_else(|| self.review.inside.clone());
        let turn = turn.filter(|_| self.top.turn.is_some());
        let turn = self.top.conversation.as_ref().map(|open| open.id.clone()).zip(turn);
        if self.top.turn.is_some() {
            self.sheet.interrupted(String::new());
            self.end_of_turn(None, LastTurn::Interrupted, None);
        }
        self.forget_limits();
        self.person_approves();
        if self.due.take().is_some() {
            self.queue.back(super::meanwhile().into());
        }
        self.run += 1;
        self.asking = None;
        self.ending = true;
        let codex = self.codex.take();
        let top = self.top();
        (top.state, top.hold, top.problem, top.asks_trust) = (None, None, None, None);
        top.server = Server::Ended { code: None, asked: true, last_words: String::new() };
        (codex.map(|codex| (codex, turn)), self.run)
    }

    /// Shows this one instead. It rests, as one that was kept.
    fn put(&mut self, talk: PastTalk) {
        self.sheet.clear();
        self.changes.clear();
        self.cut = false;
        self.written = true;
        self.stop = false;
        (self.turn, self.last_turn, self.last, self.by) = (None, None, None, None);
        self.why = None;
        self.repository = None;
        self.earlier(&talk.history, &HashMap::new());
        self.hold(Held::Left);
        let at = u64::try_from(talk.of.at).unwrap_or_default().saturating_mul(1000);
        let old = std::mem::take(self.top());
        self.top = Top {
            server: old.server,
            version: old.version,
            account: old.account,
            // It is of the place, and holds for a new conversation too.
            choice: old.choice,
            conversation: Some(Open {
                id: talk.of.id,
                folder: talk.of.folder.to_string_lossy().into_owned(),
                model: talk.of.model.unwrap_or_default(),
                effort: talk.effort,
                reviewer: "person",
                // Codex says them when it opens it.
                approvals: Value::Null,
                sandbox_asked: None,
                sandbox: Value::Null,
            }),
            rests: Some(Rests::Returns),
            earlier: Some(Earlier { at, cut: false, other: None, listed: true, brought: false }),
            ..Top::default()
        };
    }
}

impl Talks {
    /// The earlier conversations that Codex holds for the account of this place and exactly the
    /// folder of its project, a part at a time; `after` is [`PastList::next`] of the part before.
    /// Where Codex is not started, a server is started that only reads them, until
    /// [`Talks::past_over`]. No model is asked, and nothing of the list is kept.
    pub fn past(&self, owner: &str, place: &str, after: Option<&str>) -> Result<PastList, String> {
        let talk = self.get(owner, place)?;
        talk.past(after, &self.others(&talk))
    }

    /// The list is no longer looked at.
    pub fn past_over(&self, owner: &str, place: &str) {
        if let Ok(talk) = self.get(owner, place) {
            talk.past_over();
        }
    }

    /// Puts one of [`Talks::past`] in the place, to be read; [`Talks::start`] then goes on in it.
    /// When something goes on in the present one, nothing is changed until it is asked with `sure`.
    /// An error says in words why nothing was changed. The copy on the disk stays that of the
    /// conversation before, until Codex has opened this one.
    pub fn open_past(
        &self,
        owner: &str,
        place: &str,
        id: &str,
        sure: bool,
    ) -> Result<Picked, String> {
        let talk = self.get(owner, place)?;
        // Two servers would write in one conversation.
        if self.others(&talk).iter().any(|other| other == id) {
            return Err(text(
                concat!("Този разговор стои в друга сесия на ", name!(), ". Продължи го там."),
                "This conversation is in another session of the app. Continue it there.",
            )
            .into());
        }
        talk.open_past(id, sure)
    }

    /// The conversations of the other places with the same account folder.
    fn others(&self, talk: &Arc<Talk>) -> Vec<String> {
        let all: Vec<_> = lock(&self.open).values().cloned().collect();
        let others = all.iter().filter(|o| !Arc::ptr_eq(o, talk) && o.home() == talk.home());
        others.filter_map(|other| other.holds()).collect()
    }
}

fn row(one: Past, others: &[String]) -> PastOne {
    let words = one.name.as_deref().unwrap_or(&one.first_words);
    PastOne {
        named: one.name.is_some(),
        words: in_one_line(words, LETTERS),
        at: one.at,
        model: one.model,
        from: match one.origin {
            Origin::Terminal => Some("terminal"),
            Origin::Exec => Some("exec"),
            Origin::Itself(_) => Some("codex"),
            Origin::Program | Origin::Other(_) => None,
        },
        copy: one.copy,
        elsewhere: others.contains(&one.id),
        id: one.id,
    }
}

/// A path as people write it, without what Windows puts in front of a whole one.
fn plain(path: &Path) -> String {
    let text = path.to_string_lossy().replace('/', "\\");
    let short = text.strip_prefix("\\\\?\\").filter(|rest| !rest.starts_with("UNC\\"));
    short.unwrap_or(&text).into()
}

/// Whether it is one of these folders by its name. The disk is not asked: the name comes from
/// Codex and can lead to another computer.
pub(super) fn is_one_of(folders: &[PathBuf], folder: &Path) -> bool {
    let name = |path: &Path| plain(path).trim_end_matches('\\').to_lowercase();
    folders.iter().any(|one| name(one) == name(folder))
}

fn not_understood() -> &'static str {
    text(
        "Codex отговори с нещо, което този прозорец не разбира.",
        "Codex answered with something that this window does not understand.",
    )
}

/// Why there is no list. The words of Codex are left out: they can hold something of what it was
/// reading.
fn no_list(error: &Error) -> String {
    match error {
        Error::Refused { message, code, .. }
            if *code == -32601 || message.contains("unknown variant") =>
        {
            text(
                "Тази версия на Codex не дава списък на разговорите. Сегашният разговор си остава.",
                "This version of Codex gives no list of the conversations. The current conversation stays.",
            )
                .into()
        }
        Error::Refused { code, .. } => {
            say!(
                "Codex не можа да прочете списъка на разговорите (грешка {code}).",
                "Codex could not read the list of the conversations (error {code})."
            )
        }
        Error::Version(found) => say!(
            "Намерен е Codex {}, а този прозорец е проверен само с {}.",
            "Codex {} was found, but this window has been checked only with {}.",
            found.as_deref().unwrap_or(text("с неизвестна версия", "of an unknown version")),
            CHECKED_VERSIONS.map(|(a, b)| format!("{a}.{b}")).join(", "),
        ),
        Error::Form(_) => not_understood().into(),
        other => said(other),
    }
}

fn not_read(error: &Error) -> String {
    match error {
        Error::Refused { message, .. }
            if ["not loaded", "no rollout", "not found"].iter().any(|w| message.contains(w)) =>
        {
            text(
                "Този разговор вече го няма в Codex. Нищо не е сменено.",
                "This conversation is no longer in Codex. Nothing has been switched.",
            )
            .into()
        }
        Error::Refused { code, .. } => {
            say!(
                "Codex не можа да прочете този разговор (грешка {code}). Нищо не е сменено.",
                "Codex could not read this conversation (error {code}). Nothing has been switched."
            )
        }
        other => no_list(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_known_by_its_whole_name_and_nothing_else() {
        let project = [PathBuf::from("C:\\Проекти\\Снимки")];
        for same in [
            "C:\\Проекти\\Снимки",
            "c:\\ПРОЕКТИ\\снимки\\",
            "C:/Проекти/Снимки",
            "\\\\?\\C:\\Проекти\\Снимки",
        ] {
            assert!(is_one_of(&project, Path::new(same)), "{same}");
        }
        for other in [
            "C:\\Проекти\\Снимки 2",
            "C:\\Проекти\\Снимки\\2025",
            "C:\\Проекти",
            "D:\\Проекти\\Снимки",
            "",
            "\\\\?\\UNC\\C:\\Проекти\\Снимки",
        ] {
            assert!(!is_one_of(&project, Path::new(other)), "{other}");
        }
    }

    #[test]
    fn a_long_first_message_is_one_short_line() {
        let one = |name: Option<&str>, words: &str| {
            let one = Past {
                id: "a".into(),
                folder: PathBuf::new(),
                name: name.map(Into::into),
                first_words: words.into(),
                at: 1,
                model: None,
                origin: Origin::Terminal,
                copy: false,
            };
            row(one, &["b".into(), "a".into()])
        };
        assert_eq!(one(None, " Първи\r\n\tред  и още ").words, "Първи ред и още");
        assert_eq!(
            (one(Some("Име"), "x").words.as_str(), one(Some("Име"), "x").named),
            ("Име", true)
        );
        for long in ["ѝ".repeat(1_000_000), "ѝ ".repeat(1_000_000)] {
            let short = one(None, &long).words;
            assert_eq!((short.chars().count(), short.ends_with('…')), (LETTERS + 1, true));
        }
        let row = one(None, "");
        assert_eq!((row.words.as_str(), row.from, row.elsewhere), ("", Some("terminal"), true));
    }

    /// What Codex says can quote the file that it was reading.
    #[test]
    fn no_error_repeats_the_words_of_codex() {
        for message in [
            "cannot parse: тайна дума",
            "thread not loaded: тайна дума",
            "unknown variant тайна дума",
        ] {
            let error =
                Error::Refused { call: "thread/read", code: -32603, message: message.into() };
            for said in [no_list(&error), not_read(&error)] {
                assert!(!said.contains("тайна"), "{said}");
            }
        }
    }
}
