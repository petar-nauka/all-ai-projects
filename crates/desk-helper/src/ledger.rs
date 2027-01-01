//! `helper-uses.jsonl`: what was asked of which model, and what it cost. It also holds the most for a
//! day, by one rule: the worst is on the disk before anything is sent, and only a count that came
//! lowers it. So the most holds with two at once, after a crash, and with a service that counts nothing.
//!
//! The file can be deleted, also by a session: it runs as the user. That is no wall, but it is seen:
//! what counts for the day stands in a second place too, and while the file shows less nothing is sent.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

const FILE: &str = "helper-uses.jsonl";
/// The one before. An older one goes.
const EARLIER: &str = "helper-uses.earlier.jsonl";
const LARGEST: u64 = 1024 * 1024;
/// In milliseconds. The sum is of the last 24 hours, and not of a date.
pub const DAY: u64 = 24 * 60 * 60 * 1000;
/// Windows sets its clock by a few seconds now and then. That is not worth a word.
const AHEAD: u64 = 60 * 1000;

/// Whose task it is. The text itself is not kept, only its first line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    pub session: String,
    pub session_name: String,
    pub project: i64,
    pub project_name: String,
    pub model: String,
    pub first_line: String,
}

/// How it ended. All sums are in billionths of a dollar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    pub how: How,
    /// The tokens that the service counted.
    pub into: Option<u64>,
    pub out: Option<u64>,
    pub cost: u64,
    pub seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    Whole,
    /// The most tokens were used up.
    CutByMost,
    /// The service broke off, was silent for too long or said something that is no answer.
    CutByService,
    /// It did not take the task, and said this status.
    Refused(u32),
    /// Nothing had left the computer.
    NotSent,
    /// The user, the end of the session, or the session itself.
    Stopped,
}

#[derive(Serialize, Deserialize)]
struct Line {
    /// In milliseconds since 1970.
    at: u64,
    /// The same in both lines of a task.
    number: u64,
    #[serde(flatten)]
    what: What,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum What {
    Open { about: About, worst: u64 },
    End(End),
}

/// What one task cost, or can cost while it is open, for the second place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cost {
    pub number: u64,
    /// In milliseconds since 1970.
    pub at: u64,
    pub cost: u64,
}

/// Another place than the file, for example the database of the window.
pub trait Second: Send + Sync {
    fn read(&self) -> io::Result<Vec<Cost>>;
    /// In place of the one with the same number, if there is one.
    fn keep(&self, cost: Cost) -> io::Result<()>;
    /// All that are not later than this.
    fn forget(&self, until: u64) -> io::Result<()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spent {
    pub sum: u64,
    /// Some of it was written down with an hour that has not come yet, so it counts for longer.
    pub ahead: bool,
}

/// Why nothing may be sent.
#[derive(Debug)]
pub enum NotOpened {
    /// So much is left of the day, and so much it could cost.
    TooMuch { left: u64, worst: u64, ahead: bool },
    /// The file shows less than was spent: it was deleted, or something in it was.
    Lost { was: u64, shows: u64 },
    /// The ledger cannot be read or written, so nobody knows what was spent.
    NoLedger(io::Error),
}

/// One for the whole program, and one program for a data folder.
pub struct Ledger {
    folder: PathBuf,
    second: Option<Box<dyn Second>>,
    alone: Mutex<()>,
}

impl Ledger {
    pub fn at(folder: PathBuf, second: Option<Box<dyn Second>>) -> Self {
        Self { folder, second, alone: Mutex::new(()) }
    }

    /// Before the sending: when this comes back without an error, the worst is on the disk. `most` is
    /// what may be spent in a day.
    pub fn open(
        &self,
        at: u64,
        number: u64,
        about: About,
        worst: u64,
        most: u64,
    ) -> Result<(), NotOpened> {
        let _alone = self.alone.lock().unwrap_or_else(PoisonError::into_inner);
        let Spent { sum, ahead } = self.look(at)?;
        let left = most.saturating_sub(sum);
        if worst > left {
            return Err(NotOpened::TooMuch { left, worst, ahead });
        }
        let line = Line { at, number, what: What::Open { about, worst } };
        // The file first, so that after a sudden end it never shows less than the second place.
        self.write(&line).map_err(NotOpened::NoLedger)?;
        let Some(second) = &self.second else { return Ok(()) };
        let kept = second.keep(Cost { number, at, cost: worst });
        kept.and_then(|()| second.forget(at.saturating_sub(DAY))).map_err(NotOpened::NoLedger)
    }

    /// After it. When this line does not come to the disk, the worst stays.
    pub fn end(&self, at: u64, number: u64, end: End) -> io::Result<()> {
        let _alone = self.alone.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(second) = &self.second {
            // Here the second place first, for the same reason.
            second.keep(Cost { number, at, cost: end.cost })?;
        }
        self.write(&Line { at, number, what: What::End(end) })
    }

