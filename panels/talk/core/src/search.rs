//! Looks for words in the conversations that are kept on the disk. It only reads, and only when it
//! is asked: there is no index, and a file that cannot be read stays as it is. No error here and
//! nothing that is counted holds a word of a conversation or one that was looked for.

use crate::kept::{self, Form, Head, Keep};
use crate::view::{Entry, Own, Sent};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

/// So many places are given at most: more than that nobody reads, and one more word leaves fewer.
pub const MOST: usize = 200;
/// So many come in one part.
const AT_ONCE: usize = 20;
/// The letters of a passage, and how many of them stand before the first word that was found.
const LETTERS: usize = 160;
const LEAD: usize = 40;
/// Of each word so many places in one message are looked at, to choose the passage.
const TRIES: usize = 2_000;
/// The first two lines of a file are shorter than this.
const LONGEST_HEAD: u64 = 64 * 1024;

/// What is looked for: every one of these words, in one message, in any order.
#[derive(Clone)]
pub struct Words(Vec<String>);

impl Words {
    /// Nothing when there is no word in it.
    pub fn of(typed: &str) -> Option<Self> {
        let mut all: Vec<String> = typed.split_whitespace().map(small).collect();
        all.sort();
        all.dedup();
        (!all.is_empty()).then_some(Self(all))
    }
}

/// What was said in a kept conversation.
struct Said {
    /// Where it stands among the entries.
    entry: usize,
    person: bool,
    text: String,
}

type Heads = Box<dyn Fn(&str) -> Option<Option<String>> + Send>;
type Texts = fn(&str, &dyn Fn() -> bool) -> Option<Vec<Said>>;

/// A folder with kept conversations of one program, and which of them are looked in.
pub struct Shelf {
    folder: PathBuf,
    form: Form,
    /// From the second line of a file: nothing when it cannot be read, and an empty one when the
    /// conversation is not to be looked in.
    head: Heads,
    said: Texts,
}

impl Shelf {
    /// Only the conversations that were kept with the account of `keep` are looked in, and of them
    /// those to which `mine` gives a number, in the words of the program. `W`, `P` and `O` are those
    /// of [`kept::Files::read`]: what that one takes for damaged is not looked in here.
    pub fn of<W, P, O>(
        keep: Keep,
        form: Form,
        mine: impl Fn(&P) -> Option<String> + Send + 'static,
    ) -> Self
    where
        W: DeserializeOwned,
        P: DeserializeOwned,
        O: Own,
    {
        let Keep { folder, account, .. } = keep;
        let head = move |line: &str| {
            let head: Head<W, P> = serde_json::from_str(line).ok()?;
            Some((head.account == account).then(|| mine(&head.open)).flatten())
        };
        Self { folder, form, head: Box::new(head), said: said::<O> }
    }
}

/// What was said, in the order in which it stands. Nothing when one line cannot be read, or when
/// the search was called off.
fn said<O: Own>(lines: &str, goes: &dyn Fn() -> bool) -> Option<Vec<Said>> {
    let mut all = vec![];
    for (entry, line) in lines.lines().enumerate() {
        if !goes() {
            return None;
        }
        let (person, text) = match serde_json::from_str::<Entry<O>>(line).ok()? {
            // Its words went back into the line for writing, and are not shown.
            Entry::Person { middle: true, sent: Sent::Refused { late: false, .. }, .. } => continue,
            Entry::Person { text, .. } => (true, text),
            Entry::Answer { text, .. } => (false, text),
            Entry::Own(own) => match own.says() {
                Some(text) => (false, text),
                None => continue,
            },
            _ => continue,
        };
        all.push(Said { entry, person, text });
    }
    Some(all)
}

/// One message in which all the words are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    /// The place whose conversation it is.
    pub place: String,
    /// The number of the conversation, in the words of the program.
    pub id: String,
    /// When the conversation was kept, in milliseconds since 1970. A message has no time of its own.
    pub at: u64,
    /// The first words of the person that were kept, in one line.
    pub words: String,
    /// Where the message stands among the entries of [`kept::Files::look`].
    pub entry: usize,
    /// The person wrote it, and not the program.
    pub person: bool,
    /// The passage in one line, in pieces: those with `true` are the words that were found.
    pub parts: Vec<(String, bool)>,
    /// The message has more before the passage, and after it.
    pub before: bool,
    pub after: bool,
}

