//! A project goes out into one file. It is written whole beside its place, read back from the
//! disk, and only then gets its name.

use crate::carried::{NUMBERS, State, new_mark};
use crate::cipher::Password;
use crate::disk::{self, Disk, Guarded};
use crate::form::*;
use crate::kept::{self, Kept, Text, Thing};
use crate::lock::{INNER, Locker, WORDS};
use crate::look::{Found, frame, time_of, walk};
use crate::names::Goes;
use crate::records::{self, Homes, Lines};
use crate::zip::{Failed, Limits, SMALL, Sum, Tell, Writer};
use crate::{Choice, Go, Parcels, Refused, Step, git, hex, names, now, texts};
use desk_words::{NAME, name, say, text};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// So often is a file read that changes under the reading, and a history in which Git writes.
const TRIES: usize = 3;
/// What is packed already, and does not become smaller.
const PACKED: [&str; 22] = [
    "png", "jpg", "jpeg", "gif", "webp", "avif", "mp3", "m4a", "ogg", "mp4", "mov", "mkv", "webm",
    "zip", "gz", "7z", "rar", "docx", "xlsx", "pptx", "woff2", "pack",
];
/// The name of a file that is not whole yet begins as the real one and ends so.
const UNFINISHED: &str = "недовършен";
/// For the frame of a kept text, a picture or a draft: its name is ours and short, and a text
/// calls its account by the name that he gave it.
pub const KEPT_FRAME: u64 = 1024;
/// For what ends the file after its last part.
const END: u64 = 256;

pub struct Save<'a> {
    /// The number of the project in the database.
    pub project: i64,
    pub folder: PathBuf,
    pub rows: &'a Project<i64>,
    /// Of all confirmed accounts: they are taken out of every text.
    pub emails: Vec<String>,
    pub accounts: Vec<Known>,
    /// Nothing without the tick „С файловете на проекта“.
    pub files: Option<&'a Choice>,
    /// The folders of the accounts of Claude Code. Empty without the tick for its records: then the
    /// library does not know where they are.
    pub records: Homes,
    /// Go on when a file of the project or a record does not open.
    pub without_unread: bool,
    /// Nothing without the tick „Заключи файла с парола“.
    pub password: Option<&'a Password>,
}

#[derive(Debug)]
pub struct Saved {
    /// Where it is: the name may have got a number.
    pub path: PathBuf,
    pub len: u64,
    pub left_out: Vec<LeftOut>,
    /// The sessions of Claude Code whose conversation has no record that was found. Empty without the
    /// tick for the records.
    pub no_record: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Size {
    pub many: usize,
    pub len: u64,
    /// What the file gets for them besides their bytes, at most.
    pub frame: u64,
}

impl Size {
    /// Both.
    pub fn and(self, other: Self) -> Self {
        Self {
            many: self.many + other.many,
            len: self.len + other.len,
            frame: self.frame + other.frame,
        }
    }
}

/// What the kept conversations call an account of this computer, in the file.
pub fn account_name(known: &[Known], id: &str) -> Option<String> {
    let known = known.iter().find(|k| k.id == id)?;
    Some(format!("{} · {}", known.account.program, known.account.name))
}

/// How a session stands: the sum of what he sees of it in the list, and after a blank that of its
/// texts without the hours of their writing.
pub fn session_sum<K>(session: &Session<K>, texts: &BTreeMap<Text, String>) -> String {
    let own = (&session.name, session.closed, &session.model, &session.effort);
    let row = Sha256::digest(serde_json::to_vec(&own).unwrap_or_default());
    let mut sum = Sha256::new();
    for (text, of) in texts {
        sum.update(format!("{text:?} {of}\n"));
    }
    format!("{} {}", hex(&row), hex(&sum.finalize()))
}

/// A draft, by the path in the project of the file that it is of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Drafted {
    pub path: String,
    pub goes: Goes,
}

/// The path in the project that a draft is of. Nothing when it is not a draft.
pub fn draft_of(bytes: &[u8]) -> Option<&str> {
    let mut lines = std::str::from_utf8(bytes).ok()?.lines();
    (lines.next()? == "desk-draft 1").then(|| lines.nth(1))?
}

