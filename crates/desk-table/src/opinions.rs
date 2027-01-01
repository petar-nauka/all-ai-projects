//! Independent opinions: one question that several are asked at once, each without the answers of the others.
//! Until the last of them has ended, nothing here gives out a word of any answer. No file of a project is
//! written before the user asks for it.
use crate::cover::{covered, names_of};
use crate::opinion_words::{self as words, Compared, MOST, Paper, Quote, Written};
use crate::tables::{seat_of, usable_text};
use crate::words::FOLDER;
use crate::{Now, Seat, TableError, Tables};
use desk_files::{FileError, LineEndings};
use desk_words::Language;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::collections::hash_map::RandomState;
use std::fs::{self, File};
use std::hash::{BuildHasher, Hasher};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const FOLDER_OF_DATA: &str = "opinions";
const ENDING: &str = "sealed";
/// Windows asks for it again when it opens one. It is no password.
const PURPOSE: &str = "independent opinions that are kept";
/// A longer answer is not taken.
const LONGEST: usize = 200_000;

type Done<T> = Result<T, TableError>;

/// Who is to be asked, or to compare.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Who {
    Session(i64),
    /// One that is asked once, with nothing but the question. Its name is the one of its service.
    Model(Seat),
}

/// Why there is no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    /// It could not be given the text.
    NotSent,
    /// The program ended before it was asked.
    NotAsked,
    /// It has reached its limit, or the most for a day.
    Limit,
    Stopped,
    Fault,
    /// The program ended while it was asked. It may have answered, and that may have been paid.
    Lost,
    /// The user did not wait for it.
    Left,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum State {
    Waits,
    /// Its text is on its way. Kept before anything is sent, so that nothing is ever sent twice.
    Goes,
    /// It has the text; by the turn its answer is found.
    Asked(Option<String>),
    Answered {
        text: String,
        cut: bool,
    },
    Ended(Why),
}

impl State {
    fn over(&self) -> bool {
        matches!(self, Self::Answered { .. } | Self::Ended(_))
    }