/// How a search ended by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum End {
    /// All was read.
    All,
    /// There are [`MOST`] places, and the rest was not read.
    Full,
}

/// What came since the last one.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Portion {
    /// The newest conversation first, and in it the newest message.
    pub places: Vec<Found>,
    /// The places whose files cannot be read or are of another form.
    pub unread: Vec<String>,
    /// So many conversations were looked in until now.
    pub searched: usize,
    /// With it nothing more comes.
    pub end: Option<End>,
}

/// A search that goes on by itself, on a thread of its own, until it is over or called off.
pub struct Search {
    goes: Arc<AtomicBool>,
    parts: Mutex<Receiver<Portion>>,
    reads: Mutex<Option<JoinHandle<()>>>,
}

impl Search {
    pub fn start(shelves: Vec<Shelf>, words: Words) -> Self {
        let goes = Arc::new(AtomicBool::new(true));
        let (give, parts) = channel();
        let still = Arc::clone(&goes);
        let reads = thread::spawn(move || {
            run(&shelves, &words, &|| still.load(Ordering::Relaxed), &mut |part| {
                // An error only means that nobody listens any more.
                let _ = give.send(part);
            });
        });
        Self { goes, parts: Mutex::new(parts), reads: Mutex::new(Some(reads)) }
    }

    /// Waits for the next part. Nothing after the last one, and from the stop on.
    pub fn next(&self) -> Option<Portion> {
        let part = lock(&self.parts).recv().ok();
        part.filter(|_| self.goes.load(Ordering::Relaxed))
    }

    /// Calls it off. When this returns, nothing is read any more.
    pub fn stop(&self) {
        self.goes.store(false, Ordering::Relaxed);
        if let Some(reads) = lock(&self.reads).take() {
            let _ = reads.join();
        }
    }

    #[cfg(test)]
    fn is_over(&self) -> bool {
        lock(&self.reads).is_none()
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        self.stop();
    }
}

/// A poisoned lock only means that another thread panicked; what it holds is sound.
fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A file that is to be read.
struct Book<'a> {
    shelf: &'a Shelf,
    path: PathBuf,
    place: String,
    id: String,
    at: u64,
}

/// Looks through all, and asks `goes` before each piece that it reads and each message in it.
fn run(shelves: &[Shelf], words: &Words, goes: &dyn Fn() -> bool, give: &mut dyn FnMut(Portion)) {
    let mut now = Portion::default();
    let mut books = vec![];
    for shelf in shelves {
        let Ok(files) = fs::read_dir(&shelf.folder) else { continue };
        for path in files.filter_map(|file| Some(file.ok()?.path())) {
            if !goes() {
                return;
            }
            let Some(place) = kept::place_of(shelf.form.name, &path) else { continue };
            match first_lines(shelf, &path) {
                Some((at, Some(id))) => books.push(Book { shelf, path, place, id, at }),
                Some((_, None)) => {}
                None => now.unread.push(place),
            }
        }
    }
    books.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.place.cmp(&b.place)));

    let mut left = MOST;
    for book in books {
        let read = whole(&book, goes);
        if !goes() {
            return;
        }
        let Some((at, said)) = read else {
            now.unread.push(book.place);
            continue;
        };
        now.searched += 1;
        let first = said.iter().find(|one| one.person).map(|one| in_one_line(&one.text, 200));
        for one in said.iter().rev() {
            if !goes() {
                return;
            }
            let Some(passage) = passage(&one.text, words) else { continue };
            now.places.push(Found {
                place: book.place.clone(),
                id: book.id.clone(),
                at,
                words: first.clone().unwrap_or_default(),
                entry: one.entry,
                person: one.person,
                parts: passage.parts,
                before: passage.before,
                after: passage.after,
            });
            left -= 1;
            if left == 0 {
                return give(Portion { end: Some(End::Full), ..now });
            }
            if now.places.len() == AT_ONCE {
                give(next(&mut now));
            }
        }
        if !now.places.is_empty() {
            give(next(&mut now));
        }
    }
    if goes() {
        give(Portion { end: Some(End::All), ..now });
    }
}

