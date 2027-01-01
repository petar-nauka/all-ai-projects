//! A conversation as it was shown, on the disk: one file for each place, in the folder that the
//! host names, and beside it the line that was typed and not sent, and the message that waits for
//! the end of a turn. No error here says anything of what is in them.

use crate::queue::Queued;
use crate::view::{Entry, Fill, Line, Own, Request, Sent, Waits};
use desk_words::{name, say};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

/// The largest file of one conversation, in bytes, without its first line. Over it the oldest
/// part is left out.
pub const LARGEST: usize = 4 * 1024 * 1024;
const LONGEST_FIRST_LINE: usize = 100;
const TALK: &str = "kept";
const LINE: &str = "line";
const QUEUE: &str = "queue";
const DAMAGED: &str = "damaged";
/// The three files, those that are being written, and one that could not be read.
const ENDS: [&str; 7] = [TALK, "kept-new", LINE, "line-new", QUEUE, "queue-new", DAMAGED];
/// What stands under a turn that the closing has cut.
fn cut_words() -> &'static str {
    desk_words::text(
        concat!(name!(), " беше затворен по средата му. Нищо не се изпраща повторно само."),
        "The app was closed in the middle of it. Nothing is sent again by itself.",
    )
}

/// How the files of one program are told from those of another in the same folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Form {
    /// Begins the name of each file: small letters, and `-` after it.
    pub name: &'static str,
    /// Begins the first line of a file, and says in which form the rest is. After it: the time in
    /// milliseconds and a sum of the rest.
    pub first: &'static str,
}

/// Where a conversation is kept, and with which account its place is opened now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keep {
    pub folder: PathBuf,
    /// What tells this account from the others and does not change.
    pub account: String,
    /// Its name for the person.
    pub account_name: String,
}

/// All of the file but the conversation itself. `W` is who was logged in and `P` the opened
/// conversation, both in the words of the program.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Head<W, P> {
    pub account: String,
    pub account_name: String,
    pub who: Option<W>,
    pub open: P,
    pub fill: Option<Fill>,
    /// A turn went on.
    pub going: bool,
    /// The oldest part is left out.
    pub cut: bool,
}

#[derive(Debug, PartialEq)]
pub struct Kept<W, P, O> {
    /// When it was kept, in milliseconds since 1970.
    pub at: u64,
    pub head: Head<W, P>,
    pub entries: Vec<Entry<O>>,
}

impl<W, P, O> Kept<W, P, O> {
    /// It came from another computer, and nothing was said in it since. Its number is of there.
    pub fn is_brought(&self) -> bool {
        matches!(self.entries.last(), Some(Entry::Brought { .. }))
    }
}

#[derive(Debug)]
pub enum KeptError {
    /// The place has no name, or one that is too long for a file.
    BadPlace,
    TooLarge,
    /// The file is damaged, too large or of another form. It was renamed, so it is told once.
    Damaged,
    Disk(io::Error),
}

impl From<io::Error> for KeptError {
    fn from(error: io::Error) -> Self {
        Self::Disk(error)
    }
}

impl std::fmt::Display for KeptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadPlace => f.write_str(desk_words::text(
                "Името на мястото не става за име на файл.",
                "The name of the place cannot be the name of a file.",
            )),
            Self::TooLarge => f.write_str(desk_words::text("Твърде дълго е.", "It is too long.")),
            Self::Damaged => f.write_str(desk_words::text(
                "Файлът е повреден или е от друг вид.",
                "The file is damaged or of another kind.",
            )),
            Self::Disk(error) => {
                f.write_str(&say!("Дискът отказа: {error}", "The disk refused: {error}"))
            }
        }
    }
}

/// The files of one place.
pub struct Files {
    path: PathBuf,
    first: &'static str,
}

impl Files {
    pub fn of(folder: &Path, place: &str, form: Form) -> Result<Self, KeptError> {
        let name = file_name(form.name, place).ok_or(KeptError::BadPlace)?;
        Ok(Self { path: folder.join(name), first: form.first })
    }