/// Where the bytes of the usual file go.
enum To<'a> {
    Disk(Guarded<'a>),
    Locked(Box<Locker<'a>>),
}

impl Write for To<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self {
            Self::Disk(to) => to.write(bytes),
            Self::Locked(to) => to.write(bytes),
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Disk(to) => to.flush(),
            Self::Locked(to) => to.flush(),
        }
    }
}

impl Seek for To<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        match self {
            Self::Disk(file) => file.seek(to),
            Self::Locked(file) => file.seek(to),
        }
    }
}

/// What changed after a part of it was locked and written, which cannot be taken back.
pub enum Torn {
    File(String),
    History,
}

type WritePart<'a, 'f> = &'f mut dyn FnMut(&mut Writer<To<'a>>, Tell) -> Result<Sum, Failed>;

/// The file while it is written, and how far it is.
pub struct Out<'a, 'g> {
    zip: Writer<To<'a>>,
    pub parts: Vec<Part>,
    /// After an error that has this, the whole file may be begun anew.
    torn: Option<Torn>,
    done: u64,
    all: u64,
    go: Go<'g>,
}

impl<'a, 'g> Out<'a, 'g> {
    /// Begins a new file. `all` is no less than what will be written.
    pub fn begin(
        path: &Path,
        disk: &'a dyn Disk,
        password: Option<&Password>,
        all: u64,
        go: Go<'g>,
    ) -> io::Result<Self> {
        let (to, limits) = (Guarded { file: File::create_new(path)?, disk }, Limits::default());
        let zip = match password {
            None => Writer::new(To::Disk(to), limits),
            Some(password) => {
                let words = locked_readme().into_bytes();
                let locker = Locker::begin(to, password, words, now(), all, limits)?;
                Writer::only_on(To::Locked(Box::new(locker)), limits)
            }
        };
        Ok(Self { zip, parts: vec![], torn: None, done: 0, all, go })
    }

    /// Writes the end, waits until all is on the disk, and gives the length.
    pub fn end(self, words: &str) -> io::Result<u64> {
        let (guarded, len) = match self.zip.end(words)? {
            (To::Disk(to), len) => (to, len),
            (To::Locked(locker), _) => locker.end()?,
        };
        // A part that was read twice may have left something after the end.
        guarded.file.set_len(len)?;
        guarded.file.sync_all()?;
        Ok(len)
    }

    fn part(
        &mut self,
        name: &str,
        time: u64,
        len: u64,
        stored: bool,
        from: &mut dyn Read,
    ) -> Result<String, Failed> {
        self.any_part(name, time, len, &mut |zip, tell| {
            zip.part(name, time, len, stored, &mut *from, tell)
        })
    }

    fn any_part(
        &mut self,
        name: &str,
        time: u64,
        len: u64,
        write: WritePart<'a, '_>,
    ) -> Result<String, Failed> {
        let (go, all) = (&mut self.go, self.all);
        let mut done = self.done;
        let mut tell = |n: u64| {
            done = (done + n).min(all);
            go(Step { done, all })
        };
        let sum = hex(&write(&mut self.zip, &mut tell)?);
        self.done = done;
        self.parts.push(Part { name: name.into(), len, time, sum: sum.clone() });
        Ok(sum)
    }

    pub fn bytes(&mut self, name: &str, time: u64, bytes: &[u8]) -> Result<String, Refused> {
        self.part(name, time, bytes.len() as u64, false, &mut &bytes[..]).map_err(why)
    }

    fn folder(&mut self, name: &str) -> Result<(), Refused> {
        self.part(&format!("{name}/"), 0, 0, true, &mut io::empty()).map(|_| ()).map_err(why)
    }

    /// A record of Claude Code, down to its last whole line. `false` as with a file.
    fn record(&mut self, name: &str, path: &Path) -> Result<bool, Refused> {
        for _ in 0..TRIES {
            let mut lines = match Lines::open(path) {
                Ok(lines) => lines,
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(true),
                Err(_) => continue,
            };
            let (time, len) = (lines.time, lines.len);
            let done = match self.zip.goes_back() || len <= SMALL {
                true => self.part(name, time, len, false, &mut lines),
                false => self.any_part(name, time, len, &mut |zip, tell| {
                    zip.part_twice(name, time, len, false, &mut lines, tell)
                }),
            };
            match done {
                Ok(_) => return Ok(true),
                Err(Failed::Changed | Failed::Source(_)) => {}
                Err(Failed::Torn) => {
                    self.torn = Some(Torn::File(name.into()));
                    return Err(Refused::NotRead(vec![name.into()]));
                }
                Err(e) => return Err(why(e)),
            }
        }
        Ok(false)
    }

