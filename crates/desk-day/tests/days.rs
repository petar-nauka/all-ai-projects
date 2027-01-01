//! Whole days with a clock from outside.

use desk_day::{Clock, Counted, DAYS, Date, GapWhy, Is, Now, Recorder, Session, Time};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use tempfile::TempDir;

const MINUTE: Time = 60_000;
const HOUR: Time = 60 * MINUTE;

/// A wall with its hour two hours before the universal time, and three from `summer` to `winter`.
struct Wall {
    now: AtomicI64,
    summer: Time,
    winter: Time,
}

impl Wall {
    fn before(&self, at: Time) -> Time {
        if (self.summer..self.winter).contains(&at) { 3 * HOUR } else { 2 * HOUR }
    }
}

impl Clock for Wall {
    fn now(&self) -> Time {
        self.now.load(Ordering::SeqCst)
    }

    fn date(&self, at: Time) -> Date {
        day("1970-01-01").plus((at + self.before(at)).div_euclid(24 * HOUR))
    }

    fn begins(&self, date: Date) -> Time {
        let mut days = 0;
        while day("1970-01-01").plus(days) < date {
            days += 1;
        }
        let wall = days * 24 * HOUR;
        // In Europe the hour changes far from midnight, so one of the two is right.
        let winter = wall - 2 * HOUR;
        wall - self.before(winter)
    }
}

fn day(text: &str) -> Date {
    Date::read(text).unwrap()
}

struct Desk {
    folder: TempDir,
    wall: Arc<Wall>,
    recorder: Recorder<Arc<Wall>>,
}

impl Desk {
    /// At this hour of 10 March 2026 on the wall.
    fn at(hour: Time) -> Self {
        let wall = Wall { now: AtomicI64::new(0), summer: Time::MAX, winter: Time::MAX };
        Self::on(wall, "2026-03-10", hour)
    }

    fn on(wall: Wall, date: &str, hour: Time) -> Self {
        wall.now.store(wall.begins(day(date)) + hour * HOUR, Ordering::SeqCst);
        let (folder, wall) = (tempfile::tempdir().unwrap(), Arc::new(wall));
        let recorder = Recorder::new(&folder.path().join("days"), Arc::clone(&wall));
        recorder.start();
        Self { folder, wall, recorder }
    }

    /// The program lives, with its sign each minute.
    fn lives(&self, minutes: i64) {
        for _ in 0..minutes {
            self.jumps(MINUTE);
            self.recorder.tick();
        }
    }

    /// Nobody gives a sign.
    fn jumps(&self, by: Time) {
        self.wall.now.fetch_add(by, Ordering::SeqCst);
    }

    /// Without an end.
    fn begins_again(&mut self) {
        self.recorder = Recorder::new(&self.days(), Arc::clone(&self.wall));
        self.recorder.start();
    }

    fn says(&self, sessions: &[(i64, Is)]) {
        // The first digit is the project.
        let now = |&(session, is)| Now { session, project: session / 10, is };
        self.recorder.hear(sessions.iter().map(now));
    }

    fn days(&self) -> PathBuf {
        self.folder.path().join("days")
    }

    fn counted(&self) -> Counted {
        self.recorder.day(self.recorder.today()).unwrap()
    }

    fn yesterday(&self) -> Counted {
        self.recorder.day(self.recorder.today().plus(-1)).unwrap()
    }
}

fn of(counted: &Counted, session: i64) -> &Session {
    counted.sessions.iter().find(|s| s.session == session).unwrap()
}

fn minutes(session: &Session) -> (i64, i64, usize) {
    (session.works / MINUTE, session.waits / MINUTE, session.turns)
}

fn whys(counted: &Counted) -> Vec<(GapWhy, i64)> {
    counted.gaps.iter().map(|gap| (gap.why, (gap.to - gap.from) / MINUTE)).collect()
}

#[test]
fn turns_and_their_ends() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Open)]);
    desk.lives(5);
    for (is, long) in [(Is::Works, 10), (Is::Waits, 3), (Is::Works, 2), (Is::Done, 30)] {
        desk.says(&[(11, is)]);
        desk.lives(long);
    }
    for end in [Is::Failed, Is::Stopped, Is::Unsaid] {
        desk.says(&[(11, Is::Works)]);
        desk.lives(1);
        desk.says(&[(11, end)]);
    }
    desk.says(&[(11, Is::Works)]);
    desk.lives(1);
    // Closed in the middle.
    desk.says(&[]);
    let counted = desk.counted();
    let one = of(&counted, 11);
    assert_eq!(minutes(one), (16, 3, 5));
    assert_eq!((one.failed, one.stopped, one.broken, one.under_way), (1, 1, 1, false));
    assert!(one.heard);
    assert_eq!(counted.projects[&1], 16 * MINUTE);
    assert!(!counted.damaged && counted.gaps.is_empty());
}

