//! What the user does with the tables of his projects. Only what he presses writes into a file, and
//! all that is written stands at its end: nothing that is there is changed or taken away.
use crate::compare::{Outside, compare, hash, hashes, trimmed};
use crate::kept::{Store, Table, Turn};
use crate::marks::{Marks, is_end};
use crate::opinions::Opinions;
use crate::paper::{
    Kind, Paper, Seat, clean_name, owner_heading, owner_name, reserved, turn_heading,
};
use crate::words::{Ask, FOLDER, Prepared, called_off, closing, template, turn_text};
use crate::{Now, TableError};
use desk_files::{FileError, LineEndings, Opened, Root, TextFile, WhyViewOnly};
use desk_words::in_language;
use serde::Serialize;
use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// From so many signs on the panel advises to begin a new table. Why this number: README.md.
pub const LONG: usize = 40_000;
/// A larger file is not taken for a table.
const LIMIT: u64 = 2 * 1024 * 1024;
/// Longer news are not put into the text of a turn: the seat reads the file.
const NEWS: usize = 10_000;

type Done<T> = Result<T, TableError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub number: i64,
    pub folder: PathBuf,
}

/// A session as the host knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Session {
    pub number: i64,
    pub project: i64,
    pub name: Option<String>,
    /// `Claude Code` or `Codex`, as the rules for the marks name them.
    pub program: String,
    /// `Личен` or `Служебен`.
    pub account: String,
    /// Who makes the model that answers. `None`: not known.
    pub maker: Option<String>,
    /// Whether it can change a file of the project by itself.
    pub writes: bool,
}