    /// One file as it is on the disk. `false`: it did not open, or it went on changing.
    pub fn file(&mut self, name: &str, path: &Path, stored: bool) -> Result<bool, Refused> {
        for _ in 0..TRIES {
            let open = File::open(path).and_then(|file| Ok((file.metadata()?, file)));
            let (about, mut file) = match open {
                Ok(open) => open,
                // Somebody took it away meanwhile: it is no part of the project any more.
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(true),
                Err(_) => continue,
            };
            let (time, len) = (time_of(&about), about.len());
            let done = match self.zip.goes_back() || len <= SMALL {
                true => self.part(name, time, len, stored, &mut file),
                false => self.any_part(name, time, len, &mut |zip, tell| {
                    zip.part_twice(name, time, len, stored, &mut file, tell)
                }),
            };
            match done {
                Ok(_) => return Ok(true),
                Err(Failed::Changed | Failed::Source(_)) => {}
                Err(Failed::Torn) => {
                    let name = name.strip_prefix("files/").unwrap_or(name).to_string();
                    self.torn = Some(Torn::File(name.clone()));
                    return Err(Refused::NotRead(vec![name]));
                }
                Err(e) => return Err(why(e)),
            }
        }
        Ok(false)
    }
}

fn why(e: Failed) -> Refused {
    match e {
        Failed::Stopped => Refused::Stopped,
        Failed::Target(e) => broke(e),
        Failed::Source(e) => Refused::Disk(e),
        Failed::Changed | Failed::Torn => Refused::Disk(ErrorKind::InvalidData.into()),
    }
}

fn broke(e: io::Error) -> Refused {
    if e.kind() == ErrorKind::FileTooLarge { Refused::TooLargeForDisk } else { Refused::Broke }
}

pub fn is_packed(name: &str) -> bool {
    let end = name.rsplit_once('.').map(|(_, end)| end.to_lowercase());
    end.is_some_and(|end| PACKED.contains(&end.as_str()))
}

impl Parcels {
    /// Writes the project into one file at `to`. When there is a file with this name, the new one
    /// gets a number. After an error or a stop no new file is there.
    pub fn save(&self, what: &Save, to: &Path, go: Go) -> Result<Saved, Refused> {
        what.password.map_or(Ok(()), Password::good)?;
        let count = match what.files {
            Some(choice) => {
                let mut seen = |_| go(Step { done: 0, all: 0 });
                walk(&what.folder, &choice.again, &mut seen)?.chosen(choice)
            }
            None => Default::default(),
        };
        let kept = Kept::of(&self.data, what.project);
        let ids: Vec<_> = what.rows.sessions.iter().map(|s| s.id).collect();
        let folder = to.parent().filter(|f| !f.as_os_str().is_empty()).ok_or(Refused::Broke)?;

        let own = self.kept(what.project, what.rows)?;
        let own = own.and(self.records(&what.folder, what.rows, &what.accounts, &what.records)?);
        let all = self.most(&count, own, what.rows, what.password.is_some());
        let room = self.disk.room(folder).map_err(|_| Refused::Broke)?;
        if all > room.free {
            return Err(Refused::NoRoom { free: room.free, needed: all });
        }
        if room.most.is_some_and(|most| all > most) {
            return Err(Refused::TooLargeForDisk);
        }

        let computer = self.this_computer()?;
        let mut line = self.line_with(what.project, &what.folder, &ids)?;
        let new = unfinished(to);
        let no_record = no_record_of(what)?;
        let made = self.write(what, &count, &kept, &line, &computer, &new, all, go);
        let made = made.and_then(|(about, sums, len)| {
            // The check has steps of its own: here they are the second half.
            let mut tell = |step: Step| {
                let done = (step.done as f64 / step.all.max(1) as f64 * all as f64) as u64;
                go(Step { done: all + done.min(all), all: all * 2 })
            };
            self.checked(&new, what.password, &mut tell).map_err(|e| match e {
                Refused::Stopped => e,
                // What was just written is not what the disk gives back.
                _ => Refused::Broke,
            })?;
            self.remember(what.project, &mut line, &about, &State::of(&about, &sums))?;
            Ok((free_name(&new, to)?, about, len))
        });
        match made {
            Ok((path, about, len)) => Ok(Saved { path, len, left_out: about.left_out, no_record }),
            Err(e) => {
                let _ = fs::remove_file(&new);
                Err(e)
            }
        }
    }