#[test]
fn a_wait_before_a_turn_is_no_turn() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Waits)]);
    desk.lives(4);
    desk.says(&[(11, Is::Open)]);
    assert_eq!(minutes(of(&desk.counted(), 11)), (0, 4, 0));
}

#[test]
fn a_program_that_tells_nothing_is_only_open() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Runs)]);
    desk.lives(125);
    desk.says(&[(11, Is::Closed)]);
    let counted = desk.counted();
    let one = of(&counted, 11);
    assert_eq!((one.open, one.heard, one.turns), (125 * MINUTE, false, 0));
    assert_eq!(counted.projects.get(&1), None);
}

#[test]
fn two_side_by_side_are_never_more_than_the_day_has() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Works), (12, Is::Works), (21, Is::Works)]);
    desk.lives(30);
    desk.says(&[(11, Is::Done), (12, Is::Works), (21, Is::Done)]);
    desk.lives(10);
    let counted = desk.counted();
    assert_eq!(minutes(of(&counted, 11)), (30, 0, 1));
    assert_eq!(minutes(of(&counted, 12)), (40, 0, 0));
    assert!(of(&counted, 12).under_way);
    assert_eq!(counted.projects, [(1, 40 * MINUTE), (2, 30 * MINUTE)].into());
}

#[test]
fn a_turn_over_midnight() {
    let desk = Desk::at(23);
    desk.says(&[(11, Is::Works), (12, Is::Done)]);
    desk.lives(59);
    desk.jumps(MINUTE + MINUTE / 2);
    desk.recorder.tick();
    desk.lives(29);
    desk.says(&[(11, Is::Done), (12, Is::Done)]);
    let (before, after) = (desk.yesterday(), desk.counted());
    assert_eq!(minutes(of(&before, 11)), (60, 0, 0));
    assert!(of(&before, 11).under_way);
    let of_today = of(&after, 11);
    assert_eq!((of_today.works, of_today.turns), (29 * MINUTE + MINUTE / 2, 1));
    // One that was over by midnight did nothing today.
    assert_eq!(after.sessions.len(), 1);
    assert_eq!(after.from, Some(desk.wall.begins(desk.recorder.today())));
}

#[test]
fn a_turn_that_ends_with_the_first_word_after_midnight() {
    let desk = Desk::at(23);
    desk.says(&[(11, Is::Works)]);
    desk.lives(59);
    desk.jumps(90_000);
    desk.says(&[(11, Is::Done)]);
    assert_eq!(minutes(of(&desk.yesterday(), 11)), (60, 0, 0));
    let counted = desk.counted();
    assert_eq!((of(&counted, 11).works, of(&counted, 11).turns), (30_000, 1));
}

#[test]
fn a_midnight_that_nobody_saw() {
    let desk = Desk::at(22);
    desk.says(&[(11, Is::Works)]);
    desk.lives(10);
    desk.jumps(9 * HOUR);
    desk.recorder.tick();
    desk.lives(5);
    desk.says(&[(11, Is::Done)]);
    assert_eq!(minutes(of(&desk.yesterday(), 11)), (10, 0, 0));
    assert_eq!(minutes(of(&desk.counted(), 11)), (5, 0, 1));
}

#[test]
fn a_start_after_an_end() {
    let mut desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(10);
    desk.recorder.close();
    // Nothing is heard after it.
    desk.says(&[(11, Is::Done)]);
    desk.jumps(55 * MINUTE);
    desk.begins_again();
    desk.says(&[(11, Is::Works)]);
    desk.lives(5);
    desk.says(&[(11, Is::Done)]);
    let counted = desk.counted();
    assert_eq!(minutes(of(&counted, 11)), (15, 0, 2));
    assert_eq!(of(&counted, 11).broken, 1);
    assert_eq!(whys(&counted), [(GapWhy::Closed, 55)]);
}

#[test]
fn a_sudden_end() {
    let mut desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(10);
    desk.jumps(3 * HOUR);
    desk.begins_again();
    let counted = desk.counted();
    assert_eq!(minutes(of(&counted, 11)), (10, 0, 1));
    assert_eq!(whys(&counted), [(GapWhy::Unseen, 180)]);
    // Also when it is soon there again.
    desk.says(&[(11, Is::Works)]);
    desk.lives(1);
    desk.jumps(MINUTE);
    desk.begins_again();
    assert_eq!(minutes(of(&desk.counted(), 11)), (11, 0, 2));
}

#[test]
fn a_sleep_of_the_computer() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(10);
    desk.jumps(2 * HOUR);
    desk.recorder.tick();
    desk.lives(10);
    desk.says(&[(11, Is::Done)]);
    let counted = desk.counted();
    assert_eq!(minutes(of(&counted, 11)), (20, 0, 1));
    assert_eq!(whys(&counted), [(GapWhy::Unseen, 120)]);
}