/// What has come, and the count goes on.
fn next(now: &mut Portion) -> Portion {
    let searched = now.searched;
    std::mem::replace(now, Portion { searched, ..Portion::default() })
}

/// When it was kept, and its number when it is to be looked in. Nothing when it cannot be read.
fn first_lines(shelf: &Shelf, path: &Path) -> Option<(u64, Option<String>)> {
    let mut lines = BufReader::new(File::open(path).ok()?.take(LONGEST_HEAD)).lines();
    let (at, _) = kept::stamp(shelf.form.first, &lines.next()?.ok()?)?;
    let head = lines.next()?.ok()?;
    Some((at, (shelf.head)(&head)?))
}

/// All that was said in it. It is looked at anew: it can be another one since [`first_lines`].
fn whole(book: &Book, goes: &dyn Fn() -> bool) -> Option<(u64, Vec<Said>)> {
    let file = File::open(&book.path).ok()?;
    let text = kept::text(file, goes).ok()??;
    let (at, body) = kept::whole(book.shelf.form.first, &text)?;
    let (head, lines) = body.split_once('\n').unwrap_or((body, ""));
    match (book.shelf.head)(head)? {
        Some(id) if id == book.id => Some((at, (book.shelf.said)(lines, goes)?)),
        _ => Some((at, vec![])),
    }
}

struct Passage {
    parts: Vec<(String, bool)>,
    before: bool,
    after: bool,
}