    /// The texts, the pictures and the drafts of a project, which are not in its folder: how many
    /// they are and how large. They go into every file.
    pub fn kept(&self, project: i64, rows: &Project<i64>) -> Result<Size, Refused> {
        let kept = Kept::of(&self.data, project);
        let mut all = Size::default();
        let mut add = |path: &Path| {
            let len = fs::metadata(path).map_or(0, |about| about.len());
            all.len += len;
            all.many += 1;
            all.frame += KEPT_FRAME + len / 1000;
        };
        for session in &rows.sessions {
            kept.texts(session.id).iter().for_each(|(path, _)| add(path));
            kept.pictures_of(session.id)?.iter().for_each(|(path, _)| add(path));
        }
        for tab in rows.left.iter().flat_map(|left| &left.plain) {
            Some(kept.plain(tab.number)).filter(|path| path.is_file()).iter().for_each(|p| add(p));
        }
        kept.drafts()?.iter().for_each(|(path, _)| add(path));
        Ok(all)
    }

    /// The records of Claude Code of a project: how many they are and how large. **It looks into the
    /// folders of the accounts**, so it is called only after he set their tick.
    pub fn records(
        &self,
        folder: &Path,
        rows: &Project<i64>,
        accounts: &[Known],
        homes: &Homes,
    ) -> Result<Size, Refused> {
        let mut all = Size::default();
        for path in records_of(folder, rows, accounts, homes)?.values() {
            let len = fs::symlink_metadata(path).map_or(0, |about| about.len());
            let frame = KEPT_FRAME + len / 1000;
            all = all.and(Size { many: 1, len, frame });
        }
        Ok(all)
    }

    /// The drafts of a project, and which of them a saving takes.
    pub fn drafts_go(&self, project: i64) -> io::Result<Vec<Drafted>> {
        let mut all = vec![];
        for (path, _) in Kept::of(&self.data, project).drafts()? {
            let Some((_, bytes)) = there(&path)? else { continue };
            // One that is damaged stands among what stayed out, when the file is ready.
            if let Some(of) = draft_of(&bytes) {
                all.push(Drafted { path: of.into(), goes: names::goes(of) });
            }
        }
        Ok(all)
    }

    /// How long the file will be at most, when nothing changes until then: nothing is counted as
    /// packed. `count` is what goes, by [`crate::Count::chosen`], and `kept` is from
    /// [`Parcels::kept`].
    pub fn most(&self, count: &crate::Count, kept: Size, rows: &Project<i64>, locked: bool) -> u64 {
        let mark = "0".repeat(new_mark().len());
        let about = About {
            form: FORM,
            program: self.program.clone(),
            at: u64::MAX,
            computer: Computer { mark: mark.clone(), name: self.computer.clone() },
            number: mark.clone(),
            before: vec![mark.clone(); NUMBERS],
            mark: mark.clone(),
            files: false,
            git: false,
            left_out: count.left_out.clone(),
            project: rows.renamed(|_| Some(mark.clone())).expect("each has a mark"),
        };
        let about = serde_json::to_vec_pretty(&about).map_or(0, |bytes| bytes.len());
        // How each history and each session stands. The lines of the parts are in their frames.
        let stands = count.git.iter().map(|repo| repo.path.len() + 80).sum::<usize>();
        let sums = 64 + stands + 200 * rows.sessions.len();
        let part = |(name, len): (&str, usize)| len as u64 + frame(name.len(), len as u64);
        let own = [
            (README, readme(&rows.name, &self.computer, true).len()),
            (ABOUT, about),
            (SUMS, sums),
        ];
        let around = [(WORDS, locked_readme().len()), (INNER, 0)];

        let found = count.files.iter().chain(&count.git).map(|f| f.len + f.frame).sum::<u64>();
        let empty = count.empty.iter().map(|path| frame(path.len(), 0)).sum::<u64>();
        let own = own.map(part).iter().sum::<u64>() + END;
        let around = if locked { around.map(part).iter().sum::<u64>() + END } else { 0 };
        found + empty + kept.len + kept.frame + own + around
    }