    /// Writes the text that [`body`] gave.
    pub fn write(&self, body: &str) -> Result<(), KeptError> {
        self.put(TALK, body)
    }

    /// The conversation of an earlier time, if there is one. Nothing in it waits any more.
    pub fn read<W, P, O>(&self) -> Result<Option<Kept<W, P, O>>, KeptError>
    where
        W: DeserializeOwned,
        P: DeserializeOwned,
        O: Own,
    {
        self.take(TALK, talk_of)
    }

    /// As [`Files::read`], for someone who only looks: a file that cannot be read stays where it is.
    pub fn look<W, P, O>(&self) -> Result<Option<Kept<W, P, O>>, KeptError>
    where
        W: DeserializeOwned,
        P: DeserializeOwned,
        O: Own,
    {
        let Some(file) = there(&self.path.with_extension(TALK))? else { return Ok(None) };
        let all = text(file, &|| true)?;
        let read = all.as_deref().and_then(|all| whole(self.first, all));
        read.and_then(|(at, body)| talk_of(at, body)).map(Some).ok_or(KeptError::Damaged)
    }

    /// Keeps what is typed. With nothing in it there is no file.
    pub fn write_line(&self, line: &Line) -> Result<(), KeptError> {
        if line.text.is_empty() {
            return Ok(gone(fs::remove_file(self.path.with_extension(LINE)))?);
        }
        self.put(LINE, &json(line))
    }

    pub fn read_line(&self) -> Result<Option<Line>, KeptError> {
        self.take(LINE, |_, body| parse(body))
    }

    /// Keeps the message that waits for the end of a turn. With none there is no file.
    pub fn write_queue(&self, queued: Option<&Queued>) -> Result<(), KeptError> {
        match queued {
            Some(queued) => self.put(QUEUE, &json(queued)),
            None => Ok(gone(fs::remove_file(self.path.with_extension(QUEUE)))?),
        }
    }

    pub fn read_queue(&self) -> Result<Option<Queued>, KeptError> {
        self.take(QUEUE, |_, body| parse(body))
    }

    /// It is no error when there is none.
    pub fn remove(&self) -> Result<(), KeptError> {
        for end in ENDS {
            gone(fs::remove_file(self.path.with_extension(end)))?;
        }
        Ok(())
    }

    fn put(&self, end: &str, body: &str) -> Result<(), KeptError> {
        if body.len() > LARGEST {
            return Err(KeptError::TooLarge);
        }
        let at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        fs::create_dir_all(self.path.parent().unwrap_or(&self.path))?;
        let new = self.path.with_extension(format!("{end}-new"));
        let written = File::create(&new).and_then(|mut file| {
            writeln!(file, "{} {at} {:016x}", self.first, sum(body))?;
            file.write_all(body.as_bytes())?;
            // On the disk before it takes the name: also after a loss of power it is whole.
            file.sync_all()
        });
        let named = written.and_then(|()| fs::rename(&new, self.path.with_extension(end)));
        if let Err(error) = named {
            let _ = fs::remove_file(&new);
            return Err(error.into());
        }
        Ok(())
    }

    fn take<T>(
        &self,
        end: &str,
        read: impl FnOnce(u64, &str) -> Option<T>,
    ) -> Result<Option<T>, KeptError> {
        let path = self.path.with_extension(end);
        let Some(file) = there(&path)? else { return Ok(None) };
        match text(file, &|| true)?
            .as_deref()
            .and_then(|all| whole(self.first, all))
            .and_then(|(at, body)| read(at, body))
        {
            Some(read) => Ok(Some(read)),
            None => {
                fs::rename(&path, self.path.with_extension(DAMAGED))?;
                Err(KeptError::Damaged)
            }
        }
    }
}

fn there(path: &Path) -> io::Result<Option<File>> {
    match File::open(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        file => file.map(Some),
    }
}

/// The text of a file of ours. Nothing when it is too long or no text, or when `goes` said no.
pub(crate) fn text(file: impl Read, goes: &dyn Fn() -> bool) -> io::Result<Option<String>> {
    let most = LARGEST + LONGEST_FIRST_LINE;
    let bytes = pieces(file.take(most as u64 + 1), goes)?.filter(|bytes| bytes.len() <= most);
    Ok(bytes.and_then(|bytes| String::from_utf8(bytes).ok()))
}