    /// What was spent in the last 24 hours, with the worst of what is still open.
    pub fn spent(&self, now: u64) -> Result<Spent, NotOpened> {
        let _alone = self.alone.lock().unwrap_or_else(PoisonError::into_inner);
        self.look(now)
    }

    /// He has read that the file shows less, and wants to go on by what is in it.
    pub fn go_on(&self) -> io::Result<()> {
        let _alone = self.alone.lock().unwrap_or_else(PoisonError::into_inner);
        self.second.as_ref().map_or(Ok(()), |second| second.forget(u64::MAX))
    }

    fn look(&self, now: u64) -> Result<Spent, NotOpened> {
        let spent = self.sum(now).map_err(NotOpened::NoLedger)?;
        if let Some(second) = &self.second {
            let all = second.read().map_err(NotOpened::NoLedger)?;
            let counts = all.iter().filter(|one| one.at.saturating_add(DAY) > now);
            let was = counts.fold(0_u64, |sum, one| sum.saturating_add(one.cost));
            if was > spent.sum {
                return Err(NotOpened::Lost { was, shows: spent.sum });
            }
        }
        Ok(spent)
    }

    fn sum(&self, now: u64) -> io::Result<Spent> {
        // The number comes from the clock, so after it was put back one can come a second time.
        let (mut costs, mut before) = (HashMap::new(), 0_u64);
        let mut ahead = false;
        for line in lines(&self.folder)? {
            // One from the future counts too: a clock that is put back frees nothing. An end counts for a
            // day by itself, and also as long as its beginning does.
            let counts = line.at.saturating_add(DAY) > now;
            ahead |= line.at > now.saturating_add(AHEAD);
            match line.what {
                What::Open { worst, .. } if counts => {
                    let same = costs.insert(line.number, worst);
                    before = before.saturating_add(same.unwrap_or_default());
                }
                What::End(end) if counts || costs.contains_key(&line.number) => {
                    costs.insert(line.number, end.cost);
                }
                _ => {}
            }
        }
        let sum = costs.values().fold(before, |sum, cost| sum.saturating_add(*cost));
        Ok(Spent { sum, ahead })
    }

    fn write(&self, line: &Line) -> io::Result<()> {
        let mut text = serde_json::to_vec(line)?;
        text.push(b'\n');
        fs::create_dir_all(&self.folder)?;
        let path = self.folder.join(FILE);
        if fs::metadata(&path).is_ok_and(|about| about.len() + text.len() as u64 > LARGEST) {
            self.make_room(&path, line.at)?;
        }
        let mut file = OpenOptions::new().read(true).append(true).create(true).open(&path)?;
        if !ends_a_line(&mut file)? {
            // The power went in the middle of the last one.
            text.insert(0, b'\n');
        }
        file.write_all(&text)?;
        file.sync_data()
    }

    /// The earlier file goes only when nothing in it counts any more. Until then this one grows.
    fn make_room(&self, path: &Path, now: u64) -> io::Result<()> {
        let earlier = self.folder.join(EARLIER);
        let mut old = Vec::new();
        read(&earlier, &mut old)?;
        if old.iter().all(|line| line.at.saturating_add(DAY) <= now) {
            fs::rename(path, earlier)?;
        }
        Ok(())
    }
}

fn ends_a_line(file: &mut File) -> io::Result<bool> {
    if file.metadata()?.len() == 0 {
        return Ok(true);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0];
    file.read_exact(&mut last)?;
    Ok(last == *b"\n")
}

fn lines(folder: &Path) -> io::Result<Vec<Line>> {
    let mut all = Vec::new();
    for name in [EARLIER, FILE] {
        read(&folder.join(name), &mut all)?;
    }
    Ok(all)
}

/// A line that cannot be read is left out: it was cut while it was written. For the first line of a task
/// that means that nothing was sent, for the second that the worst stays.
fn read(path: &Path, all: &mut Vec<Line>) -> io::Result<()> {
    match File::open(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
        Ok(file) => {
            for line in BufReader::new(file).split(b'\n') {
                all.extend(serde_json::from_slice(&line?).ok());
            }
        }
    }
    Ok(())
}

/// One task, for the list that the user sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Past {
    pub at: u64,
    pub number: u64,
    pub about: About,
    pub worst: u64,
    /// Nothing while it runs, and for one that a crash cut.
    pub end: Option<End>,
}