    /// Writes all of it. When something changes after it was locked and written, it is begun anew.
    #[expect(clippy::too_many_arguments)]
    fn write(
        &self,
        what: &Save,
        count: &crate::Count,
        kept: &Kept,
        line: &crate::carried::Line,
        computer: &Computer,
        new: &Path,
        all: u64,
        go: Go,
    ) -> Result<(About, Sums, u64), Refused> {
        let (mut without, mut tries) = (BTreeSet::new(), 0);
        loop {
            let _ = fs::remove_file(new);
            let mut go = |step: Step| go(Step { done: step.done, all: all * 2 });
            let begun = Out::begin(new, &*self.disk, what.password, all, &mut go);
            let mut out = begun.map_err(|e| match e.kind() {
                ErrorKind::PermissionDenied => Refused::Disk(e),
                _ => Refused::Broke,
            })?;
            let done = self.fill(&mut out, what, count, kept, line, computer, &without);
            match (done, out.torn.take()) {
                (Ok((about, sums, words)), _) => {
                    return Ok((about, sums, out.end(&words).map_err(broke)?));
                }
                (Err(_), Some(Torn::File(name))) if what.without_unread => {
                    without.insert(name);
                }
                (Err(_), Some(Torn::History)) if tries + 1 < TRIES => tries += 1,
                (Err(e), _) => return Err(e),
            }
        }
    }

    /// Writes every part, and gives the words for the end.
    #[expect(clippy::too_many_arguments)]
    fn fill(
        &self,
        out: &mut Out,
        what: &Save,
        count: &crate::Count,
        kept: &Kept,
        line: &crate::carried::Line,
        computer: &Computer,
        without: &BTreeSet<String>,
    ) -> Result<(About, Sums, String), Refused> {
        let at = now();
        let mut left_out = count.left_out.clone();
        let is_record = |path: &&String| matches!(kept::thing(path), Some(Thing::Record(_)));
        // A record is told by the name of its session.
        let unread = without
            .iter()
            .filter(|path| !is_record(path))
            .map(|path| LeftOut { path: path.clone(), why: Why::Unread });
        left_out.extend(unread);

        let records = records_of(&what.folder, what.rows, &what.accounts, &what.records)?;
        let words = readme(&what.rows.name, &self.computer, !records.is_empty());
        out.bytes(README, at, words.as_bytes())?;
        let choice = what.files.cloned().unwrap_or_default();
        // Without them the folder is not needed, and may be gone.
        if what.files.is_some() {
            self.files(out, what, &count.files, without, &mut left_out)?;
        }
        for folder in &count.empty {
            out.folder(&format!("files/{folder}"))?;
        }
        let mut sums = Sums::default();
        for repo in &count.git {
            let stands = history(out, &what.folder, &repo.path)?;
            sums.git.insert(repo.path.clone(), stands);
        }

        let rows = what.rows.renamed(|id| line.sessions.get(id).cloned());
        let rows = rows.ok_or_else(|| Refused::Disk(ErrorKind::NotFound.into()))?;
        for (session, own) in what.rows.sessions.iter().zip(&rows.sessions) {
            let sum = self.session(out, what, kept, session, &own.id, &mut left_out)?;
            sums.sessions.insert(own.id.clone(), sum);
        }
        let mut unread = vec![];
        for (session, own) in what.rows.sessions.iter().zip(&rows.sessions) {
            let Some(path) = records.get(&session.id) else { continue };
            let part = Thing::Record(&own.id).part();
            if without.contains(&part) || !out.record(&part, path)? {
                unread.push(session.name.clone());
            }
        }
        if !unread.is_empty() && !what.without_unread {
            return Err(Refused::NotRead(unread));
        }
        left_out.extend(unread.into_iter().map(|path| LeftOut { path, why: Why::Unread }));
        for tab in what.rows.left.iter().flat_map(|left| &left.plain) {
            let path = kept.plain(tab.number);
            if let Some((time, bytes)) = there(&path)? {
                match texts::goes_out(&bytes, &what.emails, &|_| None) {
                    Some(text) => {
                        out.bytes(&Thing::Plain(tab.number).part(), time, &text)?;
                    }
                    None => left_out.push(LeftOut { path: tab.name.clone(), why: Why::Damaged }),
                }
            }
        }
        for (path, name) in kept.drafts()? {
            let Some((time, bytes)) = there(&path)? else { continue };
            // A text of a key is a key too, also when it was never saved.
            let why = match draft_of(&bytes) {
                None => Some((name.clone(), Why::Damaged)),
                Some(of) => match names::goes(of) {
                    Goes::Never => Some((of.into(), Why::Login)),
                    Goes::WithTick if !choice.keys.iter().any(|key| key == of) => {
                        Some((of.into(), Why::Key))
                    }
                    Goes::Always | Goes::WithTick => None,
                },
            };
            match why {
                Some((path, why)) => left_out.push(LeftOut { path, why }),
                None => {
                    out.bytes(&Thing::Draft(&name).part(), time, &bytes)?;
                }
            }
        }

        left_out.sort();
        left_out.dedup();
        let about = About {
            form: FORM,
            program: self.program.clone(),
            at,
            computer: computer.clone(),
            number: new_mark(),
            before: line.files.clone(),
            mark: line.mark.clone(),
            files: what.files.is_some(),
            git: !count.git.is_empty(),
            left_out,
            project: without_emails(&rows, &what.emails)?,
        };
        out.bytes(ABOUT, at, &serde_json::to_vec_pretty(&about).map_err(io::Error::from)?)?;
        sums.parts = std::mem::take(&mut out.parts);
        let bytes = serde_json::to_vec(&sums).map_err(io::Error::from)?;
        let sum = out.bytes(SUMS, at, &bytes)?;
        Ok((about, sums, format!("{MARK}{FORM} {sum}")))
    }