#[test]
fn hours_with_nothing_to_tell_are_no_gap() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(1);
    desk.says(&[(11, Is::Done)]);
    desk.lives(300);
    desk.says(&[(11, Is::Works)]);
    desk.lives(1);
    let counted = desk.counted();
    assert_eq!(minutes(of(&counted, 11)), (2, 0, 1));
    assert!(counted.gaps.is_empty());
}

#[test]
fn a_clock_that_is_set_back() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(10);
    desk.jumps(-HOUR);
    desk.recorder.tick();
    desk.lives(5);
    let counted = desk.counted();
    assert_eq!(minutes(of(&counted, 11)), (15, 0, 0));
    assert!(counted.gaps.is_empty() && counted.from < counted.to);
    // Behind midnight and forth again.
    desk.jumps(-24 * HOUR);
    desk.recorder.tick();
    desk.lives(5);
    assert_eq!(minutes(of(&desk.counted(), 11)), (5, 0, 0));
    desk.jumps(24 * HOUR);
    desk.recorder.tick();
    desk.lives(5);
    assert_eq!(of(&desk.counted(), 11).works / MINUTE, 20);
}

/// The last Sunday of March has 23 hours and that of October 25.
#[test]
fn both_changes_of_the_hour() {
    for (date, hours) in [("2026-03-29", 23), ("2026-10-25", 25)] {
        let hour = 3_600_000;
        let (summer, winter) = (1_774_746_000_000, 1_792_890_000_000);
        assert_eq!((summer % hour, winter % hour), (0, 0));
        let wall = Wall { now: AtomicI64::new(0), summer, winter };
        let desk = Desk::on(wall, date, 0);
        assert_eq!(desk.recorder.today(), day(date));
        desk.says(&[(11, Is::Works)]);
        desk.lives(hours * 60 + 10);
        assert_eq!(desk.recorder.today(), day(date).plus(1));
        assert_eq!(minutes(of(&desk.yesterday(), 11)), (hours * 60, 0, 0));
        assert_eq!(minutes(of(&desk.counted(), 11)), (10, 0, 0));
    }
}

#[test]
fn the_switch_holds_at_once() {
    let mut desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(10);
    desk.recorder.switch(false).unwrap();
    let file = desk.days().join("2026-03-10.jsonl");
    let written = fs::read(&file).unwrap();
    desk.lives(30);
    desk.says(&[(11, Is::Done), (12, Is::Works)]);
    desk.begins_again();
    assert!(!desk.recorder.is_on());
    desk.says(&[(12, Is::Works)]);
    desk.lives(30);
    assert_eq!(fs::read(&file).unwrap(), written);
    desk.recorder.switch(true).unwrap();
    desk.lives(5);
    let counted = desk.counted();
    assert_eq!(minutes(of(&counted, 11)), (10, 0, 0));
    assert_eq!(minutes(of(&counted, 12)), (5, 0, 0));
    assert_eq!(whys(&counted), [(GapWhy::Off, 60)]);
}

#[test]
fn what_is_erased_is_gone() {
    let desk = Desk::at(23);
    desk.says(&[(11, Is::Works), (12, Is::Done)]);
    desk.lives(90);
    fs::write(desk.days().join("мои бележки.txt"), "не е наше").unwrap();
    assert_eq!(desk.recorder.days().unwrap(), [day("2026-03-10"), day("2026-03-11")]);
    desk.recorder.erase().unwrap();
    assert_eq!(desk.recorder.days().unwrap(), []);
    let left: Vec<_> = fs::read_dir(desk.days()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, ["мои бележки.txt"]);
    // What is under way is there from here on.
    desk.lives(5);
    desk.says(&[(11, Is::Done), (12, Is::Done)]);
    assert_eq!(minutes(of(&desk.counted(), 11)), (4, 0, 1));
    // With the record off nothing comes back.
    desk.recorder.switch(false).unwrap();
    desk.recorder.erase().unwrap();
    desk.says(&[(11, Is::Works)]);
    desk.lives(5);
    assert_eq!(desk.recorder.days().unwrap(), []);
    assert_eq!(desk.counted(), Counted::default());
}

#[test]
fn a_damaged_line_takes_only_itself() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(3);
    let file = desk.days().join("2026-03-10.jsonl");
    // A sudden end in the middle of a line, and a word of a later version.
    let mut text = fs::read_to_string(&file).unwrap();
    text += "{\"t\":1,\"s\":11,\"p\":1,\"is\":\"sings\"}\n{\"t\":17730";
    fs::write(&file, text).unwrap();
    desk.lives(3);
    desk.says(&[(11, Is::Done)]);
    let counted = desk.counted();
    assert!(counted.damaged);
    assert_eq!(minutes(of(&counted, 11)), (6, 0, 1));
}