/// What is written down in a folder, the oldest first.
pub fn past(folder: &Path) -> io::Result<Vec<Past>> {
    let mut all: BTreeMap<u64, Past> = BTreeMap::new();
    for Line { at, number, what } in lines(folder)? {
        match what {
            What::Open { about, worst } => {
                all.insert(number, Past { at, number, about, worst, end: None });
            }
            What::End(end) => {
                all.entry(number).and_modify(|past| past.end = Some(end));
            }
        }
    }
    Ok(all.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    const NOW: u64 = 1_798_329_600_000;

    fn about() -> About {
        About {
            session: "s1".into(),
            session_name: "Каталог".into(),
            project: 1,
            project_name: "Магазин".into(),
            model: "mimo-v2.6-flash".into(),
            first_line: "Функция, която".into(),
        }
    }

    fn end(cost: u64) -> End {
        End { how: How::Whole, into: Some(5), out: Some(6), cost, seconds: 2 }
    }

    struct Here(tempfile::TempDir, Ledger);

    fn here() -> Here {
        let folder = tempfile::tempdir().unwrap();
        let ledger = Ledger::at(folder.path().into(), None);
        Here(folder, ledger)
    }

    impl Here {
        fn open(&self, at: u64, number: u64, worst: u64) -> bool {
            match self.1.open(at, number, about(), worst, 100) {
                Ok(()) => true,
                Err(NotOpened::TooMuch { .. }) => false,
                Err(e) => panic!("{e:?}"),
            }
        }

        fn spent(&self, at: u64) -> u64 {
            self.1.spent(at).unwrap().sum
        }
    }

    #[test]
    fn the_worst_counts_until_a_count_comes_and_after_a_crash() {
        let here = here();
        assert!(here.open(NOW, 1, 60));
        assert!(!here.open(NOW, 2, 60), "the first still runs");
        // A new program over the same folder: the first was cut in the middle.
        let here = Here(tempfile::tempdir().unwrap(), Ledger::at(here.0.path().into(), None));
        assert_eq!(here.spent(NOW), 60);
        assert!(!here.open(NOW, 3, 41));
        here.1.end(NOW, 1, end(10)).unwrap();
        assert_eq!(here.spent(NOW), 10);
        assert!(here.open(NOW, 4, 90));
        assert!(!here.open(NOW, 5, 1));
        // One that cost more than its worst counts with all of it.
        here.1.end(NOW, 4, end(500)).unwrap();
        assert_eq!(here.spent(NOW), 510);
    }

    #[test]
    fn two_at_once_do_not_both_take_the_last_of_the_day() {
        let here = here();
        let opened = std::thread::scope(|threads| {
            let all: Vec<_> = (0..16)
                .map(|n| {
                    threads.spawn({
                        let here = &here;
                        move || here.open(NOW, n, 40)
                    })
                })
                .collect();
            all.into_iter().map(|one| one.join().unwrap()).filter(|o| *o).count()
        });
        assert_eq!(opened, 2);
        assert_eq!(here.spent(NOW), 80);
    }

    #[test]
    fn a_day_is_24_hours_and_a_clock_put_back_frees_nothing() {
        let here = here();
        assert!(here.open(NOW, 1, 70));
        here.1.end(NOW + 1000, 1, end(70)).unwrap();
        assert_eq!(here.spent(NOW + DAY), 70);
        assert_eq!(here.spent(NOW + DAY + 1000), 0);
        assert_eq!(here.spent(NOW - 40 * DAY), 70);
        assert!(!here.open(NOW - 40 * DAY, 2, 31));
        // An end that was written while the clock was back does not take its beginning away.
        here.1.end(NOW - 40 * DAY, 1, end(65)).unwrap();
        assert_eq!(here.spent(NOW + 1), 65);
        here.1.end(NOW + 1000, 1, end(70)).unwrap();
        // One that was never closed is free after a day too.
        assert!(here.open(NOW + DAY + 1000, 3, 100));
        assert_eq!(here.spent(NOW + 2 * DAY + 1000), 0);
    }

    #[test]
    fn a_number_that_comes_again_hides_nothing() {
        let here = here();
        assert!(here.open(NOW, 1, 30));
        here.1.end(NOW, 1, end(20)).unwrap();
        assert!(here.open(NOW, 1, 40));
        assert_eq!(here.spent(NOW), 60);
    }

    #[derive(Clone, Default)]
    struct Other(Arc<Mutex<(BTreeMap<u64, Cost>, bool)>>);

    impl Second for Other {
        fn read(&self) -> io::Result<Vec<Cost>> {
            Ok(self.0.lock().unwrap().0.values().copied().collect())
        }

        fn keep(&self, cost: Cost) -> io::Result<()> {
            let mut all = self.0.lock().unwrap();
            if all.1 {
                return Err(io::Error::other("closed"));
            }
            all.0.insert(cost.number, cost);
            Ok(())
        }

        fn forget(&self, until: u64) -> io::Result<()> {
            self.0.lock().unwrap().0.retain(|_, one| one.at > until);
            Ok(())
        }
    }

    #[test]
    fn a_file_that_is_deleted_or_cut_frees_nothing_until_he_says_so() {
        let folder = tempfile::tempdir().unwrap();
        let other = Other::default();
        let ledger = Ledger::at(folder.path().into(), Some(Box::new(other.clone())));
        let open = |at, number| ledger.open(at, number, about(), 30, 100);
        let lost = |spent| matches!(spent, Err(NotOpened::Lost { was: 50, shows }) if shows < 50);
        for number in [1, 2] {
            open(NOW, number).unwrap();
        }
        ledger.end(NOW + 5, 1, end(20)).unwrap();
        assert_eq!(ledger.spent(NOW + 5).unwrap(), Spent { sum: 50, ahead: false });

        let file = folder.path().join(FILE);
        let whole = fs::read_to_string(&file).unwrap();
        let first = whole.lines().next().unwrap();
        for shorter in ["", first] {
            fs::write(&file, shorter).unwrap();
            assert!(lost(ledger.spent(NOW + 5)));
            assert!(matches!(open(NOW + 5, 3), Err(NotOpened::Lost { .. })));
        }
        fs::remove_file(&file).unwrap();
        assert!(lost(ledger.spent(NOW + 5)));
        ledger.go_on().unwrap();
        open(NOW + 5, 3).unwrap();
        assert_eq!(ledger.spent(NOW + 5).unwrap().sum, 30);
        // After a day nothing of it counts, in neither place, and the second forgets it.
        assert_eq!(ledger.spent(NOW + 2 * DAY).unwrap().sum, 0);
        open(NOW + 2 * DAY, 4).unwrap();
        assert_eq!(other.read().unwrap().len(), 1);

        // When the second place is closed nothing goes out, and an end that it did not take leaves the worst.
        other.0.lock().unwrap().1 = true;
        assert!(matches!(open(NOW + 2 * DAY, 5), Err(NotOpened::NoLedger(_))));
        assert!(ledger.end(NOW + 2 * DAY, 4, end(1)).is_err());
        assert_eq!(ledger.spent(NOW + 2 * DAY).unwrap().sum, 60);
    }

    #[test]
    fn an_hour_that_has_not_come_yet_is_told() {
        let here = here();
        assert!(here.open(NOW + 40 * DAY, 1, 90));
        assert_eq!(here.1.spent(NOW).unwrap(), Spent { sum: 90, ahead: true });
        let no = here.1.open(NOW, 2, about(), 20, 100);
        assert!(matches!(no, Err(NotOpened::TooMuch { left: 10, ahead: true, .. })));
        assert!(!here.1.spent(NOW + 40 * DAY - 1000).unwrap().ahead);
    }

    #[test]
    fn what_cannot_be_read_or_written_lets_nothing_out() {
        let here = here();
        fs::create_dir(here.0.path().join(FILE)).unwrap();
        let no = here.1.open(NOW, 1, about(), 1, 100);
        assert!(matches!(no, Err(NotOpened::NoLedger(_))));

        let file = here.0.path().join("file");
        fs::write(&file, "").unwrap();
        let no = Ledger::at(file, None).open(NOW, 1, about(), 1, 100);
        assert!(matches!(no, Err(NotOpened::NoLedger(_))));
    }

    #[test]
    fn a_line_that_was_cut_does_not_hide_the_next() {
        let here = here();
        assert!(here.open(NOW, 1, 30));
        let mut file = File::options().append(true).open(here.0.path().join(FILE)).unwrap();
        file.write_all(b"{\"at\":17,\"number\":1,\"end\":{\"how\":\"who").unwrap();
        assert_eq!(here.spent(NOW), 30);
        assert!(here.open(NOW, 2, 40));
        assert_eq!(here.spent(NOW), 70);
        here.1.end(NOW, 2, end(1)).unwrap();
        let all = past(here.0.path()).unwrap();
        let ends: Vec<_> = all.iter().map(|one| (one.number, one.end.clone())).collect();
        assert_eq!(ends, [(1, None), (2, Some(end(1)))]);
        assert_eq!(all[0].about, about());
    }

    #[test]
    fn a_full_file_is_not_thrown_away_while_it_counts() {
        let here = here();
        let long = About { first_line: "x".repeat(200_000), ..about() };
        let open = |at, number| here.1.open(at, number, long.clone(), 1, 1000).unwrap();
        (0..14).for_each(|n| open(NOW, n));
        assert_eq!(here.spent(NOW), 14, "in two files, and none is lost");
        // The second day: the earlier file is of no use any more.
        (20..27).for_each(|n| open(NOW + 2 * DAY, n));
        assert_eq!(here.spent(NOW + 2 * DAY), 7);
        assert_eq!(fs::read_dir(here.0.path()).unwrap().count(), 2);
        assert!(past(here.0.path()).unwrap().iter().all(|one| one.number >= 5));
    }
}