    fn files(
        &self,
        out: &mut Out,
        what: &Save,
        files: &[Found],
        without: &BTreeSet<String>,
        left_out: &mut Vec<LeftOut>,
    ) -> Result<(), Refused> {
        let unread = left_out.iter().filter(|l| l.why == Why::Unread);
        let mut unread: Vec<_> = unread.map(|l| l.path.clone()).collect();
        let root = what.folder.canonicalize().map_err(|_| Refused::NoFolder)?;
        for file in files.iter().filter(|file| !without.contains(&file.path)) {
            let path = root.join(&file.path);
            // After the first one that does not open only the others are looked for.
            let read = if unread.is_empty() || what.without_unread {
                out.file(&format!("files/{}", file.path), &path, is_packed(&file.path))?
            } else {
                !matches!(File::open(&path), Err(e) if e.kind() != ErrorKind::NotFound)
            };
            if !read {
                unread.push(file.path.clone());
                left_out.push(LeftOut { path: file.path.clone(), why: Why::Unread });
            }
        }
        let good = unread.is_empty() || what.without_unread;
        good.then_some(()).ok_or(Refused::NotRead(unread))
    }

    fn session(
        &self,
        out: &mut Out,
        what: &Save,
        kept: &Kept,
        session: &Session<i64>,
        mark: &str,
        left_out: &mut Vec<LeftOut>,
    ) -> Result<String, Refused> {
        let mut texts = BTreeMap::new();
        for (path, text) in kept.texts(session.id) {
            let Some((time, bytes)) = there(&path)? else { continue };
            let known = |id: &str| account_name(&what.accounts, id);
            let Some(bytes) = texts::goes_out(&bytes, &what.emails, &known) else {
                left_out.push(LeftOut { path: session.name.clone(), why: Why::Damaged });
                continue;
            };
            out.bytes(&Thing::Text(mark, text).part(), time, &bytes)?;
            let stands = texts::stands(&bytes, &what.emails).unwrap_or_default();
            texts.insert(text, hex(&Sha256::digest(stands)));
        }
        for (path, name) in kept.pictures_of(session.id)? {
            if let Some((time, bytes)) = there(&path)? {
                let part = Thing::Picture(mark, &name).part();
                out.part(&part, time, bytes.len() as u64, true, &mut &bytes[..]).map_err(why)?;
            }
        }
        Ok(session_sum(session, &texts))
    }
}