#[test]
fn the_fifteenth_day() {
    let desk = Desk::at(9);
    for _ in 0..DAYS + 3 {
        desk.says(&[(11, Is::Works)]);
        desk.lives(1);
        desk.says(&[(11, Is::Done)]);
        desk.jumps(24 * HOUR - MINUTE);
    }
    desk.says(&[(11, Is::Works)]);
    let (days, today) = (desk.recorder.days().unwrap(), desk.recorder.today());
    assert_eq!(days.len() as i64, DAYS);
    assert_eq!((days[0], days[days.len() - 1]), (today.plus(1 - DAYS), today));
}

/// The whole of what is written: hours, numbers and states.
#[test]
fn the_record_as_it_lies() {
    let desk = Desk::at(9);
    desk.says(&[(11, Is::Works)]);
    desk.lives(1);
    desk.recorder.close();
    let text = fs::read_to_string(desk.days().join("2026-03-10.jsonl")).unwrap();
    let at = desk.wall.begins(day("2026-03-10")) + 9 * HOUR;
    let expected = format!(
        "{{\"t\":{at},\"w\":\"start\"}}\n{{\"t\":{at},\"s\":11,\"p\":1,\"is\":\"works\"}}\n\
         {{\"t\":{0},\"w\":\"alive\"}}\n{{\"t\":{0},\"w\":\"end\"}}\n",
        at + MINUTE
    );
    assert_eq!(text, expected);
}

#[test]
fn a_folder_that_cannot_be_written() {
    let desk = Desk::at(9);
    fs::remove_dir_all(desk.days()).unwrap();
    fs::write(desk.days(), "тук има файл").unwrap();
    desk.says(&[(11, Is::Works)]);
    assert!(desk.recorder.trouble().is_some());
    fs::remove_file(desk.days()).unwrap();
    desk.lives(1);
    assert_eq!(desk.recorder.trouble(), None);
}

// ---- The turns that ended in some hours ----

fn ends(desk: &Desk, from: Time) -> (Vec<(i64, Is)>, bool) {
    let ends = desk.recorder.ends(&(from..desk.wall.now() + 1)).unwrap();
    (ends.turns.iter().map(|one| (one.session, one.how)).collect(), ends.whole)
}

fn turn(desk: &Desk, session: i64, end: Is) {
    desk.says(&[(session, Is::Works)]);
    desk.lives(1);
    desk.says(&[(session, end)]);
    desk.lives(1);
}

#[test]
fn the_turns_that_ended_since_an_hour_also_over_midnight() {
    let desk = Desk::at(22);
    turn(&desk, 11, Is::Done);
    // Under way when he leaves, and at midnight.
    desk.says(&[(11, Is::Works)]);
    desk.lives(30);
    let left = desk.wall.now();
    desk.lives(120);
    desk.says(&[(11, Is::Failed)]);
    desk.lives(1);
    turn(&desk, 21, Is::Done);
    turn(&desk, 21, Is::Stopped);
    let all = vec![(11, Is::Failed), (21, Is::Done), (21, Is::Stopped)];
    assert_eq!(ends(&desk, left), (all, true));
    assert_eq!(ends(&desk, desk.wall.now()), (vec![], true));
}

#[test]
fn an_end_of_the_window_is_told_from_a_sudden_one() {
    let mut desk = Desk::at(9);
    let left = desk.wall.now();
    desk.says(&[(11, Is::Works)]);
    desk.lives(1);
    desk.recorder.close();
    desk.begins_again();
    desk.says(&[(12, Is::Works)]);
    desk.lives(1);
    desk.jumps(HOUR);
    desk.begins_again();
    assert_eq!(ends(&desk, left), (vec![(11, Is::Closed), (12, Is::Broken)], true));
}

#[test]
fn hours_without_a_record_are_not_whole() {
    let desk = Desk::at(9);
    desk.lives(1);
    let left = desk.wall.now();
    turn(&desk, 11, Is::Done);
    assert_eq!(ends(&desk, left), (vec![(11, Is::Done)], true));
    desk.recorder.switch(false).unwrap();
    // Two days with no file at all.
    desk.jumps(48 * HOUR);
    let later = desk.wall.now();
    desk.lives(1);
    assert_eq!(ends(&desk, later), (vec![], false));
    desk.recorder.switch(true).unwrap();
    turn(&desk, 11, Is::Done);
    assert_eq!(ends(&desk, later), (vec![(11, Is::Done)], false));
    assert!(ends(&desk, desk.wall.now()).1);
    // Longer ago than is kept.
    assert!(!ends(&desk, desk.wall.now() - 20 * 24 * HOUR).1);
}
