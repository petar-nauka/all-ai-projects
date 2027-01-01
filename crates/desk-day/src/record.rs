//! What is written, and when. One file for each day, `2026-12-31.jsonl`, one line for each change.

use crate::{Clock, Counted, DAYS, Date, Ends, LONGEST, Time, count};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// How a session stands. The first four last; the others say how it came to an end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Is {
    /// A turn is under way.
    Works,
    /// For the user.
    Waits,
    /// Open, and nothing is asked of it.
    Open,
    /// Its program runs, and nobody says what it does.
    Runs,
    Done,
    /// By the user.
    Stopped,
    /// By something else, such as the end of the window.
    Broken,
    /// Over, and nobody said how.
    Unsaid,
    Failed,
    /// Its program has ended.
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    pub session: i64,
    pub project: i64,
    pub is: Is,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum Line {
    Session { t: Time, s: i64, p: i64, is: Is },
    Window { t: Time, w: Window },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Window {
    /// The program has started: nothing runs yet.
    Start,
    /// It ends, and its sessions with it.
    End,
    /// The user has switched the record off.
    Off,
    /// From here anew, with what there is now in the lines that follow.
    Here,
    /// It lives.
    Alive,
}

const END: &str = "jsonl";
/// While it is there nothing is written.
const OFF: &str = "off";

struct State {
    on: bool,
    /// Between the beginning and the end of the program.
    open: bool,
    /// The next writing begins with what there is now.
    anew: bool,
    now: BTreeMap<i64, (i64, Is)>,
    date: Option<Date>,
    last: Time,
    trouble: Option<String>,
}

/// One for the whole program.
pub struct Recorder<C> {
    folder: PathBuf,
    clock: C,
    state: Mutex<State>,
}

impl<C: Clock> Recorder<C> {
    /// `folder` is for the record alone. It is made at the first writing.
    pub fn new(folder: &Path, clock: C) -> Self {
        let state = State {
            on: !folder.join(OFF).exists(),
            open: false,
            anew: false,
            now: BTreeMap::new(),
            date: None,
            last: 0,
            trouble: None,
        };
        Self { folder: folder.into(), clock, state: Mutex::new(state) }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Once, when the program begins.
    pub fn start(&self) {
        let mut state = self.state();
        let at = self.clock.now();
        (state.open, state.date) = (true, Some(self.clock.date(at)));
        self.sweep(self.clock.date(at));
        self.write(&mut state, at, vec![Line::Window { t: at, w: Window::Start }]);
    }

    /// All sessions that have something to tell, as they stand now. One that is not among them is
    /// closed.
    pub fn hear(&self, sessions: impl IntoIterator<Item = Now>) {
        let mut state = self.state();
        if !state.open {
            return;
        }
        let at = self.clock.now();
        self.turn_the_day(&mut state, at);
        let new: BTreeMap<_, _> = sessions
            .into_iter()
            .filter(|n| n.is != Is::Closed)
            .map(|n| (n.session, (n.project, n.is)))
            .collect();
        let mut lines = vec![];
        for (&s, &(p, _)) in &state.now {
            if !new.contains_key(&s) {
                lines.push(Line::Session { t: at, s, p, is: Is::Closed });
            }
        }
        for (&s, &(p, is)) in &new {
            if state.now.get(&s) != Some(&(p, is)) {
                lines.push(Line::Session { t: at, s, p, is });
            }
        }
        if lines.is_empty() {
            return;
        }
        // What was until now still stands here, for a record that begins anew.
        self.write(&mut state, at, lines);
        state.now = new;
    }

    /// Every [`SIGN`](crate::SIGN). While something runs it leaves a sign that the window lives.
    pub fn tick(&self) {
        let mut state = self.state();
        if state.open {
            let at = self.clock.now();
            self.turn_the_day(&mut state, at);
            if state.now.values().any(|(_, is)| lasts(*is)) {
                self.write(&mut state, at, vec![Line::Window { t: at, w: Window::Alive }]);
            }
        }
    }

    /// The program ends. Nothing is heard after it.
    pub fn close(&self) {
        let mut state = self.state();
        if std::mem::take(&mut state.open) {
            let at = self.clock.now();
            self.turn_the_day(&mut state, at);
            self.write(&mut state, at, vec![Line::Window { t: at, w: Window::End }]);
        }
    }

    pub fn is_on(&self) -> bool {
        self.state().on
    }

    /// Why the last line was not written, in the words of Windows.
    pub fn trouble(&self) -> Option<String> {
        self.state().trouble.clone()
    }

    /// At once, also for what is under way: of it only what was before is there. An error means
    /// that the next start will not know of it; until then it holds.
    pub fn switch(&self, on: bool) -> io::Result<()> {
        let mut state = self.state();
        if state.on == on {
            return Ok(());
        }
        let mark = self.folder.join(OFF);
        let at = self.clock.now();
        if on {
            match fs::remove_file(&mark) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => (state.on, state.anew) = (true, true),
            }
            if state.open {
                self.turn_the_day(&mut state, at);
                self.write(&mut state, at, vec![]);
            }
            return Ok(());
        }
        self.turn_the_day(&mut state, at);
        self.write(&mut state, at, vec![Line::Window { t: at, w: Window::Off }]);
        (state.on, state.trouble) = (false, None);
        fs::create_dir_all(&self.folder)?;
        fs::write(mark, "")
    }

    /// Of every day, with today. What is under way is recorded from here on, if it is.
    pub fn erase(&self) -> io::Result<()> {
        let mut state = self.state();
        state.anew = true;
        for (_, file) in self.files()? {
            gone(fs::remove_file(file))?;
        }
        Ok(())
    }

    /// The days with a record, the first one first.
    pub fn days(&self) -> io::Result<Vec<Date>> {
        let _alone = self.state();
        Ok(self.files()?.into_iter().map(|(date, _)| date).collect())
    }

    /// The sums of a day. For today they reach to this moment.
    pub fn day(&self, date: Date) -> io::Result<Counted> {
        self.tick();
        let _alone = self.state();
        match fs::read(self.file(date)) {
            Ok(bytes) => Ok(count(&String::from_utf8_lossy(&bytes))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Counted::default()),
            Err(e) => Err(e),
        }
    }

    /// The turns that ended in these hours, also over several days.
    pub fn ends(&self, between: &Range<Time>) -> io::Result<Ends> {
        let _alone = self.state();
        let first = self.clock.date(between.start);
        let last = self.clock.date(between.end);
        let files = self.files()?;
        // The day before them says whether the record was on when they began.
        let before = files.iter().rposition(|(date, _)| *date < first).unwrap_or(0);
        let mut text = String::new();
        for (_, file) in files[before..].iter().take_while(|(date, _)| *date <= last) {
            text += &String::from_utf8_lossy(&fs::read(file)?);
            text.push('\n');
        }
        let mut ends = crate::count::ends(&text, between);
        // Older days are not kept.
        ends.whole &= first > self.clock.date(self.clock.now()).plus(-DAYS);
        Ok(ends)
    }

    pub fn today(&self) -> Date {
        self.clock.date(self.clock.now())
    }

    pub fn clock(&self) -> &C {
        &self.clock
    }

    fn file(&self, date: Date) -> PathBuf {
        self.folder.join(format!("{date}.{END}"))
    }

    /// Only those that are ours by their name.
    fn files(&self) -> io::Result<Vec<(Date, PathBuf)>> {
        let entries = match fs::read_dir(&self.folder) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            entries => entries?,
        };
        let mut all = vec![];
        for entry in entries {
            let path = entry?.path();
            let ours = path.extension().is_some_and(|e| e == END);
            let date = path.file_stem().and_then(|name| Date::read(name.to_str()?));
            all.extend(date.filter(|_| ours).map(|date| (date, path)));
        }
        all.sort();
        Ok(all)
    }

    /// What is older than is kept. A file that is held by somebody goes on the next day.
    fn sweep(&self, today: Date) {
        for (date, file) in self.files().unwrap_or_default() {
            if date <= today.plus(-DAYS) {
                let _ = fs::remove_file(file);
            }
        }
    }

    /// The first thing after midnight: the old day ends at it, and the new one begins there with
    /// what there is. When nobody saw the midnight, the new one begins now.
    fn turn_the_day(&self, state: &mut State, at: Time) {
        let date = self.clock.date(at);
        if state.date == Some(date) {
            return;
        }
        let midnight = self.clock.begins(date);
        let seen = state.last <= midnight && midnight <= at && at - state.last <= LONGEST;
        if seen && !state.anew && state.now.values().any(|(_, is)| lasts(*is)) {
            self.write(state, midnight, vec![Line::Window { t: midnight, w: Window::Alive }]);
        }
        (state.date, state.anew) = (Some(date), true);
        self.sweep(date);
        if seen && !state.now.is_empty() {
            self.write(state, midnight, vec![]);
        }
    }

    fn write(&self, state: &mut State, at: Time, mut lines: Vec<Line>) {
        if !state.on {
            return;
        }
        if std::mem::take(&mut state.anew) {
            // One that is over by now says nothing of this day.
            let there = state.now.iter().filter(|(_, (_, is))| lasts(*is));
            let there = there.map(|(&s, &(p, is))| Line::Session { t: at, s, p, is });
            let first = [Line::Window { t: at, w: Window::Here }];
            lines = first.into_iter().chain(there).chain(lines).collect();
        }
        let Some(date) = state.date.filter(|_| !lines.is_empty()) else { return };
        state.last = at;
        state.trouble = self.append(&self.file(date), &lines).err().map(|e| e.to_string());
    }

    fn append(&self, file: &Path, lines: &[Line]) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let mut out = OpenOptions::new().read(true).append(true).create(true).open(file)?;
        let mut text = String::new();
        // A sudden end can have cut the last line. It is not to take this one with it.
        if out.metadata()?.len() > 0 {
            let mut last = [0];
            out.seek(SeekFrom::End(-1))?;
            out.read_exact(&mut last)?;
            if last != *b"\n" {
                text.push('\n');
            }
        }
        for line in lines {
            text += &serde_json::to_string(line)?;
            text.push('\n');
        }
        out.write_all(text.as_bytes())
    }
}

/// Whether it goes on until something else is said.
pub(crate) fn lasts(is: Is) -> bool {
    matches!(is, Is::Works | Is::Waits | Is::Open | Is::Runs)
}

fn gone(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