/// Small letters, each by itself, so that a place in them can be found again in the text.
fn small(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

/// Where a word stands: in bytes, and in letters.
struct Mark {
    from: (usize, usize),
    to: (usize, usize),
    word: usize,
}

/// The part of the text in which most of the words are, when all of them are in the text.
fn passage(text: &str, words: &Words) -> Option<Passage> {
    let low = small(text);
    if !words.0.iter().all(|word| low.contains(word)) {
        return None;
    }
    let marks = marks(text, &low, words);
    let mut best = (0, marks.first()?);
    for (n, first) in marks.iter().enumerate() {
        let near = marks[n..].iter().take_while(|m| m.to.1 <= first.from.1 + LETTERS - LEAD);
        let mut seen: Vec<_> = near.map(|mark| mark.word).collect();
        seen.sort_unstable();
        seen.dedup();
        if seen.len() > best.0 {
            best = (seen.len(), first);
        }
        if seen.len() == words.0.len() {
            break;
        }
    }
    let first = best.1;
    let (from, to) = around(text, first);

    let mut line = Line::default();
    let mut at = from;
    for mark in marks.iter().filter(|m| m.from.0 >= first.from.0 && m.to.0 <= to) {
        // One word can stand inside another.
        if mark.to.0 > at {
            line.add(&text[at..mark.from.0.max(at)], false);
            line.add(&text[mark.from.0.max(at)..mark.to.0], true);
            at = mark.to.0;
        }
    }
    line.add(&text[at..to], false);
    Some(Passage {
        parts: line.parts,
        before: !text[..from].trim().is_empty(),
        after: !text[to..].trim().is_empty(),
    })
}

/// The places of the words, in the order of the text.
fn marks(text: &str, low: &str, words: &Words) -> Vec<Mark> {
    let mut found = vec![];
    for (n, word) in words.0.iter().enumerate() {
        found.extend(low.match_indices(&**word).take(TRIES).map(|(at, w)| (at, at + w.len(), n)));
    }
    let mut ends: Vec<usize> = found.iter().flat_map(|(from, to, _)| [*from, *to]).collect();
    ends.sort_unstable();
    ends.dedup();
    // The same places in the text itself. A letter that becomes two is taken whole.
    let mut there = Vec::with_capacity(ends.len());
    let mut lows = 0;
    for (letter, (at, c)) in text.char_indices().enumerate() {
        while ends.get(there.len()).is_some_and(|end| *end <= lows) {
            there.push((at, letter));
        }
        if there.len() == ends.len() {
            break;
        }
        lows += c.to_lowercase().map(char::len_utf8).sum::<usize>();
    }
    there.resize(ends.len(), (text.len(), usize::MAX / 2));
    let of = |low: usize| there[ends.partition_point(|end| *end < low)];
    let mut all: Vec<_> = found
        .into_iter()
        .map(|(from, to, word)| Mark { from: of(from), to: of(to), word })
        .filter(|mark| mark.from.0 < mark.to.0)
        .collect();
    all.sort_by_key(|mark| (mark.from.0, mark.to.0));
    all
}

/// The beginning and the end of a passage round this place. It does not begin or end inside a word
/// when there is a space near.
fn around(text: &str, first: &Mark) -> (usize, usize) {
    let near = text[..first.from.0].char_indices().rev().take(LEAD).last();
    let mut from = near.map_or(first.from.0, |(at, _)| at);
    if from > 0 {
        from += text[from..first.from.0].find(char::is_whitespace).unwrap_or(0);
    }
    let start = first.to.0;
    let left = LETTERS.saturating_sub(text[from..start].chars().count());
    let Some((more, _)) = text[start..].char_indices().nth(left) else {
        return (from, text.len());
    };
    let to = start + more;
    (from, text[start..to].rfind(char::is_whitespace).map_or(to, |at| start + at))
}

/// A text in one line: what separates two words is one space, also between two pieces.
#[derive(Default)]
struct Line {
    parts: Vec<(String, bool)>,
    space: bool,
}

impl Line {
    fn add(&mut self, text: &str, marked: bool) {
        for c in text.chars() {
            if c.is_whitespace() {
                self.space = !self.parts.is_empty();
                continue;
            }
            if std::mem::take(&mut self.space) {
                self.put(' ', false);
            }
            self.put(c, marked);
        }
    }

    fn put(&mut self, c: char, marked: bool) {
        match self.parts.last_mut() {
            Some((text, as_this)) if *as_this == marked => text.push(c),
            _ => self.parts.push((c.into(), marked)),
        }
    }
}

/// The first words of a text in one line, of so many letters, and `…` when there are more.
pub fn in_one_line(text: &str, letters: usize) -> String {
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
        // It can be a whole file.
        if line.len() > letters * 4 {
            break;
        }
    }
    if let Some((end, _)) = line.char_indices().nth(letters) {
        line.truncate(end);
        line.push('…');
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kept::{Files, Form, Head, Keep, LARGEST, body};
    use crate::{Entry, Nothing, Sent};
    use std::cell::{Cell, RefCell};
    use std::fs;
    use std::io::Read;
    use std::path::Path;
    use std::sync::atomic::AtomicUsize;

    const FORM: Form = Form { name: "other", first: "other-kept 1" };

    fn person(text: &str) -> Entry {
        Entry::Person {
            text: text.into(),
            sent: Sent::Yes,
            pictures: vec!["картина-име.png".into()],
            skills: vec![],
            files: vec![],
            middle: false,
            mark: None,
        }
    }

    fn answer(text: &str) -> Entry {
        Entry::Answer { text: text.into(), finished: true, by: None }
    }

    fn head(account: &str, open: u32) -> Head<String, u32> {
        Head {
            account: account.into(),
            account_name: "Име".into(),
            who: None,
            open,
            fill: None,
            going: false,
            cut: false,
        }
    }

    /// Kept at this time, which the first line says and the sum does not cover.
    fn put(folder: &Path, place: &str, at: u64, account: &str, entries: &[Entry]) {
        let text = body(head(account, 7), entries);
        Files::of(folder, place, FORM).unwrap().write(&text).unwrap();
        let mut files = fs::read_dir(folder).unwrap().map(|file| file.unwrap().path());
        let path = files.find(|p| kept::place_of("other", p).as_deref() == Some(place)).unwrap();
        let all = fs::read_to_string(&path).unwrap();
        let (first, rest) = all.split_once('\n').unwrap();
        let mut first: Vec<_> = first.split(' ').map(String::from).collect();
        first[2] = at.to_string();
        fs::write(path, format!("{}\n{rest}", first.join(" "))).unwrap();
    }

    fn shelf(folder: &Path) -> Shelf {
        let keep =
            Keep {
                folder: folder.into(), account: "work".into(), account_name: "Работа".into()
            };
        Shelf::of::<String, u32, Nothing>(keep, FORM, |open| Some(format!("разговор {open}")))
    }

    /// All that a search gives, and it is said once that it is over.
    fn look(shelves: &[Shelf], typed: &str) -> Portion {
        let mut all = Portion::default();
        run(shelves, &Words::of(typed).unwrap(), &|| true, &mut |one| {
            assert_eq!(all.end, None, "nothing comes after the end");
            all.places.extend(one.places);
            all.unread.extend(one.unread);
            (all.searched, all.end) = (one.searched, one.end);
        });
        assert!(all.end.is_some());
        all
    }

    fn passages(found: &Portion) -> Vec<String> {
        let one = |place: &Found| {
            let parts = place.parts.iter();
            let text = parts.map(|(t, marked)| if *marked { format!("[{t}]") } else { t.clone() });
            text.collect::<String>()
        };
        found.places.iter().map(one).collect()
    }

    fn of_text(text: &str, typed: &str) -> Vec<String> {
        let folder = tempfile::tempdir().unwrap();
        put(folder.path(), "a", 1, "work", &[answer(text)]);
        passages(&look(&[shelf(folder.path())], typed))
    }

    /// The names of the files, with what is in them.
    fn state(folder: &Path) -> Vec<(String, Vec<u8>)> {
        let of = |e: std::io::Result<fs::DirEntry>| {
            let e = e.unwrap();
            (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap_or_default())
        };
        let mut all: Vec<_> = fs::read_dir(folder).unwrap().map(of).collect();
        all.sort();
        all
    }

    #[test]
    fn a_place_says_which_conversation_who_spoke_where_and_the_words() {
        let folder = tempfile::tempdir().unwrap();
        put(
            folder.path(),
            "сесия 1",
            5,
            "work",
            &[
                person("Къде са\nснимките от Рила?"),
                Entry::Did { what: "plan".into(), text: "Рила".into(), end: None },
                answer("В папка **Рила**, 214 на брой."),
            ],
        );
        let found = look(&[shelf(folder.path())], "рила");
        let of = |entry, person, before: &str, word: &str, after: &str| Found {
            place: "сесия 1".into(),
            id: "разговор 7".into(),
            at: 5,
            words: "Къде са снимките от Рила?".into(),
            entry,
            person,
            parts: vec![(before.into(), false), (word.into(), true), (after.into(), false)],
            before: false,
            after: false,
        };
        assert_eq!(
            found.places,
            [
                of(2, false, "В папка **", "Рила", "**, 214 на брой."),
                of(0, true, "Къде са снимките от ", "Рила", "?")
            ],
            "the newest first"
        );
        assert_eq!((found.searched, found.end, found.unread.len()), (1, Some(End::All), 0));
    }

    #[test]
    fn letter_case_hides_nothing() {
        assert_eq!(
            of_text("Преходът е ЪГЪЛ, а ѝ", "ПРЕХОД ъгъл Ѝ"),
            ["[Преход]ът е [ЪГЪЛ], а [ѝ]"]
        );
        assert_eq!(
            of_text("Straße и İзток", "STRASSE"),
            [""; 0],
            "other letters are other letters"
        );
        // One letter that becomes two when it is small.
        assert_eq!(of_text("ab İİ Рила cd", "рила"), ["ab İİ [Рила] cd"]);
        assert_eq!(of_text("ab İİ", "i"), ["ab [İİ]"]);
    }

    #[test]
    fn every_word_must_be_in_the_same_message() {
        let folder = tempfile::tempdir().unwrap();
        put(folder.path(), "a", 1, "work", &[person("море и планина"), answer("само море")]);
        let shelf = [shelf(folder.path())];
        assert_eq!(passages(&look(&shelf, " планина  МОРЕ ")), ["[море] и [планина]"]);
        assert_eq!(look(&shelf, "море").places.len(), 2);
        assert_eq!(look(&shelf, "море пустиня").places.len(), 0);
        assert!(Words::of(" \n\t ").is_none());
    }

    #[test]
    fn the_passage_is_the_one_with_the_most_of_the_words_in_it() {
        let far = "нещо друго ".repeat(60);
        let text = format!("Рила. {far}Пак Рила и хижа\nМальовица, край. {far}");
        let found = &of_text(&text, "хижа рила")[0];
        assert!(found.contains("Пак [Рила] и [хижа] Мальовица, край."), "{found}");
        assert!(found.chars().count() <= 160 + 4, "{found}");
        assert!(found.starts_with("друго нещо") || found.starts_with("нещо друго"), "{found}");
        // Words that are far from one another: the passage begins with the first of them.
        let text = format!("Рила {far} хижа");
        assert!(of_text(&text, "хижа рила")[0].starts_with("[Рила] нещо"));
    }

    #[test]
    fn a_passage_says_whether_it_is_cut() {
        let folder = tempfile::tempdir().unwrap();
        let long = "дума ".repeat(100);
        let of = [format!("{long}Рила"), format!("Рила {long}"), "ѝ".repeat(500) + "рила"];
        put(folder.path(), "a", 1, "work", &of.map(|text| answer(&text)));
        let found = look(&[shelf(folder.path())], "рила");
        let cut: Vec<_> = found.places.iter().map(|p| (p.before, p.after)).collect();
        assert_eq!(cut, [(true, false), (false, true), (true, false)]);
        assert!(passages(&found)[2].ends_with("дума [Рила]"));
        assert!(
            passages(&found)[0].ends_with("ѝ[рила]"),
            "a text without a space has a passage too"
        );
        // One that is longer than a passage is shown whole.
        assert_eq!(of_text(&"я".repeat(300), &"Я".repeat(300)), [format!("[{}]", "я".repeat(300))]);
    }

    #[test]
    fn only_what_was_said_is_looked_in() {
        let folder = tempfile::tempdir().unwrap();
        let mut refused = person("тайна");
        if let Entry::Person { middle, sent, .. } = &mut refused {
            (*middle, *sent) = (true, Sent::Refused { why: "тайна".into(), late: false });
        }
        let command = Entry::Command {
            command: "тайна".into(),
            folder: "тайна".into(),
            status: "completed".into(),
            code: None,
        };
        let change = crate::Change {
            path: "тайна".into(),
            how: "add".into(),
            to: None,
            diff: "тайна".into(),
        };
        let files = Entry::Files { changes: vec![change], status: "completed".into() };
        let trouble = Entry::Trouble { why: "тайна".into(), goes_on: false };
        put(folder.path(), "a", 1, "work", &[refused, command, files, trouble, person("друго")]);
        let shelf = [shelf(folder.path())];
        assert_eq!(look(&shelf, "тайна").places, []);
        assert_eq!(look(&shelf, "картина").places, [], "the name of a picture is no word of it");
    }

    /// Its text did not go back into the line: it is read in the conversation, and nowhere else.
    #[test]
    fn a_message_that_was_refused_late_is_found() {
        let folder = tempfile::tempdir().unwrap();
        let mut refused = person("тайна");
        if let Entry::Person { middle, sent, .. } = &mut refused {
            (*middle, *sent) = (true, Sent::Refused { why: "Рила".into(), late: true });
        }
        put(folder.path(), "a", 1, "work", &[person("друго"), refused]);
        let shelf = [shelf(folder.path())];
        let found = look(&shelf, "тайна").places;
        assert_eq!(found.iter().map(|p| (p.entry, p.person)).collect::<Vec<_>>(), [(1, true)]);
        assert_eq!(look(&shelf, "рила").places, [], "why it was refused was not said by anybody");
    }

    #[test]
    fn a_conversation_of_another_account_or_not_of_the_caller_is_as_if_it_was_not_there() {
        let folder = tempfile::tempdir().unwrap();
        put(folder.path(), "mine", 1, "work", &[person("Рила")]);
        put(folder.path(), "other", 2, "private", &[person("Рила")]);
        fs::write(folder.path().join("foreign-a.kept"), "Рила").unwrap();
        fs::write(folder.path().join("others-a.kept"), "Рила").unwrap();
        let found = look(&[shelf(folder.path())], "рила");
        assert_eq!(found.places.iter().map(|p| &*p.place).collect::<Vec<_>>(), ["mine"]);
        assert_eq!((found.searched, found.unread), (1, vec![]));

        let keep = Keep {
            folder: folder.path().into(),
            account: "work".into(),
            account_name: String::new(),
        };
        let none = Shelf::of::<String, u32, Nothing>(keep, FORM, |_| None);
        let found = look(&[none], "рила");
        assert_eq!((found.places.len(), found.searched), (0, 0));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named_by_its_place_and_stays_as_it_is() {
        let folder = tempfile::tempdir().unwrap();
        for place in ["a", "b", "c", "d", "E 1"] {
            put(folder.path(), place, 1, "work", &[person("ТАЙНА дума")]);
        }
        let change = |place: &str, how: &dyn Fn(&str) -> String| {
            let path = folder.path().join(format!("other-{place}.kept"));
            fs::write(&path, how(&fs::read_to_string(&path).unwrap())).unwrap();
        };
        change("a", &|all| all.replace("ТАЙНА", "ТАЙНИ"));
        change("b", &|all| all.replace("other-kept 1", "other-kept 2"));
        change("%45%201", &|all| all[..all.len() - 3].into());
        change("d", &|all| {
            let (_, rest) = all.split_once('\n').unwrap();
            let odd = rest.replace("\"kind\":\"person\"", "\"kind\":\"newer\"");
            let text = format!("other-kept 1 1 {:016x}\n{odd}", crate::kept::sum(&odd));
            text
        });
        fs::write(folder.path().join("other-e.kept"), [0xff, 0xfe, 0]).unwrap();
        fs::write(folder.path().join("other-f.kept"), vec![b'a'; LARGEST + 200]).unwrap();
        fs::write(folder.path().join("other-g.kept"), "").unwrap();
        fs::create_dir(folder.path().join("other-h.kept")).unwrap();
        fs::write(folder.path().join("other-i.damaged"), "ТАЙНА").unwrap();
        fs::write(folder.path().join("other-j.line"), "ТАЙНА").unwrap();
        fs::write(folder.path().join("other-k.kept-new"), "ТАЙНА").unwrap();
        let before = state(folder.path());
        let mut found = look(&[shelf(folder.path())], "тайн");
        found.unread.sort();
        assert_eq!(found.unread, ["E 1", "a", "b", "d", "e", "f", "g", "h"]);
        assert_eq!(found.places.iter().map(|p| &*p.place).collect::<Vec<_>>(), ["c"]);
        assert_eq!(found.searched, 1);
        assert_eq!(state(folder.path()), before, "nothing is written, renamed or put aside");
    }

    #[test]
    fn the_newest_conversation_is_first_and_several_folders_are_one_search() {
        let folders = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
        put(folders[0].path(), "a", 10, "work", &[person("Рила")]);
        put(folders[0].path(), "b", 30, "work", &[person("Рила")]);
        put(folders[1].path(), "c", 20, "work", &[person("Рила")]);
        let missing = folders[1].path().join("няма");
        let all = [shelf(folders[0].path()), shelf(folders[1].path()), shelf(&missing)];
        let found = look(&all, "рила");
        assert_eq!(found.places.iter().map(|p| &*p.place).collect::<Vec<_>>(), ["b", "c", "a"]);
        assert_eq!((found.searched, found.end), (3, Some(End::All)));
    }

    #[test]
    fn the_first_places_come_while_the_rest_is_not_read_yet() {
        let folder = tempfile::tempdir().unwrap();
        for (place, at) in [("a", 1), ("b", 2), ("c", 3)] {
            put(folder.path(), place, at, "work", &[person("Рила")]);
        }
        let given = RefCell::new(vec![]);
        run(&[shelf(folder.path())], &Words::of("рила").unwrap(), &|| true, &mut |one| {
            if one.end.is_none() {
                // What is read later is not there any more.
                let _ = fs::remove_file(folder.path().join("other-a.kept"));
            }
            given.borrow_mut().push((one.places.len(), one.searched, one.end));
        });
        assert_eq!(*given.borrow(), [(1, 1, None), (1, 2, None), (0, 2, Some(End::All))]);
    }

    #[test]
    fn many_places_come_in_portions_and_there_is_an_end_to_them() {
        let folder = tempfile::tempdir().unwrap();
        put(folder.path(), "a", 1, "work", &vec![person("Рила"); MOST + 10]);
        let mut sizes = vec![];
        let mut end = None;
        run(&[shelf(folder.path())], &Words::of("рила").unwrap(), &|| true, &mut |one| {
            sizes.push(one.places.len());
            end = one.end;
        });
        assert_eq!((sizes.iter().sum::<usize>(), end), (MOST, Some(End::Full)));
        assert!(sizes.iter().all(|n| *n <= AT_ONCE) && sizes.len() >= MOST / AT_ONCE);
    }

    #[test]
    fn one_that_is_called_off_reads_no_further() {
        let folder = tempfile::tempdir().unwrap();
        put(folder.path(), "a", 1, "work", &[person("Рила")]);
        put(folder.path(), "b", 2, "work", &vec![person("Рила"); 100]);
        let (goes, given) = (Cell::new(true), Cell::new(0));
        run(&[shelf(folder.path())], &Words::of("рила").unwrap(), &|| goes.get(), &mut |one| {
            given.set(given.get() + 1);
            assert_eq!(one.end, None);
            goes.set(false);
        });
        assert_eq!(given.get(), 1, "no other part, and not a word that it is over");

        /// Gives letters for much longer than it is to be asked, and counts how often it is.
        struct Long<'a>(&'a Cell<usize>);
        impl Read for Long<'_> {
            fn read(&mut self, to: &mut [u8]) -> std::io::Result<usize> {
                self.0.set(self.0.get() + 1);
                to.fill(b'a');
                Ok(if self.0.get() < 1000 { to.len() } else { 0 })
            }
        }
        let asked = Cell::new(0);
        let read = crate::kept::pieces(Long(&asked), &|| asked.get() < 3).unwrap();
        assert!(read.is_none() && asked.get() < 40, "{} readings", asked.get());
    }

    #[test]
    fn a_running_search_gives_its_parts_and_nothing_after_the_stop() {
        let folder = tempfile::tempdir().unwrap();
        for n in 0..5 {
            put(folder.path(), &format!("p{n}"), n, "work", &[person("Рила")]);
        }
        let words = || Words::of("рила").unwrap();
        let search = Search::start(vec![shelf(folder.path())], words());
        let mut places = 0;
        loop {
            let part = search.next().expect("it is not over yet");
            places += part.places.len();
            if part.end.is_some() {
                break;
            }
        }
        assert_eq!(places, 5);
        assert!(search.next().is_none(), "after the end there is nothing");

        let search = Search::start(vec![shelf(folder.path())], words());
        search.stop();
        assert!(search.next().is_none(), "also what was found before the stop");
        assert!(search.is_over(), "nothing of it reads any more");
        // The files are free, and a second stop is no harm.
        search.stop();
        fs::remove_dir_all(folder.path()).unwrap();
    }

    /// The stop comes while the first of five files is read: the other four are not opened.
    #[test]
    fn a_search_that_is_stopped_opens_no_further_file() {
        let folder = tempfile::tempdir().unwrap();
        for n in 0..5 {
            put(folder.path(), &format!("p{n}"), n, "work", &[person("Рила")]);
        }
        let (begun, begins) = channel();
        let (go_on, waits) = channel::<()>();
        let opened = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&opened);
        let keep = Keep {
            folder: folder.path().into(),
            account: "work".into(),
            account_name: "Работа".into(),
        };
        let shelf = Shelf::of::<String, u32, Nothing>(keep, FORM, move |open| {
            if count.fetch_add(1, Ordering::Relaxed) == 0 {
                begun.send(()).unwrap();
                waits.recv().unwrap();
            }
            Some(open.to_string())
        });
        let search = Search::start(vec![shelf], Words::of("рила").unwrap());
        begins.recv().unwrap();
        thread::scope(|both| {
            both.spawn(|| search.stop());
            while search.goes.load(Ordering::Relaxed) {
                thread::yield_now();
            }
            go_on.send(()).unwrap();
        });
        assert_eq!(opened.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn a_conversation_is_kept_also_while_it_is_searched() {
        let folder = tempfile::tempdir().unwrap();
        put(folder.path(), "a", 1, "work", &[person("Рила")]);
        let path = folder.path().join("other-a.kept");
        let open = fs::File::open(&path).unwrap();
        put(folder.path(), "a", 2, "work", &[person("Пирин")]);
        drop(open);
        assert_eq!(look(&[shelf(folder.path())], "пирин").places.len(), 1);
    }
}