/// Reads to the end, and asks before each piece whether to go on. Nothing when it was called off.
pub(crate) fn pieces(mut from: impl Read, goes: &dyn Fn() -> bool) -> io::Result<Option<Vec<u8>>> {
    const PIECE: u64 = 64 * 1024;
    let mut all = vec![];
    while goes() {
        if from.by_ref().take(PIECE).read_to_end(&mut all)? == 0 {
            return Ok(Some(all));
        }
    }
    Ok(None)
}

fn talk_of<W, P, O>(at: u64, body: &str) -> Option<Kept<W, P, O>>
where
    W: DeserializeOwned,
    P: DeserializeOwned,
    O: Own,
{
    let mut lines = body.lines();
    let head: Head<W, P> = serde_json::from_str(lines.next()?).ok()?;
    let entries = lines.map(|line| serde_json::from_str(line).ok());
    let mut entries: Vec<Entry<O>> = entries.collect::<Option<_>>()?;
    entries.iter_mut().for_each(over);
    if head.going {
        // It was cut on the other computer: see `Kept::is_brought`.
        let below = usize::from(matches!(entries.last(), Some(Entry::Brought { .. })));
        let cut = Entry::TurnEnded { how: "interrupted", why: cut_words().into() };
        entries.insert(entries.len() - below, cut);
    }
    Some(Kept { at, head, entries })
}

/// Keeps the conversation of one place: writes only what is not on the disk already, one at a
/// time, and nothing after the last time.
pub struct Record {
    pub keep: Keep,
    files: Files,
    pen: Mutex<Pen>,
}

/// Whoever holds it writes. What is written is looked at only then, so the last one to write
/// has the newest.
#[derive(Default)]
struct Pen {
    /// Of what is on the disk.
    talk: Option<u64>,
    line: Line,
    queue: Option<Queued>,
    /// The place was closed, and nothing is written any more.
    over: bool,
}

impl Record {
    pub fn of(keep: Keep, place: &str, form: Form) -> Result<Self, KeptError> {
        let files = Files::of(&keep.folder, place, form)?;
        Ok(Self { keep, files, pen: Mutex::default() })
    }

    /// Writes what `now` gives, the text of [`body`]. `over`: for the last time. `None`: there was
    /// nothing new to write.
    pub fn write(
        &self,
        over: bool,
        now: impl FnOnce(&Keep) -> Option<String>,
    ) -> Option<Result<(), KeptError>> {
        let mut pen = self.pen();
        if pen.over {
            return None;
        }
        pen.over = over;
        let body = now(&self.keep)?;
        let sum = sum(&body);
        if pen.talk == Some(sum) {
            return None;
        }
        let written = self.files.write(&body);
        if written.is_ok() {
            pen.talk = Some(sum);
        }
        Some(written)
    }

    /// The conversation of an earlier time, as [`Files::read`].
    pub fn read<W, P, O>(&self) -> Result<Option<Kept<W, P, O>>, KeptError>
    where
        W: DeserializeOwned,
        P: DeserializeOwned,
        O: Own,
    {
        self.files.read()
    }

    /// Keeps what is typed and not sent.
    pub fn write_line(&self, line: Line) -> Result<(), KeptError> {
        let mut pen = self.pen();
        if pen.over || pen.line == line {
            return Ok(());
        }
        self.files.write_line(&line)?;
        pen.line = line;
        Ok(())
    }

    pub fn read_line(&self) -> Result<Option<Line>, KeptError> {
        let line = self.files.read_line()?;
        if let Some(line) = &line {
            self.pen().line.clone_from(line);
        }
        Ok(line)
    }

    /// The line that is on the disk now, as far as this record has read or written it.
    pub fn line(&self) -> Option<Line> {
        Some(self.pen().line.clone()).filter(|line| !line.text.is_empty())
    }