/// One table in the list of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub file: String,
    pub title: String,
    pub turns: u32,
    pub closed: bool,
    pub waits: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct View {
    pub file: String,
    pub title: String,
    /// Given back with what the user does, so that he acts on what he saw.
    pub version: String,
    /// In signs.
    pub size: usize,
    pub closed: bool,
    pub seats: Vec<SeatView>,
    /// The first lines, before the question.
    pub top: SectionView,
    pub sections: Vec<SectionView>,
    pub turns: u32,
    pub turn: Option<TurnView>,
    /// What changed and is not the part of the seat whose turn it is.
    pub strayed: Vec<Strayed>,
    /// Seats of several makers, and the user has not allowed it in this project.
    pub barred: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeatView {
    pub name: String,
    pub program: String,
    pub account: String,
    pub maker: Option<String>,
    /// `None`: closed, or never chosen on this computer.
    pub session: Option<i64>,
    pub writes: bool,
    pub turns: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SectionView {
    pub kind: &'static str,
    /// Without the signs before it.
    pub heading: String,
    pub number: Option<u32>,
    pub seat: Option<usize>,
    /// What stands under the heading.
    pub text: String,
    /// The first line of `text` in the file, from 1.
    pub line: usize,
    /// The lines of `text` that are new, each from and to, from 0.
    pub added: Vec<(usize, usize)>,
    /// In this turn more than the part of the seat was changed.
    pub strayed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TurnView {
    pub number: u32,
    pub seat: usize,
    pub since: u64,
    pub handed: bool,
    /// The seat has written something.
    pub begun: bool,
    /// Its part has the line for the end.
    pub ended: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Strayed {
    /// Its place in `sections`; `None`: above the question.
    pub section: Option<usize>,
    /// From 1.
    pub line: usize,
    pub added: usize,
    pub gone: usize,
    /// A heading like those of the table, in the part of a seat.
    pub heading: bool,
}

/// What `give` answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Handing {
    pub number: u32,
    pub session: i64,
}

pub struct Tables {
    store: Store,
    pub(crate) opinions: Opinions,
    /// Until a name is kept.
    first: String,
    projects: HashMap<i64, (PathBuf, Root)>,
    sessions: Vec<Session>,
}

/// One table as it is on the disk now, beside what is kept about it.
struct Open {
    root: Root,
    path: PathBuf,
    file: TextFile,
    /// Under this name it was begun, and in this language.
    owner: String,
    marks: &'static Marks,
    table: Table,
}

struct Seen {
    paper: Paper,
    /// The lines that the seat has written in the turn under way.
    part: Option<Range<usize>>,
    outside: Vec<Outside>,
    /// Lines of the part that look like headings of the table.
    headings: Vec<usize>,
    ended: bool,
}

impl Seen {
    fn clean(&self) -> bool {
        self.outside.is_empty() && self.headings.is_empty()
    }
}

impl Open {
    fn lines(&self) -> Vec<&str> {
        self.file.text.lines().collect()
    }

    fn see(&self) -> Done<Seen> {
        let lines = self.lines();
        let paper = Paper::read(&lines, &self.owner, Some(&self.table.headings))
            .ok_or(TableError::NotATable)?;
        let turn = self.table.turn.as_ref();
        let (part, outside) = compare(&self.table.known, &lines, turn.is_some());
        let mut headings = vec![];
        let mut ended = false;
        if let (Some(turn), Some(part)) = (turn, &part) {
            let own = lines[part.start - 1];
            headings = part
                .clone()
                .filter(|n| {
                    let line = lines[*n];
                    line != own
                        && reserved(line, &self.owner, self.marks)
                        && !turn.seen.contains(&hash(line))
                })
                .collect();
            ended = lines[part.clone()].iter().any(|line| is_end(line, turn.number));
        }
        Ok(Seen { paper, part, outside, headings, ended })
    }

    fn written(&self, seen: &Seen) -> bool {
        let lines = self.lines();
        seen.part.clone().is_some_and(|part| lines[part].iter().any(|line| !line.trim().is_empty()))
    }

    fn version(&self) -> String {
        self.file.version.sha256.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Writes at the end of the file, and nowhere else.
    fn append(&mut self, what: &str) -> Done<()> {
        let lines = self.lines();
        let text = format!("{}\n\n{what}\n", lines[..trimmed(&lines)].join("\n"));
        self.file.version = self.root.save(&self.path, &self.file.version, &text)?;
        self.file.text = text;
        self.table.known = hashes(&self.lines());
        Ok(())
    }

    /// A section of the table itself.
    fn section(&mut self, heading: &str, text: &str) -> Done<()> {
        self.append(&if text.is_empty() {
            heading.into()
        } else {
            format!("{heading}\n\n{text}")
        })?;
        self.table.headings.push(hash(heading));
        Ok(())
    }
}

impl Tables {
    /// `folder`: of the program, outside every project. `first`: the name under which the lines
    /// of the owner stand in a table, until he chooses one.
    pub fn open(folder: &Path, first: &str) -> Done<Self> {
        let first = clean_name(first);
        Ok(Self {
            store: Store::open(folder)?,
            opinions: Opinions::open(folder)?,
            first,
            projects: HashMap::new(),
            sessions: vec![],
        })
    }

    /// The name for the next table. Each table that exists has its own, in its file.
    pub fn owner(&self) -> &str {
        self.store.kept.owner.as_deref().unwrap_or(&self.first)
    }

    /// From the next table on. What is written stays as it is, and a table goes on with the name
    /// that it was begun with: by it the lines of its owner are known.
    pub fn rename(&mut self, name: &str) -> Done<()> {
        let name = owner_name(name).ok_or(TableError::NoName)?;
        if name == self.owner() {
            return Ok(());
        }
        let before = self.store.kept.owner.replace(name);
        self.store.save().inspect_err(|_| self.store.kept.owner = before)
    }

    /// Before a name could be chosen it stood in the program. Whoever has tables from then keeps
    /// it: it is read from the newest one that was begun here.
    fn owner_of_before(&self) -> Option<String> {
        let begun = |table: &Table| table.sessions.iter().any(Option::is_some);
        let mut all: Vec<(&str, &Root)> = vec![];
        for (project, tables) in &self.store.kept.projects {
            let Some((_, root)) = self.projects.get(project) else { continue };
            all.extend(tables.iter().filter(|(_, t)| begun(t)).map(|(f, _)| (f.as_str(), root)));
        }
        all.sort_by(|a, b| b.0.cmp(a.0));
        all.into_iter().find_map(|(file, root)| {
            let Ok(Opened::Text(text)) = root.read(&Path::new(FOLDER).join(file), LIMIT) else {
                return None;
            };
            let lines: Vec<_> = text.text.lines().collect();
            owner_name(Marks::of(&lines)?.owner_in(&lines)?)
        })
    }

    /// Those whose folder cannot be opened are left out.
    pub fn set_projects(&mut self, projects: Vec<Project>) {
        let opened = |p: Project| Some((p.number, (p.folder.clone(), Root::open(&p.folder).ok()?)));
        self.projects = projects.into_iter().filter_map(opened).collect();
        if self.store.kept.owner.is_none()
            && let Some(name) = self.owner_of_before()
        {
            self.store.kept.owner = Some(name);
            // What could not be written is found again at the next start.
            let _ = self.store.save();
        }
    }

    pub fn set_sessions(&mut self, sessions: Vec<Session>) {
        self.sessions = sessions;
    }

    pub fn sessions(&self, project: i64) -> Vec<&Session> {
        self.sessions.iter().filter(|s| s.project == project).collect()
    }

    /// Whether one maker's model may read the text of another's in this project.
    pub fn allowed(&self, project: i64) -> bool {
        self.store.kept.allowed.contains(&project)
    }

    pub fn allow(&mut self, project: i64, yes: bool) -> Done<()> {
        self.known(project)?;
        let set = &mut self.store.kept.allowed;
        if if yes { set.insert(project) } else { set.remove(&project) } {
            self.store.save()
        } else {
            Ok(())
        }
    }

    /// The user removed the project from the program. Its files stay.
    pub fn forget_project(&mut self, project: i64) -> Done<()> {
        self.store.kept.allowed.remove(&project);
        self.store.kept.projects.remove(&project);
        self.store.save()?;
        self.opinions.forget_project(project)
    }

    /// The tables of a project, the newest first.
    pub fn list(&mut self, project: i64) -> Done<Vec<Row>> {
        let root = self.known(project)?;
        let level = match root.list(Path::new(FOLDER)) {
            Ok(level) => level,
            Err(FileError::NotFound | FileError::FolderGone | FileError::NotAFolder) => {
                return Ok(vec![]);
            }
            Err(e) => return Err(e.into()),
        };
        let mut rows = vec![];
        for entry in level.portion(0, level.len()) {
            let Some(file) = entry.name.to_str().filter(|n| n.ends_with(".md")) else { continue };
            let Ok(Opened::Text(text)) = root.read(&Path::new(FOLDER).join(file), LIMIT) else {
                continue;
            };
            let lines: Vec<_> = text.text.lines().collect();
            let kept = self.store.kept.projects.get(&project).and_then(|all| all.get(file));
            let ours = kept.map(|t| t.headings.as_slice());
            let Some(paper) = Paper::read(&lines, self.owner(), ours) else { continue };
            rows.push(Row {
                file: file.into(),
                turns: paper.last_turn(),
                closed: paper.closed(),
                title: paper.title,
                waits: kept.is_some_and(|t| t.turn.is_some()),
            });
        }
        // Without the ending: the second table of one minute has `-2` before it.
        rows.sort_by(|a, b| b.file.trim_end_matches(".md").cmp(a.file.trim_end_matches(".md")));
        Ok(rows)
    }

    /// Makes the file. Gives its name in the folder of the tables. The language of now is the
    /// language of the table to its end.
    pub fn begin(
        &mut self,
        project: i64,
        question: &str,
        sessions: &[i64],
        now: Now,
    ) -> Done<String> {
        let root = self.known(project)?;
        let marks = Marks::now();
        let question = usable(question, self.owner(), marks).map_err(|e| match e {
            TableError::Empty => TableError::NoQuestion,
            e => e,
        })?;
        let mut chosen: Vec<i64> = vec![];
        for number in sessions {
            if !chosen.contains(number) {
                chosen.push(*number);
            }
        }
        let mut seats: Vec<Seat> = vec![];
        for number in &chosen {
            let seat = seat_of(self.session(project, *number)?, &seats);
            seats.push(seat);
        }
        if seats.len() < 2 {
            return Err(TableError::FewSeats);
        }
        if self.barred(project, &seats) {
            return Err(TableError::Makers);
        }
        match root.create_folder(Path::new(FOLDER)) {
            Ok(()) | Err(FileError::AlreadyExists) => {}
            Err(e) => return Err(e.into()),
        }
        let text = template(marks, &question, &seats, self.owner(), now);
        let mut again = 1;
        let file = loop {
            let more = if again == 1 { String::new() } else { format!("-{again}") };
            let file = format!("{}{more}.md", now.name());
            match root.create_text(&Path::new(FOLDER).join(&file), &text, false, LineEndings::Lf) {
                Ok(_) => break file,
                Err(FileError::AlreadyExists) if again < 100 => again += 1,
                Err(e) => return Err(e.into()),
            }
        };
        let known = hashes(&text.lines().collect::<Vec<_>>());
        let sessions = chosen.into_iter().map(Some).collect();
        let table = Table { sessions, known, ..Table::default() };
        self.store.put(project, &file, table)?;
        Ok(file)
    }

    /// The time and the size of the file, by which most changes are known without reading it.
    pub fn stamp(&self, project: i64, file: &str) -> Option<(SystemTime, u64)> {
        let folder = &self.projects.get(&project)?.0;
        let about = std::fs::metadata(folder.join(FOLDER).join(file)).ok()?;
        Some((about.modified().ok()?, about.len()))
    }

    /// The table as it is now. A turn whose part is whole, and that changed nothing else, ends
    /// here.
    pub fn look(&mut self, project: i64, file: &str) -> Done<View> {
        let mut open = self.read(project, file)?;
        let mut seen = open.see()?;
        if seen.ended && seen.clean() {
            open.table.known = hashes(&open.lines());
            open.table.turn = None;
            self.store.put(project, file, open.table.clone())?;
            seen = open.see()?;
        }
        Ok(self.view(project, file, &open, &seen))
    }

    /// Another session in the place of one that is closed: of the same program, account and
    /// maker, so that what the file says of the seat stays true.
    pub fn assign(&mut self, project: i64, file: &str, seat: usize, session: i64) -> Done<()> {
        let mut open = self.read(project, file)?;
        let seen = open.see()?;
        let new = seat_of(self.session(project, session)?, &[]);
        let old = seen.paper.seats.get(seat).ok_or(TableError::NoSession)?;
        if (&new.program, &new.account, &new.maker) != (&old.program, &old.account, &old.maker)
            || open.table.sessions.contains(&Some(session))
        {
            return Err(TableError::OtherKind);
        }
        open.table.sessions[seat] = Some(session);
        self.store.put(project, file, open.table)
    }

    /// The text of a turn, whole, as it will go. Nothing is written. For the seat whose turn is
    /// under way it is the text of the same turn.
    pub fn prepare(
        &mut self,
        project: i64,
        file: &str,
        seat: usize,
        note: &str,
        news: bool,
    ) -> Done<Prepared> {
        let (open, seen, session, number) = self.ready(project, file, seat)?;
        let lines = open.lines();
        let heading = turn_heading(open.marks, number, &seen.paper.seats[seat].name);
        let all = news_for(&seen.paper, &lines, seat, number);
        let folder = &self.projects[&project].0;
        let path = folder.join(FOLDER).join(file);
        let text = turn_text(&Ask {
            marks: open.marks,
            path: &path.to_string_lossy(),
            heading: &heading,
            number,
            owner: &open.owner,
            writes: session.writes,
            note: note.trim(),
            news: all.as_deref().filter(|_| news),
        });
        Ok(Prepared { text, number, version: open.version(), news: all.map(|n| n.chars().count()) })
    }

    /// Writes the heading of the turn. The caller then gives the prepared text to the session
    /// and says so with `handed`. Nothing here sends anything.
    pub fn give(&mut self, project: i64, file: &str, seat: usize, version: &str) -> Done<Handing> {
        let (mut open, seen, session, number) = self.ready(project, file, seat)?;
        if open.version() != version {
            return Err(TableError::Changed);
        }
        let handing = Handing { number, session: session.number };
        if open.table.turn.is_none() {
            let heading = turn_heading(open.marks, number, &seen.paper.seats[seat].name);
            open.section(&heading, "")?;
            let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
            let since = since.as_millis() as u64;
            open.table.turn = Some(Turn { number, seat, since, handed: false, seen: vec![] });
            self.store.put(project, file, open.table)?;
        }
        Ok(handing)
    }

    /// The text got into the session.
    pub fn handed(&mut self, project: i64, file: &str, number: u32) -> Done<()> {
        let table = self.store.table(project, file).ok_or(TableError::NoTable)?;
        // The seat may have been faster, and its turn has then ended.
        match &mut table.turn {
            Some(turn) if turn.number == number => turn.handed = true,
            _ => return Ok(()),
        }
        self.store.save()
    }

    /// The user has looked at what changed beside the part of the seat. It stays as it is.
    pub fn seen(&mut self, project: i64, file: &str, version: &str) -> Done<()> {
        let mut open = self.read(project, file)?;
        let seen = open.see()?;
        if open.version() != version {
            return Err(TableError::Changed);
        }
        let now = hashes(&open.lines());
        let headings: Vec<_> = seen.headings.iter().map(|n| now[*n]).collect();
        let table = &mut open.table;
        if let Some(turn) = &mut table.turn {
            if !(seen.outside.is_empty() && headings.is_empty()) {
                table.strayed.insert(turn.number);
            }
            turn.seen.extend(headings);
        }
        match seen.part {
            Some(part) => table.known = now[..part.start].to_vec(),
            // At rest, or the heading of the turn is gone: then the turn is over.
            None => {
                table.known = now;
                table.turn = None;
            }
        }
        self.store.put(project, file, open.table)
    }

    /// The user takes the part as it is, without the line for its end.
    pub fn take(&mut self, project: i64, file: &str, version: &str) -> Done<()> {
        let mut open = self.read(project, file)?;
        let seen = open.see()?;
        if open.table.turn.is_none() {
            return Err(TableError::NoTurn);
        }
        if open.version() != version {
            return Err(TableError::Changed);
        }
        if !seen.clean() {
            return Err(TableError::Unseen);
        }
        if !open.written(&seen) {
            return Err(TableError::NothingThere);
        }
        open.table.known = hashes(&open.lines());
        open.table.turn = None;
        self.store.put(project, file, open.table)
    }

    /// The seat does not answer. That is written under its heading, and the turn is over.
    pub fn stop(&mut self, project: i64, file: &str, now: Now) -> Done<()> {
        let (mut open, _) = self.waiting(project, file)?;
        open.append(&called_off(open.marks, &open.owner, now))?;
        open.table.turn = None;
        self.store.put(project, file, open.table)
    }

    /// What the seat answered in its session, written under its heading: for a seat that cannot
    /// change the file by itself.
    pub fn answer(&mut self, project: i64, file: &str, text: &str) -> Done<()> {
        let (mut open, number) = self.waiting(project, file)?;
        let text = usable(text, &open.owner, open.marks)?;
        let ends = text.lines().last().is_some_and(|line| is_end(line, number));
        let end = open.marks.end_line(number);
        open.append(&if ends { text } else { format!("{text}\n\n{end}") })?;
        open.table.turn = None;
        self.store.put(project, file, open.table)
    }

    /// A line of the user's, between the turns.
    pub fn line(&mut self, project: i64, file: &str, text: &str, now: Now) -> Done<()> {
        let mut open = self.resting(project, file)?;
        let text = usable(text, &open.owner, open.marks)?;
        let when = in_language(open.marks.language, || now.words());
        let own = owner_heading(&open.owner, &when);
        let mut heading = own.clone();
        for n in 2.. {
            if !open.lines().contains(&heading.as_str()) {
                break;
            }
            heading = format!("{own} ({n})");
        }
        open.section(&heading, &text)?;
        self.store.put(project, file, open.table)
    }

    /// Writes the closing line. `summary` may be empty.
    pub fn close(&mut self, project: i64, file: &str, summary: &str, now: Now) -> Done<()> {
        let mut open = self.resting(project, file)?;
        let summary = match usable(summary, &open.owner, open.marks) {
            Err(TableError::Empty) => String::new(),
            other => other?,
        };
        open.section(open.marks.closed, &closing(open.marks, &summary, &open.owner, now))?;
        self.store.put(project, file, open.table)
    }

    /// The folder of a project that is known.
    pub(crate) fn known(&self, project: i64) -> Done<Root> {
        Ok(self.projects.get(&project).ok_or(TableError::NoProject)?.1.clone())
    }

    pub(crate) fn session(&self, project: i64, number: i64) -> Done<&Session> {
        let mut all = self.sessions.iter();
        all.find(|s| s.project == project && s.number == number).ok_or(TableError::NoSession)
    }

    fn barred(&self, project: i64, seats: &[Seat]) -> bool {
        // A maker that is not known may be any other.
        let one = seats.iter().all(|s| s.maker.is_some() && s.maker == seats[0].maker);
        !one && !self.allowed(project)
    }

    fn read(&mut self, project: i64, file: &str) -> Done<Open> {
        let root = self.known(project)?;
        if !file.ends_with(".md") || file.contains(['/', '\\']) {
            return Err(TableError::NoTable);
        }
        let path = Path::new(FOLDER).join(file);
        let text = match root.read(&path, LIMIT)? {
            Opened::Text(text) => text,
            Opened::ViewOnly(WhyViewOnly::NotUtf8) => return Err(TableError::NotUtf8),
            Opened::ViewOnly(WhyViewOnly::TooLarge { .. }) => return Err(TableError::TooLarge),
        };
        let lines: Vec<_> = text.text.lines().collect();
        let marks = Marks::of(&lines).ok_or(TableError::NotATable)?;
        let owner = marks.owner_in(&lines).unwrap_or(self.owner()).to_owned();
        let table = match self.store.table(project, file) {
            Some(table) => table.clone(),
            // From another computer, or what was kept is lost: taken as it is, with no sessions.
            None => {
                let paper = Paper::read(&lines, &owner, None).ok_or(TableError::NotATable)?;
                let table = Table {
                    sessions: vec![None; paper.seats.len()],
                    headings: paper.headings(&lines),
                    known: hashes(&lines),
                    ..Table::default()
                };
                self.store.put(project, file, table.clone())?;
                table
            }
        };
        Ok(Open { root, path, file: text, owner, marks, table })
    }

    /// Between two turns, with nothing that the user has not seen.
    fn resting(&mut self, project: i64, file: &str) -> Done<Open> {
        let open = self.read(project, file)?;
        let seen = open.see()?;
        if seen.paper.closed() {
            return Err(TableError::Closed);
        }
        if open.table.turn.is_some() {
            return Err(TableError::UnderWay);
        }
        if seen.clean() { Ok(open) } else { Err(TableError::Unseen) }
    }

    /// In a turn in which nothing is written yet. Gives its number too.
    fn waiting(&mut self, project: i64, file: &str) -> Done<(Open, u32)> {
        let open = self.read(project, file)?;
        let seen = open.see()?;
        let number = open.table.turn.as_ref().ok_or(TableError::NoTurn)?.number;
        if !seen.clean() {
            return Err(TableError::Unseen);
        }
        if open.written(&seen) { Err(TableError::Written) } else { Ok((open, number)) }
    }

    /// Everything that must hold before a seat gets a turn, or the text of its turn once more.
    fn ready(&mut self, project: i64, file: &str, seat: usize) -> Done<(Open, Seen, Session, u32)> {
        let open = self.read(project, file)?;
        let seen = open.see()?;
        if seen.paper.closed() {
            return Err(TableError::Closed);
        }
        if !seen.clean() {
            return Err(TableError::Unseen);
        }
        if self.barred(project, &seen.paper.seats) {
            return Err(TableError::Makers);
        }
        let number = match &open.table.turn {
            Some(turn) if turn.seat != seat => return Err(TableError::UnderWay),
            Some(_) if open.written(&seen) => return Err(TableError::Written),
            Some(turn) => turn.number,
            None => {
                let name = &seen.paper.seats.get(seat).ok_or(TableError::NoSession)?.name;
                let lines = open.lines();
                // A seat may have written such a heading by itself.
                let mut free = seen.paper.last_turn() + 1;
                while lines.contains(&turn_heading(open.marks, free, name).as_str()) {
                    free += 1;
                }
                free
            }
        };
        let session = open.table.sessions.get(seat).copied().flatten();
        let session = self.session(project, session.ok_or(TableError::NoSession)?)?.clone();
        let (now, then) = (seat_of(&session, &[]), &seen.paper.seats[seat]);
        // The session may have changed its account since it sat down.
        if (&now.program, &now.account, &now.maker) != (&then.program, &then.account, &then.maker) {
            return Err(TableError::OtherKind);
        }
        Ok((open, seen, session, number))
    }

    fn view(&self, project: i64, file: &str, open: &Open, seen: &Seen) -> View {
        let lines = open.lines();
        let paper = &seen.paper;
        let mut new = vec![false; lines.len()];
        // After its end a turn stays new until something else is written under it.
        let last = paper.sections.last().filter(|s| matches!(s.kind, Kind::Turn { .. }));
        let part = seen.part.clone().or(last.map(|s| s.from + 1..s.to));
        for n in seen.outside.iter().map(|o| o.lines.clone()).chain(part).flatten() {
            new[n] = true;
        }
        let holds =
            |line: usize| paper.sections.iter().position(|s| (s.from..s.to).contains(&line));
        let mut strayed: Vec<_> = seen
            .outside
            .iter()
            .map(|o| Strayed {
                // What is gone stood after the line above.
                section: holds(if o.lines.is_empty() {
                    o.lines.start.saturating_sub(1)
                } else {
                    o.lines.start
                }),
                line: o.lines.start + 1,
                added: o.lines.len(),
                gone: o.gone,
                heading: false,
            })
            .collect();
        strayed.extend(seen.headings.iter().map(|n| Strayed {
            section: holds(*n),
            line: n + 1,
            added: 1,
            gone: 0,
            heading: true,
        }));
        let section = |kind, heading: &str, number, seat, from: usize, to: usize| {
            let from = from + lines[from..to].iter().take_while(|l| l.trim().is_empty()).count();
            let to = from + trimmed(&lines[from..to]);
            SectionView {
                kind,
                heading: heading.trim_start_matches(['#', ' ']).into(),
                number,
                seat,
                text: lines[from..to].join("\n"),
                line: from + 1,
                added: runs(&new[from..to]),
                strayed: number.is_some_and(|n| open.table.strayed.contains(&n)),
            }
        };
        let sections: Vec<_> = paper
            .sections
            .iter()
            .map(|s| {
                let (kind, number, seat) = match s.kind {
                    Kind::Question => ("question", None, None),
                    Kind::Rules => ("rules", None, None),
                    Kind::Seats => ("seats", None, None),
                    Kind::Turn { number, seat } => ("turn", Some(number), seat),
                    Kind::Owner => ("owner", None, None),
                    Kind::Closed => ("closed", None, None),
                };
                section(kind, lines[s.from], number, seat, s.from + 1, s.to)
            })
            .collect();
        let seats = paper.seats.iter().enumerate().map(|(n, seat)| {
            let session = open.table.sessions.get(n).copied().flatten();
            let session = session.and_then(|s| self.session(project, s).ok());
            SeatView {
                name: seat.name.clone(),
                program: seat.program.clone(),
                account: seat.account.clone(),
                maker: seat.maker.clone(),
                session: session.map(|s| s.number),
                writes: session.is_none_or(|s| s.writes),
                turns: sections.iter().filter(|s| s.seat == Some(n)).count(),
            }
        });
        View {
            file: file.into(),
            title: paper.title.clone(),
            version: open.version(),
            size: open.file.text.chars().count(),
            closed: paper.closed(),
            seats: seats.collect(),
            top: section("top", "", None, None, 1, paper.sections[0].from),
            turns: paper.last_turn(),
            turn: open.table.turn.as_ref().map(|t| TurnView {
                number: t.number,
                seat: t.seat,
                since: t.since,
                handed: t.handed,
                begun: open.written(seen),
                ended: seen.ended,
            }),
            strayed,
            barred: self.barred(project, &paper.seats),
            sections,
        }
    }
}

/// A text of the user's or of a seat that the program itself is to write.
fn usable(text: &str, owner: &str, marks: &Marks) -> Done<String> {
    let text = usable_text(text)?;
    match text.lines().find(|line| reserved(line, owner, marks)) {
        Some(line) => Err(TableError::Reserved(line.trim().into())),
        None => Ok(text),
    }
}

pub(crate) fn usable_text(text: &str) -> Done<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = text.trim_matches('\n').trim_end();
    if text.trim().is_empty() { Err(TableError::Empty) } else { Ok(text.into()) }
}

/// How the file names this session, among those that already sit.
pub(crate) fn seat_of(session: &Session, others: &[Seat]) -> Seat {
    let program = clean_name(&session.program);
    let mut name = clean_name(session.name.as_deref().unwrap_or(""));
    if name.is_empty() {
        name.clone_from(&program);
    }
    let first = name.clone();
    for n in 2.. {
        if others.iter().all(|s| s.name != name) {
            break;
        }
        name = format!("{first} {n}");
    }
    let maker = session.maker.as_deref().map(clean_name).filter(|m| !m.is_empty());
    Seat { name, program, account: clean_name(&session.account), maker }
}

/// What stands after the last turn of this seat, before the turn that it gets now.
fn news_for(paper: &Paper, lines: &[&str], seat: usize, number: u32) -> Option<String> {
    let of = |s: &&crate::Section| matches!(s.kind, Kind::Turn { number: n, seat: Some(s) } if s == seat && n < number);
    let from = paper.sections.iter().rfind(of)?.to;
    let now = |s: &&crate::Section| matches!(s.kind, Kind::Turn { number: n, .. } if n == number);
    let to = paper.sections.iter().find(now).map_or(lines.len(), |s| s.from);
    let text = lines[from..to].join("\n").trim().to_owned();
    (!text.is_empty() && text.chars().count() <= NEWS).then_some(text)
}

fn runs(new: &[bool]) -> Vec<(usize, usize)> {
    let mut all: Vec<(usize, usize)> = vec![];
    for (n, _) in new.iter().enumerate().filter(|(_, new)| **new) {
        match all.last_mut() {
            Some((_, to)) if *to == n => *to = n + 1,
            _ => all.push((n, n + 1)),
        }
    }
    all
}