    fn after_restart(&mut self, model: bool) -> bool {
        let why = match self {
            Self::Waits => Why::NotAsked,
            Self::Goes | Self::Asked(_) if model => Why::Lost,
            _ => return false,
        };
        *self = Self::Ended(why);
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Asked {
    seat: Seat,
    /// `None`: a model.
    session: Option<i64>,
    state: State,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Round {
    project: i64,
    question: String,
    language: String,
    since: u64,
    asked: Vec<Asked>,
    /// Which of them has which letter, drawn by lot when the last has ended. `None`: not yet.
    letters: Option<Vec<usize>>,
    named: bool,
    comparison: Option<Asked>,
    /// Which comparison that is, by the name that the window gave it: what comes of an earlier one is not taken for
    /// this one.
    mark: String,
    /// The letter that the user chose; the second `None`: neither.
    chosen: Option<Option<usize>>,
    /// The last file that was written of it.
    file: Option<String>,
}

/// One question in the list of a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpinionsRow {
    pub id: u64,
    /// The beginning of the question.
    pub title: String,
    pub asked: usize,
    /// How many have ended, with an answer or without.
    pub over: usize,
    pub open: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AskedView {
    pub name: String,
    pub program: String,
    pub account: String,
    pub maker: Option<String>,
    pub session: Option<i64>,
    /// `waits`, `goes`, `asked`, `answered` or `ended`.
    pub state: &'static str,
    pub turn: Option<String>,
    pub why: Option<Why>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpinionView {
    pub letter: &'static str,
    pub text: String,
    /// How many names are covered in it.
    pub covered: usize,
    pub recommends: Option<String>,
    pub risk: Option<String>,
    pub cut: bool,
    /// Its place in `asked`. `None`: the names are hidden.
    pub who: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComparisonView {
    pub mark: String,
    pub by: AskedView,
    pub text: Option<String>,
    pub cut: bool,
    /// Agreement, contradiction, a risk that only one saw, what each recommends. `None`: the text is not in
    /// this form, and is shown as it came.
    pub parts: Option<[Vec<crate::ComparisonLine>; 4]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpinionsView {
    pub id: u64,
    pub project: i64,
    pub question: String,
    /// Milliseconds since 1970.
    pub since: u64,
    pub asked: Vec<AskedView>,
    /// `None`: somebody is still awaited.
    pub opinions: Option<Vec<OpinionView>>,
    pub named: bool,
    /// Names that stand in the question itself. Without them the answers would say nothing, so these are not
    /// covered.
    pub uncovered: Vec<String>,
    pub comparison: Option<ComparisonView>,
    /// He has chosen. `chosen`: the letter, or `None` for neither.
    pub decided: bool,
    pub chosen: Option<usize>,
    pub file: Option<String>,
}

pub(crate) struct Opinions {
    folder: PathBuf,
    /// Whether they are written on the disk.
    keep: bool,
    all: BTreeMap<u64, Round>,
    unread: usize,
}

impl Opinions {
    /// `folder`: the one of the tables, among the data of the program.
    pub fn open(folder: &Path) -> Done<Self> {
        let folder = folder.join(FOLDER_OF_DATA);
        let mut own = Self { folder, keep: true, all: BTreeMap::new(), unread: 0 };
        own.sweep();
        for (id, path) in own.files().map_err(TableError::Kept)? {
            let round = fs::read(path).ok().and_then(|sealed| {
                let clear = desk_secrets::unseal(&sealed, PURPOSE).ok()?;
                serde_json::from_slice::<Round>(&clear).ok()
            });
            match round {
                Some(round) => {
                    own.all.insert(id, round);
                }
                None => own.unread += 1,
            }
        }
        let ids: Vec<u64> = own.all.keys().copied().collect();
        for id in ids {
            let round = own.all.get_mut(&id).expect("it was just read");
            if round.after_restart() {
                // What could not be written is found so again at the next start.
                let _ = own.save(id);
            }
        }
        Ok(own)
    }

    fn files(&self) -> io::Result<Vec<(u64, PathBuf)>> {
        let all = match self.folder.read_dir() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            all => all?,
        };
        let mut files = vec![];
        for entry in all {
            let path = entry?.path();
            let id = path.file_stem().and_then(|name| name.to_str()?.parse().ok());
            if let Some(id) = id.filter(|_| path.extension().is_some_and(|e| e == ENDING)) {
                files.push((id, path));
            }
        }
        Ok(files)
    }

    /// What a sudden end has left half written.
    fn sweep(&self) {
        for entry in self.folder.read_dir().into_iter().flatten().flatten() {
            if entry.path().extension().is_some_and(|ending| ending == "tmp") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    fn file(&self, id: u64) -> PathBuf {
        self.folder.join(format!("{id}.{ENDING}"))
    }

    /// In one step: after a crash the file is the old one or the new one.
    fn save(&self, id: u64) -> Done<()> {
        if !self.keep {
            return Ok(());
        }
        let write = || {
            let clear = serde_json::to_vec(&self.all[&id])?;
            let sealed = desk_secrets::seal(&clear, PURPOSE).map_err(io::Error::other)?;
            fs::create_dir_all(&self.folder)?;
            let temp = self.folder.join(format!("{id}.tmp"));
            let mut out = File::create(&temp)?;
            out.write_all(&sealed)?;
            out.sync_all()?;
            drop(out);
            fs::rename(&temp, self.file(id))
        };
        write().map_err(TableError::Kept)
    }

    fn remove(&self, id: u64) -> Done<()> {
        match fs::remove_file(self.file(id)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(TableError::Kept(e)),
            _ => Ok(()),
        }
    }

    pub fn forget_project(&mut self, project: i64) -> Done<()> {
        let of_it: Vec<u64> =
            self.all.iter().filter(|(_, r)| r.project == project).map(|(id, _)| *id).collect();
        for id in of_it {
            self.remove(id)?;
            self.all.remove(&id);
        }
        Ok(())
    }

    fn round(&self, id: u64) -> Done<&Round> {
        self.all.get(&id).ok_or(TableError::NoOpinions)
    }

    /// A change that stands only when it is on the disk as well.
    fn change<T>(&mut self, id: u64, how: impl FnOnce(&mut Round) -> Done<T>) -> Done<T> {
        let mut new = self.round(id)?.clone();
        let done = how(&mut new)?;
        let before = self.all.insert(id, new);
        if let Err(e) = self.save(id) {
            self.all.extend(before.map(|round| (id, round)));
            return Err(e);
        }
        Ok(done)
    }

    /// For what has come and may have been paid: it stands, also when the disk did not take it. The error
    /// then says that a restart would lose it.
    fn take(&mut self, id: u64, how: impl FnOnce(&mut Round) -> Done<()>) -> Done<()> {
        let round = self.all.get_mut(&id).ok_or(TableError::NoOpinions)?;
        how(round)?;
        self.save(id)
    }
}

impl Round {
    fn language(&self) -> Language {
        Language::of(&self.language).unwrap_or_default()
    }

    fn seat(&mut self, seat: usize) -> Done<&mut Asked> {
        if self.letters.is_some() {
            return Err(TableError::SeatEnded);
        }
        self.asked.get_mut(seat).ok_or(TableError::NoSession)
    }

    /// The comparison with this name. One in whose place another stands has ended.
    fn compares(&mut self, mark: &str) -> Done<&mut Asked> {
        let one = self.comparison.as_mut().ok_or(TableError::NoTurn)?;
        if self.mark == mark { Ok(one) } else { Err(TableError::SeatEnded) }
    }

    /// The end, when the last has ended: from here on nothing is added.
    fn end(&mut self) {
        if self.letters.is_none() && self.asked.iter().all(|one| one.state.over()) {
            let answered = |n: &usize| matches!(self.asked[*n].state, State::Answered { .. });
            let mut all: Vec<usize> = (0..self.asked.len()).filter(answered).collect();
            shuffle(&mut all);
            self.letters = Some(all);
        }
    }

    fn after_restart(&mut self) -> bool {
        let mut other = false;
        for one in self.asked.iter_mut().chain(&mut self.comparison) {
            other |= one.state.after_restart(one.session.is_none());
        }
        self.end();
        other
    }

    /// The answers in the order of their letters.
    fn answers(&self) -> Done<Vec<(usize, &str, bool)>> {
        let letters = self.letters.as_ref().ok_or(TableError::Awaited)?;
        let answer = |n: &usize| match &self.asked[*n].state {
            State::Answered { text, cut } => Some((*n, text.as_str(), *cut)),
            _ => None,
        };
        Ok(letters.iter().filter_map(answer).collect())
    }

    /// The names to be covered, and those that are not because they stand in the question.
    fn names(&self) -> (Vec<String>, Vec<String>) {
        parted(&self.question, self.asked.iter().chain(&self.comparison))
    }

    /// The answers as another model gets them, and as the page shows them while the names are hidden.
    fn hidden(&self) -> Done<Vec<(String, usize)>> {
        let names = self.names().0;
        Ok(self.answers()?.into_iter().map(|(_, text, _)| covered(text, &names)).collect())
    }

    fn compared(&self) -> Option<(&str, bool)> {
        match &self.comparison.as_ref()?.state {
            State::Answered { text, cut } => Some((text, *cut)),
            _ => None,
        }
    }

    fn wrong(&self, parts: Option<&[Vec<crate::ComparisonLine>; 4]>) -> usize {
        let quotes = parts.into_iter().flatten().flatten().flat_map(|line| &line.quotes);
        quotes.filter(|Quote { found, .. }| !found).count()
    }

    fn view(&self, id: u64) -> OpinionsView {
        let (names, uncovered) = self.names();
        let language = self.language();
        let shown = |text: &str| if self.named { (text.into(), 0) } else { covered(text, &names) };
        let opinion = |(at, (n, text, cut)): (usize, (usize, &str, bool))| {
            let (text, covered) = shown(text);
            let (recommends, risk) = words::two_lines(&text);
            let who = self.named.then_some(n);
            let letter = words::letter(at, language);
            OpinionView { letter, text, covered, recommends, risk, cut, who }
        };
        let opinions =
            self.answers().ok().map(|all| all.into_iter().enumerate().map(opinion).collect());
        let comparison = self.comparison.as_ref().map(|by| {
            let text = self.compared().map(|(text, _)| shown(text).0);
            ComparisonView {
                mark: self.mark.clone(),
                by: by.view(),
                parts: text.as_ref().and_then(|text| self.parts(text)),
                cut: self.compared().is_some_and(|(_, cut)| cut),
                text,
            }
        });
        OpinionsView {
            id,
            project: self.project,
            question: self.question.clone(),
            since: self.since,
            asked: self.asked.iter().map(Asked::view).collect(),
            opinions,
            named: self.named,
            uncovered,
            comparison,
            decided: self.chosen.is_some(),
            chosen: self.chosen.flatten(),
            file: self.file.clone(),
        }
    }

    /// Its quotations are of the answers as it got them, whether or not the names are shown by now.
    fn parts(&self, text: &str) -> Option<[Vec<crate::ComparisonLine>; 4]> {
        let answers: Vec<String> = self.hidden().ok()?.into_iter().map(|(text, _)| text).collect();
        words::read(text, &answers, self.language())
    }

    fn paper(&self, when: Now) -> Done<String> {
        let names = self.names().0;
        let shown = |text: &str| if self.named { text.into() } else { covered(text, &names).0 };
        let answers: Vec<(usize, String, bool)> =
            self.answers()?.into_iter().map(|(n, text, cut)| (n, shown(text), cut)).collect();
        let name = |seat: &Seat| {
            let program = Some(&seat.program).filter(|program| **program != seat.name);
            [Some(&seat.name), program]
                .into_iter()
                .flatten()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        };
        let silent: Vec<String> = self
            .asked
            .iter()
            .filter(|one| matches!(one.state, State::Ended(_)))
            .map(|one| name(&one.seat))
            .collect();
        let silent = (!silent.is_empty())
            .then(|| if self.named { silent.join("; ") } else { silent.len().to_string() });
        let comparison = self.compared().map(|(text, _)| shown(text));
        Ok(words::paper(&Paper {
            language: self.language(),
            question: &self.question,
            opinions: answers
                .iter()
                .map(|(n, text, cut)| Written {
                    name: self.named.then(|| name(&self.asked[*n].seat)),
                    text,
                    cut: *cut,
                })
                .collect(),
            silent,
            comparison: comparison.as_deref().zip(self.comparison.as_ref()).map(|(text, by)| {
                Compared {
                    by: self.named.then(|| name(&by.seat)),
                    text,
                    wrong: self.wrong(self.parts(text).as_ref()),
                }
            }),
            chosen: self.chosen,
            when,
        }))
    }
}

impl Asked {
    fn view(&self) -> AskedView {
        let Seat { name, program, account, maker } = self.seat.clone();
        let (state, turn, why) = match &self.state {
            State::Waits => ("waits", None, None),
            State::Goes => ("goes", None, None),
            State::Asked(turn) => ("asked", turn.clone(), None),
            State::Answered { .. } => ("answered", None, None),
            State::Ended(why) => ("ended", None, Some(*why)),
        };
        AskedView { name, program, account, maker, session: self.session, state, turn, why }
    }

    /// Only once from `Waits`: a second press finds it on its way.
    fn goes(&mut self) -> Done<()> {
        if self.state != State::Waits {
            return Err(TableError::UnderWay);
        }
        self.state = State::Goes;
        Ok(())
    }

    fn given(&mut self, turn: Option<String>) -> Done<()> {
        // The answer may have been faster.
        if self.state.over() {
            return Ok(());
        }
        if self.state == State::Waits {
            return Err(TableError::NoTurn);
        }
        self.state = State::Asked(turn);
        Ok(())
    }

    fn answered(&mut self, text: &str, cut: bool) -> Done<()> {
        match self.state {
            State::Goes | State::Asked(_) => {}
            State::Waits => return Err(TableError::NoTurn),
            _ => return Err(TableError::SeatEnded),
        }
        let text = usable_text(text)?;
        if text.len() > LONGEST {
            return Err(TableError::TooLarge);
        }
        self.state = State::Answered { text, cut };
        Ok(())
    }

    fn ended(&mut self, why: Why) -> Done<()> {
        if self.state.over() {
            return Err(TableError::SeatEnded);
        }
        self.state = State::Ended(why);
        Ok(())
    }
}

/// The answer and its question: which project, which question, which of those that were asked.
impl Tables {
    /// By the choice of the user for all texts. `false`: they live as long as the program, and what was
    /// written before is taken from the disk.
    pub fn keep_opinions(&mut self, keep: bool) -> Done<()> {
        self.opinions.keep = keep;
        if keep {
            let ids: Vec<u64> = self.opinions.all.keys().copied().collect();
            return ids.into_iter().try_for_each(|id| self.opinions.save(id));
        }
        self.opinions.sweep();
        for (id, _) in self.opinions.files().map_err(TableError::Kept)? {
            self.opinions.remove(id)?;
        }
        self.opinions.unread = 0;
        Ok(())
    }

    /// How many on the disk could not be opened: of another user of Windows, or damaged. They stay there.
    pub fn unread_opinions(&self) -> usize {
        self.opinions.unread
    }

    /// The text that each of them gets, to be read before it goes.
    pub fn opinions_text(question: &str) -> Done<String> {
        let question = usable_text(question).map_err(|_| TableError::NoQuestion)?;
        Ok(words::ask(&question, desk_words::now()))
    }

    /// The names that will not be covered, because they stand in the question itself: to be read before it goes.
    pub fn names_in_question(
        &self,
        project: i64,
        question: &str,
        whom: &[Who],
    ) -> Done<Vec<String>> {
        let seats = whom.iter().map(|who| self.asked(project, who, &[]));
        let seats = seats.collect::<Done<Vec<Asked>>>()?;
        Ok(parted(question, seats.iter()).1)
    }

    /// The newest first.
    pub fn list_opinions(&self, project: i64) -> Vec<OpinionsRow> {
        let of_it = self.opinions.all.iter().rev().filter(|(_, round)| round.project == project);
        of_it
            .map(|(id, round)| OpinionsRow {
                id: *id,
                title: round.question.lines().next().unwrap_or("").chars().take(80).collect(),
                asked: round.asked.len(),
                over: round.asked.iter().filter(|one| one.state.over()).count(),
                open: round.letters.is_some(),
            })
            .collect()
    }

    pub fn look_at_opinions(&self, id: u64) -> Done<OpinionsView> {
        Ok(self.opinions.round(id)?.view(id))
    }

    /// Writes down whom the question is for. Nothing is sent: see `ask_for_opinion`.
    pub fn begin_opinions(&mut self, project: i64, question: &str, whom: &[Who]) -> Done<u64> {
        self.known(project)?;
        let question = usable_text(question).map_err(|_| TableError::NoQuestion)?;
        let mut asked: Vec<Asked> = vec![];
        for who in whom {
            let one = self.asked(project, who, &asked)?;
            let again = asked.iter().any(|before| match one.session {
                Some(_) => before.session == one.session,
                None => before.session.is_none() && before.seat == one.seat,
            });
            if !again {
                asked.push(one);
            }
        }
        if asked.len() < 2 {
            return Err(TableError::FewSeats);
        }
        if asked.len() > MOST {
            return Err(TableError::ManySeats);
        }
        let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let since = since.as_millis() as u64;
        let own = &mut self.opinions;
        // Never the number of one that is there, also of one that could not be opened.
        let mut id = own.all.keys().next_back().map_or(since, |last| since.max(last + 1));
        while own.file(id).exists() {
            id += 1;
        }
        let round = Round {
            project,
            question,
            language: desk_words::now().word().into(),
            since,
            asked,
            letters: None,
            named: false,
            comparison: None,
            mark: String::new(),
            chosen: None,
            file: None,
        };
        own.all.insert(id, round);
        if let Err(e) = own.save(id) {
            own.all.remove(&id);
            return Err(e);
        }
        Ok(id)
    }

    /// The text for this one, to be sent now, once. After an error nothing may be sent.
    pub fn ask_for_opinion(&mut self, id: u64, seat: usize) -> Done<String> {
        self.opinions.change(id, |round| {
            round.seat(seat)?.goes()?;
            Ok(words::ask(&round.question, round.language()))
        })
    }

    /// It has the text. `turn`: by which its answer will be known; `None` in a terminal.
    pub fn opinion_given(&mut self, id: u64, seat: usize, turn: Option<String>) -> Done<()> {
        self.opinions.take(id, |round| {
            // All may have ended while this was on its way.
            if round.letters.is_some() { Ok(()) } else { round.seat(seat)?.given(turn) }
        })
    }

    pub fn opinion_answered(&mut self, id: u64, seat: usize, text: &str, cut: bool) -> Done<()> {
        self.opinions.take(id, |round| {
            round.seat(seat)?.answered(text, cut)?;
            round.end();
            Ok(())
        })
    }

    /// There will be no answer, or the user does not wait for it (`Why::Left`).
    pub fn opinion_ended(&mut self, id: u64, seat: usize, why: Why) -> Done<()> {
        self.opinions.take(id, |round| {
            round.seat(seat)?.ended(why)?;
            round.end();
            Ok(())
        })
    }

    /// The text for whoever is to compare, to be read before it goes. The answers in it have letters and no
    /// names. Here a model reads for the first time what another has written, so the choice of the user
    /// about the makers in this project is asked.
    pub fn comparison_text(&self, id: u64, by: &Who) -> Done<String> {
        let round = self.opinions.round(id)?;
        let by = self.asked(round.project, by, &[])?;
        self.text_to_compare(round, &by)
    }

    /// The same text, to be sent now, once. In the place of an earlier comparison. `mark`: a new name, by which the three
    /// after this one say which comparison they mean.
    pub fn ask_to_compare(&mut self, id: u64, by: &Who, mark: &str) -> Done<String> {
        let round = self.opinions.round(id)?;
        let mut by = self.asked(round.project, by, &[])?;
        if round.comparison.as_ref().is_some_and(|now| !now.state.over()) {
            return Err(TableError::UnderWay);
        }
        let text = self.text_to_compare(round, &by)?;
        by.goes()?;
        self.opinions.change(id, |round| {
            round.comparison = Some(by);
            round.mark = mark.into();
            Ok(text)
        })
    }

    pub fn comparison_given(&mut self, id: u64, mark: &str, turn: Option<String>) -> Done<()> {
        self.opinions.take(id, |round| round.compares(mark)?.given(turn))
    }

    pub fn compared(&mut self, id: u64, mark: &str, text: &str, cut: bool) -> Done<()> {
        self.opinions.take(id, |round| round.compares(mark)?.answered(text, cut))
    }

    pub fn comparison_ended(&mut self, id: u64, mark: &str, why: Why) -> Done<()> {
        self.opinions.take(id, |round| round.compares(mark)?.ended(why))
    }

    /// For good.
    pub fn show_names(&mut self, id: u64) -> Done<()> {
        self.opinions.change(id, |round| {
            round.answers()?;
            round.named = true;
            Ok(())
        })
    }

    /// `None`: neither. It shows the names too.
    pub fn choose_opinion(&mut self, id: u64, letter: Option<usize>) -> Done<()> {
        self.opinions.change(id, |round| {
            let many = round.answers()?.len();
            if letter.is_some_and(|at| at >= many) {
                return Err(TableError::NoSession);
            }
            round.chosen = Some(letter);
            round.named = true;
            Ok(())
        })
    }

    /// Makes a new file in the project, as the page shows it now: with the names, or with letters and covered
    /// words. A file from before stays as it is. Gives its name in the folder of the tables.
    pub fn write_opinions(&mut self, id: u64, now: Now) -> Done<String> {
        let round = self.opinions.round(id)?;
        let text = round.paper(now)?;
        if round.letters.as_ref().is_none_or(Vec::is_empty) {
            return Err(TableError::NothingThere);
        }
        let root = self.known(round.project)?;
        match root.create_folder(Path::new(FOLDER)) {
            Ok(()) | Err(FileError::AlreadyExists) => {}
            Err(e) => return Err(e.into()),
        }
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
        self.opinions.take(id, |round| {
            round.file = Some(file.clone());
            Ok(())
        })?;
        Ok(file)
    }

    /// Takes them from the program. A file in the project stays.
    pub fn forget_opinions(&mut self, id: u64) -> Done<()> {
        self.opinions.round(id)?;
        self.opinions.remove(id)?;
        self.opinions.all.remove(&id);
        Ok(())
    }

    fn text_to_compare(&self, round: &Round, by: &Asked) -> Done<String> {
        let answers: Vec<String> = round.hidden()?.into_iter().map(|(text, _)| text).collect();
        if answers.len() < 2 {
            return Err(TableError::FewSeats);
        }
        // One that is not known may be any other. The service of a model is another place than the program of the same
        // maker: what a session has written, with what it quotes of the project, goes there now.
        let own = |one: &Asked| {
            one.seat.maker == by.seat.maker && (by.session.is_some() || one.session.is_none())
        };
        let mut all = round.answers()?.into_iter().map(|(n, ..)| &round.asked[n]);
        let one = by.seat.maker.is_some() && all.all(own);
        if !one && !self.allowed(round.project) {
            return Err(TableError::Makers);
        }
        Ok(words::compare(&round.question, &answers, round.language()))
    }

    fn asked(&self, project: i64, who: &Who, others: &[Asked]) -> Done<Asked> {
        let others: Vec<Seat> = others.iter().map(|one| one.seat.clone()).collect();
        let (seat, session) = match who {
            Who::Session(number) => {
                (seat_of(self.session(project, *number)?, &others), Some(*number))
            }
            Who::Model(seat) => (seat.clone(), None),
        };
        Ok(Asked { seat, session, state: State::Waits })
    }
}

/// The names of these, without and with those that stand in the question.
fn parted<'a>(question: &str, all: impl Iterator<Item = &'a Asked>) -> (Vec<String>, Vec<String>) {
    let mut names: Vec<String> =
        all.flat_map(|one| names_of(&one.seat, one.session.is_none())).collect();
    names.sort();
    names.dedup();
    names.into_iter().partition(|name| covered(question, std::slice::from_ref(name)).1 == 0)
}

/// By lot. The numbers are the ones with which the system seeds every table of the standard library.
fn shuffle(all: &mut [usize]) {
    for last in (1..all.len()).rev() {
        let number = RandomState::new().build_hasher().finish();
        all.swap(last, (number % (last as u64 + 1)) as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_order_comes_by_lot() {
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..600 {
            let mut all = [0, 1, 2];
            shuffle(&mut all);
            seen.insert(all);
        }
        assert_eq!(seen.len(), 6);
    }
}