    /// Keeps the message that waits for the end of a turn, as `now` gives it. It is asked only
    /// when nobody else writes, so the last one to write has the newest. What an earlier time left
    /// is removed only after [`Record::read_queue`] has given it.
    pub fn write_queue(&self, now: impl FnOnce() -> Option<Queued>) -> Result<(), KeptError> {
        let mut pen = self.pen();
        if pen.over {
            return Ok(());
        }
        let queued = now();
        if pen.queue != queued {
            self.files.write_queue(queued.as_ref())?;
            pen.queue = queued;
        }
        Ok(())
    }

    pub fn read_queue(&self) -> Result<Option<Queued>, KeptError> {
        let queued = self.files.read_queue()?;
        self.pen().queue.clone_from(&queued);
        Ok(queued)
    }

    /// Removes the files while nobody writes.
    pub fn remove(&self) -> Result<(), KeptError> {
        let _pen = self.pen();
        self.files.remove()
    }

    fn pen(&self) -> std::sync::MutexGuard<'_, Pen> {
        // A poisoned lock only means that another thread panicked; what it holds is sound.
        self.pen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The text of a file: the newest part of the conversation that fits.
pub fn body<W: Serialize, P: Serialize, O: Own>(
    mut head: Head<W, P>,
    entries: &[Entry<O>],
) -> String {
    // What is said of the beginning changes the length of the first line by one letter.
    let mut size = json(&head).len() + 1;
    let mut lines = vec![];
    for entry in entries.iter().rev() {
        let line = bare(entry).map_or_else(|| json(entry), |entry| json(&entry));
        size += line.len() + 1;
        if size > LARGEST {
            head.cut = true;
            break;
        }
        lines.push(line);
    }
    lines.push(json(&head));
    lines.reverse();
    lines.join("\n")
}

/// Without the raw words of a request, which are shown only while it waits.
fn bare<O>(entry: &Entry<O>) -> Option<Entry<O>> {
    match entry {
        Entry::Request(request) => {
            let mut request: Request = request.clone();
            request.raw = serde_json::Value::Null;
            Some(Entry::Request(request))
        }
        Entry::Cannot { number, method, state, .. } => Some(Entry::Cannot {
            number: *number,
            method: method.clone(),
            raw: serde_json::Value::Null,
            state: *state,
        }),
        _ => None,
    }
}

/// The program that this waited for is gone.
fn over<O: Own>(entry: &mut Entry<O>) {
    match entry {
        Entry::Request(Request { state, .. })
        | Entry::Question { state, .. }
        | Entry::Cannot { state, .. }
            if *state == Waits::Waiting =>
        {
            *state = Waits::Gone;
        }
        Entry::Person { sent, .. } if *sent == Sent::Sending => {
            *sent = Sent::Unsure;
        }
        Entry::Answer { finished, .. } => *finished = true,
        // Whether it was done before the end is not known.
        Entry::Command { status, .. } | Entry::Files { status, .. } if status == "inProgress" => {
            *status = "endUnknown".into();
        }
        Entry::Own(own) => own.over(),
        _ => {}
    }
}

/// Whether a conversation of this place is kept in this folder. It is not read.
pub fn is_kept(folder: &Path, place: &str, form: Form) -> bool {
    file_name(form.name, place).is_some_and(|name| folder.join(name).is_file())
}

/// Removes every kept conversation of this form in this folder, and the folder when nothing else is in it.
pub fn remove_kept(folder: &Path, form: Form) -> io::Result<()> {
    let entries = match fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        entries => entries?,
    };
    for entry in entries {
        let path = entry?.path();
        if ours(form.name, &path) {
            gone(fs::remove_file(path))?;
        }
    }
    if fs::read_dir(folder)?.next().is_none() {
        gone(fs::remove_dir(folder))?;
    }
    Ok(())
}

fn ours(program: &str, path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let rest = name.strip_prefix(program).and_then(|rest| rest.strip_prefix('-'));
    rest.is_some() && name.split_once('.').is_some_and(|(_, end)| ENDS.contains(&end))
}

fn gone(removed: io::Result<()>) -> io::Result<()> {
    removed.or_else(|e| if e.kind() == ErrorKind::NotFound { Ok(()) } else { Err(e) })
}