/// Where the record of each session is that has one, by the number of the session.
fn records_of(
    folder: &Path,
    rows: &Project<i64>,
    accounts: &[Known],
    homes: &Homes,
) -> io::Result<BTreeMap<i64, PathBuf>> {
    let mut all = BTreeMap::new();
    for session in &rows.sessions {
        let home = records::home_of(homes, accounts, session);
        if let (Some(home), Some(number)) = (home, records::number_of(session))
            && let Some(path) = records::find(home, folder, number)?
        {
            all.insert(session.id, path);
        }
    }
    Ok(all)
}

/// The names of the sessions that go without the record of their conversation, when he wanted the
/// records.
fn no_record_of(what: &Save) -> io::Result<Vec<String>> {
    if what.records.is_empty() {
        return Ok(vec![]);
    }
    let found = records_of(&what.folder, what.rows, &what.accounts, &what.records)?;
    let sessions = what.rows.sessions.iter().filter(|s| records::has_conversation(s));
    Ok(sessions.filter(|s| !found.contains_key(&s.id)).map(|s| s.name.clone()).collect())
}

/// A small file of the data folder, and when it was written.
pub fn there(path: &Path) -> io::Result<Option<(u64, Vec<u8>)>> {
    let read = || io::Result::Ok((time_of(&fs::metadata(path)?), fs::read(path)?));
    match read() {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        read => read.map(Some),
    }
}

/// A whole history, or none: when Git writes in it meanwhile it is begun anew. Where the writing
/// cannot go back, that is for the whole file.
pub fn history(out: &mut Out, folder: &Path, repo: &str) -> Result<String, Refused> {
    let done = history_once_more(out, folder, repo);
    if done.is_err() && out.torn.is_some() {
        out.torn = Some(Torn::History);
        return Err(Refused::GitWorks);
    }
    done
}

fn history_once_more(out: &mut Out, folder: &Path, repo: &str) -> Result<String, Refused> {
    let git = folder.canonicalize().map_err(|_| Refused::NoFolder)?.join(repo);
    for _ in 0..TRIES {
        let before = git::look(&git)?.filter(|look| !look.locked);
        let Some(before) = before else { return Err(Refused::GitWorks) };
        let (mark, parts) = (out.zip.mark(), out.parts.len());
        let stands = git::stands(&git)?;
        let mut whole = true;
        for file in &before.files {
            let (path, name) = (git.join(&file.path), format!("git/{repo}/{}", file.path));
            whole &= if git::is_changed(&file.path) {
                let bytes = fs::read(&path).unwrap_or_default();
                let bytes = git::goes_out(&file.path, &bytes).ok_or(Refused::GitWorks)?;
                out.bytes(&name, file.time, &bytes).map(|_| true)?
            } else {
                // The records of Git are packed by itself.
                let stored = file.path.starts_with("objects/") || is_packed(&file.path);
                out.file(&name, &path, stored)?
            };
        }
        for empty in &before.empty {
            out.folder(&format!("git/{repo}/{empty}"))?;
        }
        if whole && git::look(&git)?.as_ref() == Some(&before) && git::stands(&git)? == stands {
            return Ok(stands);
        }
        if !out.zip.goes_back() {
            out.torn = Some(Torn::History);
            return Err(Refused::GitWorks);
        }
        out.zip.back(mark);
        out.parts.truncate(parts);
    }
    Err(Refused::GitWorks)
}

/// He may have given an account or a session the name of an email.
fn without_emails(rows: &Project<String>, emails: &[String]) -> Result<Project<String>, Refused> {
    let text = serde_json::to_string(rows).map_err(io::Error::from)?;
    Ok(serde_json::from_str(&texts::without(&text, emails)).map_err(io::Error::from)?)
}

fn unfinished(to: &Path) -> PathBuf {
    let mut name = to.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{UNFINISHED}"));
    to.with_file_name(name)
}

/// Gives the file its name, or the first free one with a number.
pub fn free_name(new: &Path, to: &Path) -> Result<PathBuf, Refused> {
    let stem = to.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let end = to.extension().map(|end| format!(".{}", end.to_string_lossy())).unwrap_or_default();
    for number in 1.. {
        let path = match number {
            1 => to.to_path_buf(),
            n => to.with_file_name(format!("{stem} ({n}){end}")),
        };
        match disk::name_for_good(new, &path) {
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(broke(e)),
            Ok(()) => return Ok(path),
        }
    }
    unreachable!("the numbers do not end")
}