/// Another place is always another file, also for Windows, which does not tell large letters
/// from small ones. No place can lead out of the folder.
fn file_name(program: &str, place: &str) -> Option<String> {
    let mut name = format!("{program}-");
    for byte in place.bytes() {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' => name.push(byte.into()),
            other => name.push_str(&format!("%{other:02X}")),
        }
    }
    (!place.is_empty() && name.len() <= 200).then(|| name + "." + TALK)
}

/// The place whose conversation is in this file; nothing for every other file.
pub(crate) fn place_of(program: &str, path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?.strip_prefix(program)?.strip_prefix('-')?;
    let name = name.strip_suffix(TALK)?.strip_suffix('.').filter(|name| !name.contains('.'))?;
    let mut parts = name.split('%');
    let mut place = parts.next()?.as_bytes().to_vec();
    for part in parts {
        place.push(u8::from_str_radix(part.get(..2)?, 16).ok()?);
        place.extend(&part.as_bytes()[2..]);
    }
    String::from_utf8(place).ok()
}

/// The time and the sum that the first line says.
pub(crate) fn stamp<'a>(form: &str, first: &'a str) -> Option<(u64, &'a str)> {
    let (at, of) = first.strip_prefix(form)?.strip_prefix(' ')?.split_once(' ')?;
    Some((at.parse().ok()?, of))
}

/// The time and the rest, if the sum is right.
pub(crate) fn whole<'a>(form: &str, all: &'a str) -> Option<(u64, &'a str)> {
    let (first, body) = all.split_once('\n')?;
    let (at, of) = stamp(form, first)?;
    (of == format!("{:016x}", sum(body))).then_some((at, body))
}

fn parse<T: DeserializeOwned>(text: &str) -> Option<T> {
    serde_json::from_str(text).ok()
}

/// One line: JSON writes a new line in a text as `\n`.
fn json(what: &impl Serialize) -> String {
    // Only a map with other keys than texts could fail, and there is none.
    serde_json::to_string(what).unwrap_or_default()
}

/// FNV-1a: tells a damaged file, and is no protection against one that was made on purpose.
pub(crate) fn sum(text: &str) -> u64 {
    text.bytes()
        .fold(0xcbf2_9ce4_8422_2325, |sum, b| (sum ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Ask, By, Change, Mark};

    const FORM: Form = Form { name: "other", first: "other-kept 1" };

    /// Kinds that only this made-up program has.
    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(tag = "kind", rename_all = "camelCase")]
    enum Mine {
        Round { over: bool },
    }

    impl Own for Mine {
        fn over(&mut self) {
            let Self::Round { over } = self;
            *over = true;
        }
    }

    type Read = Kept<String, u32, Mine>;

    fn read(files: &Files) -> Result<Option<Read>, KeptError> {
        files.read()
    }

    fn head() -> Head<String, u32> {
        Head {
            account: "work".into(),
            account_name: "Работа".into(),
            who: Some("аз".into()),
            open: 7,
            fill: Some(Fill { used: 7, whole: None }),
            going: false,
            cut: false,
        }
    }

    fn request(state: Waits) -> Entry<Mine> {
        Entry::Request(Request {
            number: 1,
            what: "command".into(),
            reason: None,
            command: Some("echo ѝ".into()),
            folder: None,
            root: None,
            network: None,
            permissions: None,
            changes: vec![],
            server: None,
            elsewhere: false,
            raw: serde_json::Value::Null,
            state,
        })
    }

    /// One of every kind, as it stands when nothing waits.
    fn all() -> Vec<Entry<Mine>> {
        let change = Change {
            path: "а.md".into(),
            how: "update".into(),
            to: None,
            diff: "-а\n+б\r\n".into(),
        };
        let ask = Ask {
            id: "q".into(),
            header: "Цвят".into(),
            text: "Какъв?".into(),
            choices: vec![("Зелен".into(), "като бутоните".into())],
            other: true,
            secret: true,
            answer: None,
        };
        vec![
            Entry::Person {
                text: "ред\nред \u{2028} „ѝ“ \\ \"".into(),
                sent: Sent::Refused { why: "не".into(), late: false },
                pictures: vec!["снимка.png".into()],
                skills: vec!["s".into()],
                files: vec!["C:\\а.md".into()],
                middle: true,
                mark: Mark::new("x"),
            },
            Entry::Answer {
                text: "# Да".into(),
                finished: true,
                by: Some(By { model: "m".into(), effort: None }),
            },
            Entry::Command {
                command: "dir".into(),
                folder: "C:\\".into(),
                status: "failed".into(),
                code: Some(-1),
            },
            Entry::Files { changes: vec![change], status: "completed".into() },
            Entry::Did { what: "plan".into(), text: "1".into(), end: None },
            request(Waits::Accepted),
            Entry::Question { number: 2, blocking: true, parts: vec![ask], state: Waits::Answered },
            Entry::Cannot {
                number: 3,
                method: "x/y".into(),
                raw: serde_json::Value::Null,
                state: Waits::Gone,
            },
            Entry::Own(Mine::Round { over: true }),
            Entry::TurnEnded { how: "failed", why: "лимит".into() },
            Entry::Trouble { why: "мрежа".into(), goes_on: true },
            Entry::Returned { turns: 3 },
        ]
    }

    fn files(folder: &Path) -> Files {
        Files::of(folder, "session-1", FORM).unwrap()
    }

    #[test]
    fn every_kind_of_entry_comes_back_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        assert!(read(&files).unwrap().is_none());
        files.write(&body(head(), &all())).unwrap();
        let kept = read(&files).unwrap().unwrap();
        assert_eq!(files.look().unwrap().as_ref(), Some(&kept));
        assert_eq!((kept.head, kept.entries), (head(), all()));
        assert!(kept.at > 1_700_000_000_000);
    }

    #[test]
    fn the_raw_words_of_a_request_are_not_written() {
        let mut waits = request(Waits::Waiting);
        let raw = serde_json::json!({ "secret": "СУРОВО" });
        if let Entry::Request(request) = &mut waits {
            request.raw = raw.clone();
        }
        let cannot = Entry::Cannot { number: 2, method: "x".into(), raw, state: Waits::Waiting };
        assert!(!body(head(), &[waits, cannot]).contains("СУРОВО"));
    }

    #[test]
    fn the_same_is_written_once_and_nothing_after_the_last_time() {
        let folder = tempfile::tempdir().unwrap();
        let keep = Keep {
            folder: folder.path().into(),
            account: "work".into(),
            account_name: "Работа".into(),
        };
        let record = Record::of(keep, "session-1", FORM).unwrap();
        let some = |entries: &[Entry<Mine>]| Some(body(head(), entries));
        assert!(record.write(false, |_| None).is_none());
        assert!(record.write(false, |_| some(&[])).unwrap().is_ok());
        assert!(record.write(false, |_| some(&[])).is_none(), "nothing new");
        assert!(record.write(true, |_| some(&all())).unwrap().is_ok());
        assert!(record.write(false, |_| some(&[])).is_none(), "it was over");
        record.write_line(Line { text: "късно".into(), ..Line::default() }).unwrap();
        assert_eq!(record.read_line().unwrap(), None);
        let kept: Read = record.read().unwrap().unwrap();
        assert_eq!(kept.entries, all());
    }

    #[test]
    fn what_waited_or_went_on_is_over() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        let person = |sent| Entry::Person {
            text: "а".into(),
            sent,
            pictures: vec![],
            skills: vec![],
            files: vec![],
            middle: false,
            mark: None,
        };
        let answer = |finished| Entry::Answer { text: "поло".into(), finished, by: None };
        let command = |status: &str| Entry::Command {
            command: "dir".into(),
            folder: String::new(),
            status: status.into(),
            code: None,
        };
        let was = [
            person(Sent::Sending),
            answer(false),
            command("inProgress"),
            request(Waits::Waiting),
            Entry::Own(Mine::Round { over: false }),
        ];
        files.write(&body(Head { going: true, ..head() }, &was)).unwrap();
        assert_eq!(
            read(&files).unwrap().unwrap().entries,
            [
                person(Sent::Unsure),
                answer(true),
                command("endUnknown"),
                request(Waits::Gone),
                Entry::Own(Mine::Round { over: true }),
                Entry::TurnEnded { how: "interrupted", why: cut_words().into() },
            ]
        );
    }

    /// The line stays the last one: nothing was said since.
    #[test]
    fn a_turn_that_was_cut_ended_before_the_text_went_to_another_computer() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        let line = || Entry::Brought { knows: false, turns: 0, given: false, whole: false };
        let was = [Entry::Own(Mine::Round { over: true }), line()];
        files.write(&body(Head { going: true, ..head() }, &was)).unwrap();
        let cut = Entry::TurnEnded { how: "interrupted", why: cut_words().into() };
        let [round, _] = was;
        assert_eq!(read(&files).unwrap().unwrap().entries, [round, cut, line()]);
    }

    #[test]
    fn over_the_limit_the_oldest_part_goes() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        let said =
            |n: usize| Entry::Did { what: "plan".into(), text: format!("{n:07}"), end: None };
        let one = json(&said(0)).len() + 1;
        let many: Vec<_> = (0..LARGEST / one + 10).map(said).collect();
        files.write(&body(head(), &many)).unwrap();
        let kept = read(&files).unwrap().unwrap();
        assert!(kept.head.cut);
        assert_eq!(kept.entries.last(), many.last());
        let left = many.len() - kept.entries.len();
        assert_eq!(kept.entries[..], many[left..]);
        let size = fs::metadata(folder.path().join("other-session-1.kept")).unwrap().len();
        assert!((LARGEST - one..=LARGEST + LONGEST_FIRST_LINE).contains(&(size as usize)));

        files.write(&body(head(), &many[left..])).unwrap();
        assert!(!read(&files).unwrap().unwrap().head.cut, "the same part fits without being cut");
    }

    #[test]
    fn the_file_is_whole_while_another_is_written() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        files.write(&body(head(), &all())).unwrap();
        let before = read(&files).unwrap();
        // Nothing can be written beside it.
        fs::create_dir(folder.path().join("other-session-1.kept-new")).unwrap();
        assert!(files.write(&body::<_, _, Mine>(head(), &[])).is_err());
        assert_eq!(read(&files).unwrap(), before);
    }

    #[test]
    fn a_damaged_file_and_one_of_another_form_are_told_once() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        let path = folder.path().join("other-session-1.kept");
        files.write(&body(head(), &all())).unwrap();
        let good = fs::read_to_string(&path).unwrap();
        let (first, rest) = good.split_once('\n').unwrap();
        let odd = rest.replace("\"kind\":\"did\"", "\"kind\":\"new\"");
        let odd = format!("{} 1 {:016x}\n{odd}", FORM.first, sum(&odd));
        for bad in [
            &good[..good.len() - 4],
            &good.replace("лимит", "Лимит"),
            &good.replace("kept 1", "kept 2"),
            &format!("{first}\n"),
            &format!("{} 1 {:016x}\n{}", FORM.first, sum(&rest[1..]), &rest[1..]),
            &odd,
            "",
        ] {
            fs::write(&path, bad).unwrap();
            let error = files.look::<String, u32, Mine>().unwrap_err();
            assert!(matches!(error, KeptError::Damaged), "{error:?}");
            assert_eq!(fs::read_to_string(&path).unwrap(), *bad, "who only looks changes nothing");
            let error = read(&files).unwrap_err();
            assert!(matches!(error, KeptError::Damaged), "{error:?}");
            assert!(!format!("{error} {error:?}").contains("Да"));
            assert!(read(&files).unwrap().is_none(), "told once");
            assert!(folder.path().join("other-session-1.damaged").exists());
        }
        fs::write(&path, [0xff, 0xfe, 0]).unwrap();
        assert!(matches!(read(&files), Err(KeptError::Damaged)));
        fs::write(&path, vec![b'a'; LARGEST + 200]).unwrap();
        assert!(matches!(read(&files), Err(KeptError::Damaged)));
    }

    #[test]
    fn the_typed_line_is_kept_beside_it_and_goes_when_it_is_empty() {
        let folder = tempfile::tempdir().unwrap();
        let files = files(folder.path());
        let line = Line { text: "още\nне".into(), skills: vec!["s".into()], files: vec![] };
        files.write_line(&line).unwrap();
        assert!(read(&files).unwrap().is_none());
        assert_eq!(files.read_line().unwrap(), Some(line));
        files.write_line(&Line::default()).unwrap();
        files.write_line(&Line::default()).unwrap();
        assert_eq!(files.read_line().unwrap(), None);
    }

    #[test]
    fn the_record_knows_the_line_that_is_on_the_disk() {
        let folder = tempfile::tempdir().unwrap();
        let record = || {
            let keep = Keep {
                folder: folder.path().into(),
                account: "work".into(),
                account_name: "Работа".into(),
            };
            Record::of(keep, "session-1", FORM).unwrap()
        };
        let line = Line { text: "недописан".into(), ..Line::default() };
        let first = record();
        assert_eq!(first.line(), None);
        first.write_line(line.clone()).unwrap();
        assert_eq!(first.line(), Some(line.clone()));

        // After the closing it is known once it was read.
        let next = record();
        assert_eq!(next.read_line().unwrap(), Some(line.clone()));
        assert_eq!((next.line(), next.line()), (Some(line.clone()), Some(line)));
        next.write_line(Line { skills: vec!["s".into()], ..Line::default() }).unwrap();
        assert_eq!(next.line(), None, "a line with no text has no file");
    }

    #[test]
    fn no_place_shares_a_file_or_leads_out() {
        let names =
            ["a", "A", "../a", "a/b", "a.b", "я", "a%41"].map(|place| file_name("other", place));
        for (n, name) in names.iter().enumerate() {
            let name = name.as_deref().unwrap();
            assert!(!name.contains(['/', '\\', ':']) && name.matches('.').count() == 1, "{name}");
            let same = |other: &Option<String>| {
                other.as_deref().is_some_and(|o| o.eq_ignore_ascii_case(name))
            };
            assert_eq!(names.iter().filter(|o| same(o)).count(), 1, "{n} {name}");
            let place = place_of("other", &Path::new("C:\\kept").join(name)).unwrap();
            assert_eq!(file_name("other", &place).as_deref(), Some(name), "and back again");
        }
        assert_eq!((file_name("other", ""), file_name("other", &"я".repeat(40))), (None, None));
        for foreign in ["others-a.kept", "other-a.line", "other-a.kept-new", "other-a.b.kept", "a"]
        {
            assert_eq!(place_of("other", Path::new(foreign)), None, "{foreign}");
        }
    }

    #[test]
    fn only_kept_conversations_are_removed_and_the_folder_when_it_is_empty() {
        let all = tempfile::tempdir().unwrap();
        let folder = all.path().join("kept");
        remove_kept(&folder, FORM).unwrap();
        for place in ["a", "b"] {
            let files = Files::of(&folder, place, FORM).unwrap();
            files.write(&body::<_, _, Mine>(head(), &[])).unwrap();
            files.write_line(&Line { text: "а".into(), ..Line::default() }).unwrap();
        }
        fs::write(folder.join("other-c.damaged"), "x").unwrap();
        let others = [
            "terminal-a.kept",
            "other-notes.md",
            "other-d.kept.old",
            "others-a.kept",
            "keys-a.kept",
        ];
        for name in others {
            fs::write(folder.join(name), "x").unwrap();
        }
        Files::of(&folder, "a", FORM).unwrap().remove().unwrap();
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 8);
        remove_kept(&folder, FORM).unwrap();
        let mut left: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "keys-a.kept",
                "other-d.kept.old",
                "other-notes.md",
                "others-a.kept",
                "terminal-a.kept"
            ]
        );
        for name in others {
            fs::remove_file(folder.join(name)).unwrap();
        }
        remove_kept(&folder, FORM).unwrap();
        assert!(!folder.exists());
    }
}