fn readme(name: &str, computer: &str, records: bool) -> String {
    let mut lines = vec![
        say!("Това е проектът „{name}“, запазен от {NAME} на компютъра „{computer}“.", "This is the project “{name}”, saved by “{NAME}” on the computer “{computer}”."),
        String::new(),
        text(concat!("Отваря се с „Вземи проект“ в ", name!(), ", на този или на друг компютър."), concat!("It opens with “Import a project” in “", name!(), "”, on this computer or on another one.")).into(),
        text(concat!("И без ", name!(), " всичко в него се чете: това е обикновен архив ZIP."), "Everything in it can be read without the app too: this is an ordinary ZIP archive.").into(),
        String::new(),
        text("files     файловете на проекта, ако са запазени с него", "files     the files of the project, if they were saved with it").into(),
        text("git       историята на Git, ако е запазена с него", "git       the history of Git, if it was saved with it").into(),
        text("kept      текстът на сесиите; коя коя е, пише в parcel.json", "kept      the text of the sessions; which one is which is written in parcel.json").into(),
        text("pictures  картинките, които са поставени в сесиите", "pictures  the pictures that were pasted into the sessions").into(),
        text("drafts    текстове, които не са били записани", "drafts    texts that had not been saved").into(),
        String::new(),
        text("Входове и потвърдени акаунти в него няма. Файлът не е заключен: който го държи,", "There are no logins and no confirmed accounts in it. The file is not locked: whoever has it").into(),
        text("може да го прочете.", "can read it.").into(),
        String::new(),
    ];
    if records {
        let line = text(
            "records   записите на Claude Code: всичко, което сесиите са прочели, също пароли и ключове",
            "records   Claude Code’s own records: everything the sessions have read, including any passwords and keys",
        );
        // After the drafts.
        lines.insert(10, line.into());
    }
    lines.join("\r\n")
}

/// The open words in a locked file. Everybody can read them, so they say nothing of the project.
fn locked_readme() -> String {
    let lines = [
        text(
            concat!("Това е проект, запазен от ", name!(), " и заключен с парола."),
            concat!("This is a project saved by “", name!(), "” and locked with a password."),
        ),
        "",
        text(
            concat!("Отваря се с „Вземи проект“ в ", name!(), ", на този или на друг компютър."),
            concat!(
                "It opens with “Import a project” in “",
                name!(),
                "”, on this computer or on another one."
            ),
        ),
        text(
            concat!(
                "Без паролата не го отваря никой. Ако я забравиш, и ",
                name!(),
                " не може да го отвори."
            ),
            "Nobody can open it without the password. If you forget it, the app cannot open it either.",
        ),
        "",
        text(
            concat!(
                "И без ",
                name!(),
                ", с паролата: в project.zip е целият проект, в обикновен архив ZIP."
            ),
            "Without the app too, with the password: the whole project is in project.zip, an ordinary ZIP archive.",
        ),
        text("Опитано е с тези програми:", "It has been tried with these programs:"),
        "",
        "7-Zip 25.01",
        text(
            "tar.exe, която е част от Windows 11 (bsdtar 3.8.9), от командния ред в папката на файла:",
            "tar.exe, which is a part of Windows 11 (bsdtar 3.8.9), from the command line in the folder of the file:",
        ),
        text(
            "  tar -xf \"името на файла\" --passphrase \"паролата\" project.zip",
            "  tar -xf \"the name of the file\" --passphrase \"the password\" project.zip",
        ),
        text(
            "  Името на файла да е с латински букви. Паролата остава в историята на командния ред.",
            "  The name of the file has to be in Latin letters. The password stays in the history of the command line.",
        ),
        "",
    ];
    lines.join("\r\n")
}

/// A name for a locked file: everybody can read it, so it does not say which project it is.
pub fn locked_file_name(when: &str) -> String {
    format!("{NAME} {when}.zip")
}

/// A name for the file that Windows takes, from the name of the project.
pub fn file_name(project: &str, when: &str) -> String {
    format!("{} ({NAME} {when}).zip", crate::wanted::good_name(project))
}
