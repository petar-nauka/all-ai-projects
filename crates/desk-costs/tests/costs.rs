//! Whole days of made-up conversations, with a made-up calendar.

use desk_costs::{Costs, DAYS, FILE, File, Otherwise, Says, Sum, Task, Total, Trouble, Who};
use desk_day::{Counted, Date, count};
use std::fs;
use std::path::Path;

fn day(n: i64) -> Date {
    Date::new(2027, 1, 1).unwrap().plus(n)
}

fn who(session: i64, project: i64) -> Who {
    Who {
        session,
        project,
        account: Some("claude-work".into()),
        program: "claude".into(),
        platform: Some("claude".into()),
    }
}

fn claude(sent: u64, answered: u64, cached: u64) -> Sum {
    Sum { sent: Some(sent), answered: Some(answered), cached: Some(cached), ..Sum::default() }
}

fn paid(whole: u64, answered: u64, cost: u64) -> Sum {
    Sum { whole: Some(whole), answered: Some(answered), cost: Some(cost), ..Sum::default() }
}

fn totals(all: &[(&str, Sum)], otherwise: Otherwise) -> Says {
    let total = |(model, sum): &(&str, Sum)| Total {
        counter: (*model).into(),
        model: (*model).into(),
        sum: *sum,
    };
    let all = all.iter().map(total).collect();
    Says { conversation: "one".into(), new: true, before: false, all, otherwise }
}

/// One counter for all models, as OpenCode has it.
fn of_all(model: &str, sum: Sum) -> Says {
    let all = vec![Total { counter: String::new(), model: model.into(), sum }];
    let otherwise = Otherwise::Undated;
    Says { conversation: "one".into(), new: true, before: false, all, otherwise }
}

/// The same from one that was there before this start of the program.
fn returned(says: Says) -> Says {
    Says { new: false, ..says }
}

/// The same of another conversation in the session.
fn of(conversation: &str, says: Says) -> Says {
    Says { conversation: conversation.into(), ..says }
}

fn nothing() -> Otherwise {
    Otherwise::Now(vec![])
}

struct Place {
    folder: tempfile::TempDir,
}

impl Place {
    fn new() -> Self {
        Self { folder: tempfile::tempdir().unwrap() }
    }
    fn path(&self) -> &Path {
        self.folder.path()
    }
    /// As the next start of the program finds it.
    fn open(&self, n: i64) -> Costs {
        Costs::open(self.path(), day(n))
    }
    fn text(&self) -> String {
        fs::read_to_string(self.path().join(FILE)).unwrap()
    }
}

/// By day, session and model.
fn spent(file: &File) -> Vec<(Date, i64, String, Sum)> {
    let of = |(date, day): (&Date, &desk_costs::Day)| {
        let date = *date;
        day.spent.iter().map(move |one| (date, one.s, one.m.clone(), one.sum)).collect::<Vec<_>>()
    };
    file.days.iter().flat_map(of).collect()
}

#[test]
fn of_a_running_total_only_what_is_new_is_counted_on_its_day() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(41, 7);
    costs.says(&me, day(0), totals(&[("opus", claude(10, 20, 300))], nothing()));
    costs.says(&me, day(0), totals(&[("opus", claude(15, 21, 900))], nothing()));
    // The program is started anew in between, and a second model comes.
    let costs = place.open(1);
    let all = [("opus", claude(16, 22, 1000)), ("haiku", claude(1, 2, 3))];
    costs.says(&me, day(1), totals(&all, nothing()));
    costs.says(&me, day(1), totals(&all, nothing()));
    let (file, trouble) = costs.seen();
    assert_eq!(trouble, None);
    assert_eq!(
        spent(&file),
        [
            (day(0), 41, "opus".into(), claude(15, 21, 900)),
            (day(1), 41, "opus".into(), claude(1, 1, 100)),
            (day(1), 41, "haiku".into(), claude(1, 2, 3)),
        ]
    );
    assert!(file.days[&day(0)].spent.iter().all(|one| !one.least));
}

#[test]
fn a_new_conversation_is_counted_from_nothing_also_when_it_is_larger() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(44, 7);
    costs.says(&me, day(0), of_all("glm", paid(100, 10, 5)));
    costs.says(&me, day(0), of("two", of_all("glm", paid(150, 20, 6))));
    assert_eq!(spent(&costs.seen().0), [(day(0), 44, "glm".into(), paid(250, 30, 11))]);
}

#[test]
fn one_that_he_goes_back_to_is_counted_from_where_it_was() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(41, 7);
    costs.says(&me, day(0), of_all("glm", paid(100, 10, 5)));
    costs.says(&me, day(0), of("two", of_all("glm", paid(500, 50, 50))));
    // It is smaller than the one in between, and that is no new beginning.
    costs.says(&me, day(1), returned(of_all("glm", paid(101, 11, 6))));
    costs.says(&me, day(1), returned(of("two", of_all("glm", paid(502, 50, 50)))));
    let all: Vec<_> = spent(&costs.seen().0).into_iter().map(|one| one.3).collect();
    assert_eq!(all, [paid(600, 60, 55), paid(3, 1, 1)]);
}

#[test]
fn an_older_copy_of_a_conversation_is_no_new_beginning() {
    for older in [90, 0] {
        let place = Place::new();
        let costs = place.open(0);
        let me = who(44, 7);
        costs.says(&me, day(0), of_all("glm", paid(100, 10, 10)));
        let copy = returned(of_all("glm", paid(older, 9, 9)));
        costs.says(&me, day(1), Says { before: true, ..copy });
        costs.says(&me, day(1), returned(of_all("glm", paid(older + 5, 9, 9))));
        let all: Vec<_> = spent(&costs.seen().0).into_iter().map(|one| one.3).collect();
        assert_eq!(all, [paid(100, 10, 10), paid(5, 0, 0)], "{older}");
    }
}

#[test]
fn a_price_that_goes_away_and_comes_back_is_counted_from_where_it_was() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(44, 7);
    let with = |whole, cost, most| Sum { cost, most, ..paid(whole, 1, 0) };
    for (n, sum) in [with(10, Some(10), Some(4)), with(20, None, None), with(30, Some(12), Some(5))]
        .into_iter()
        .enumerate()
    {
        costs.says(&me, day(n as i64), of_all("glm", sum));
    }
    let all: Vec<_> = spent(&costs.seen().0).into_iter().map(|one| one.3).collect();
    assert_eq!(all.iter().map(|one| one.cost).collect::<Vec<_>>(), [Some(10), None, Some(2)]);
    assert_eq!(all.iter().map(|one| one.most).collect::<Vec<_>>(), [Some(4), None, Some(1)]);
}

#[test]
fn a_total_that_is_lower_than_before_is_a_new_beginning() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(41, 7);
    let all = [("opus", claude(100, 20, 0)), ("haiku", claude(5, 5, 0))];
    costs.says(&me, day(0), totals(&all, nothing()));
    // Of the second one more has come than before, and it is counted whole too.
    let all = [("opus", claude(3, 2, 0)), ("haiku", claude(7, 7, 0))];
    costs.says(&me, day(0), totals(&all, nothing()));
    let all = spent(&costs.seen().0);
    assert_eq!((all[0].3, all[1].3), (claude(103, 22, 0), claude(12, 12, 0)));
}

#[test]
fn what_was_spent_before_the_record_has_no_day() {
    let place = Place::new();
    let costs = place.open(3);
    let me = who(44, 7);
    costs.says(&me, day(3), returned(of_all("glm", paid(90, 3, 42))));
    costs.says(&me, day(3), of_all("glm", paid(100, 4, 50)));
    let (file, _) = costs.seen();
    assert_eq!(file.undated.len(), 1);
    assert_eq!(file.undated[0].sum, paid(90, 3, 42));
    assert_eq!(spent(&file), [(day(3), 44, "glm".into(), paid(10, 1, 8))]);
    assert_eq!(file.since.tokens, day(3));
}

#[test]
fn where_the_earlier_part_is_not_known_only_the_turn_counts_and_says_that_there_was_more() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(41, 7);
    let turn = Otherwise::Now(vec![("opus".into(), claude(2, 3, 4))]);
    let first = totals(&[("opus", claude(1000, 900, 9000))], turn.clone());
    costs.says(&me, day(0), returned(first));
    // From now on the total is known, and what would have been counted without it is not.
    costs.says(&me, day(0), totals(&[("opus", claude(1001, 900, 9000))], turn));
    let (file, _) = costs.seen();
    assert_eq!(spent(&file), [(day(0), 41, "opus".into(), claude(3, 3, 4))]);
    assert!(file.days[&day(0)].spent[0].least);
    assert!(file.undated.is_empty());
}

#[test]
fn what_had_no_price_stands_apart_and_is_no_0() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(44, 7);
    costs.says(&me, day(0), of_all("glm", Sum { cost: None, ..paid(10, 1, 0) }));
    costs.says(&me, day(0), of_all("glm", paid(30, 2, 7)));
    let (file, _) = costs.seen();
    let all: Vec<_> = spent(&file).into_iter().map(|one| one.3).collect();
    assert_eq!(all, [Sum { cost: None, ..paid(10, 1, 0) }, paid(20, 1, 7)]);
    assert_eq!(place.text().matches(r#""cost""#).count(), 2, "{}", place.text());
}

fn task(number: u64, project: i64, sum: Option<Sum>) -> Task {
    Task {
        number,
        day: day(0),
        who: Who { program: "helper".into(), account: None, ..who(41, project) },
        model: "glm".into(),
        sum,
        worst: Sum { unknown: Some(1), most: Some(99), ..Sum::default() },
        is_cut: false,
    }
}

#[test]
fn each_task_of_a_helper_is_counted_once_also_when_its_end_comes_later() {
    let place = Place::new();
    let costs = place.open(0);
    let one = paid(5, 6, 7);
    costs.helped(&[task(11, 7, Some(one)), task(12, 7, None), task(13, 7, None)], day(0));
    costs.helped(&[task(11, 7, Some(one)), task(12, 7, Some(one)), task(13, 7, None)], day(0));
    let costs = place.open(0);
    let all = [
        task(11, 7, Some(one)),
        task(12, 7, Some(one)),
        Task { is_cut: true, ..task(13, 7, None) },
    ];
    costs.helped(&all, day(0));
    costs.helped(&all, day(0));
    costs.helped(&[], day(0));
    costs.helped(&all, day(0));
    // The clock was put back: a later one has a lower number.
    costs.helped(&[task(4, 7, Some(one))], day(0));
    let (file, _) = costs.seen();
    let sum = Sum { unknown: Some(1), most: Some(99), ..paid(15, 18, 21) };
    // What no count came for has no price and stands apart.
    let parts: Vec<_> = spent(&file).into_iter().map(|one| one.3).collect();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0], paid(15, 18, 21));
    assert_eq!((parts[1].unknown, parts[1].most), (sum.unknown, sum.most));
    assert_eq!(file.helpers, [4].into(), "only those that its own file still has");
}

/// Two sessions of one project, in two accounts, and half of the time at once.
fn two_at_once() -> Counted {
    let minute = 60_000;
    let line =
        |t: i64, s: i64, is: &str| format!(r#"{{"t":{},"s":{s},"p":7,"is":"{is}"}}"#, t * minute);
    let alive = |t: i64| format!(r#"{{"t":{},"w":"alive"}}"#, t * minute);
    let lines = [
        line(1, 1, "works"),
        alive(2),
        line(3, 2, "works"),
        line(3, 3, "works"),
        alive(4),
        line(5, 1, "done"),
        alive(6),
        line(7, 2, "done"),
        line(7, 3, "done"),
    ];
    count(&lines.join("\n"))
}

#[test]
fn two_at_once_count_once_for_the_project_and_for_each_account() {
    let place = Place::new();
    let costs = place.open(2);
    let account = |session: i64| {
        let name = if session == 1 { "claude-work" } else { "codex-work" };
        (session != 9).then(|| (name.into(), "claude".into()))
    };
    let days = [(day(1), two_at_once()), (day(2), Counted::default())];
    costs.hours(&days, day(2), account);
    costs.hours(&days, day(2), account);
    let (file, _) = costs.seen();
    let one = &file.days[&day(1)];
    let minute = 60_000;
    assert_eq!(one.projects[&7], 6 * minute);
    assert_eq!(one.accounts[&7]["claude-work"], 4 * minute);
    assert_eq!(one.accounts[&7]["codex-work"], 4 * minute, "two of one account side by side");
    assert_eq!(one.sessions.iter().map(|one| one.works).sum::<i64>(), 12 * minute);
    assert!(!file.days.contains_key(&day(2)), "a day with nothing takes no place");
    assert_eq!((file.since.hours, file.counted), (Some(day(1)), Some(day(1))));
    // Later a session is gone: it keeps the account that it had.
    costs.hours(&days, day(2), |session| if session == 1 { None } else { account(session) });
    assert_eq!(costs.seen().0.days[&day(1)], *one);
}

#[test]
fn so_many_days_are_kept_and_what_is_removed_does_not_come_back() {
    let place = Place::new();
    let costs = place.open(0);
    let (here, other) = (who(41, 7), who(51, 8));
    for one in [&here, &other] {
        costs.says(one, day(0), totals(&[("opus", claude(5, 5, 5))], nothing()));
    }
    costs.hours(&[(day(1), two_at_once())], day(1), |_| None);
    costs.hours(&[], day(DAYS - 1), |_| None);
    assert_eq!(costs.seen().0.days.len(), 2);
    costs.hours(&[], day(DAYS), |_| None);
    assert_eq!(costs.seen().0.days.keys().copied().collect::<Vec<_>>(), [day(1)]);

    costs.says(&other, day(DAYS), totals(&[("opus", claude(6, 5, 5))], nothing()));
    costs.only_sessions(&[41].into());
    let (file, _) = costs.seen();
    assert_eq!(file.last.keys().collect::<Vec<_>>(), [&41]);
    assert_eq!(spent(&file), [(day(DAYS), 51, "opus".into(), claude(1, 0, 0))], "its cost stays");
    costs.forget_project(7);
    costs.forget_project(8);
    costs.says(&here, day(DAYS), totals(&[("opus", claude(9, 9, 9))], nothing()));
    costs.helped(&[task(1, 7, Some(paid(1, 1, 1)))], day(0));
    costs.hours(&[(day(1), two_at_once())], day(DAYS), |_| None);
    let (file, _) = costs.seen();
    assert!(file.days.is_empty(), "{file:?}");
}

#[test]
fn hours_and_money_are_erased_apart_and_nothing_old_comes_again() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(41, 7);
    costs.says(&me, day(0), totals(&[("opus", claude(5, 5, 5))], nothing()));
    costs.hours(&[(day(0), two_at_once())], day(0), |_| None);
    costs.erase_hours().unwrap();
    let (file, _) = costs.seen();
    assert!(file.days[&day(0)].projects.is_empty() && !file.days[&day(0)].spent.is_empty());
    costs.erase_spent(day(2)).unwrap();
    assert!(costs.seen().0.days.is_empty());

    costs.count_spent(false, day(2)).unwrap();
    costs.says(&me, day(2), totals(&[("opus", claude(50, 50, 50))], nothing()));
    assert!(costs.seen().0.days.is_empty());
    costs.count_spent(true, day(3)).unwrap();
    costs.says(&me, day(3), totals(&[("opus", claude(51, 50, 50))], nothing()));
    let (file, _) = costs.seen();
    assert_eq!(spent(&file), [(day(3), 41, "opus".into(), claude(1, 0, 0))]);
    assert_eq!(file.since.tokens, day(3));
}

#[test]
fn a_damaged_file_is_put_aside_and_a_later_form_is_left_alone() {
    let place = Place::new();
    let path = place.path().join(FILE);
    let me = who(41, 7);
    for (n, text) in ["{", r#"{"form":1,"days":5}"#].iter().enumerate() {
        fs::write(&path, text).unwrap();
        let costs = place.open(0);
        assert_eq!(costs.seen().1, Some(Trouble::Damaged));
        let aside = path.with_extension(format!("damaged-{}.json", n + 1));
        assert_eq!(fs::read_to_string(aside).unwrap(), *text);
        costs.says(&me, day(0), totals(&[], nothing()));
        assert_eq!(costs.seen().1, Some(Trouble::Damaged), "it is still said");
        assert!(place.text().contains(r#""form":1"#));
    }
    let later = r#"{"form":2,"other":true}"#;
    fs::write(&path, later).unwrap();
    let costs = place.open(0);
    costs.says(&me, day(0), totals(&[], nothing()));
    costs.hours(&[(day(0), two_at_once())], day(0), |_| None);
    costs.erase_spent(day(0)).unwrap_err();
    assert_eq!((costs.seen().1, place.text()), (Some(Trouble::Newer), later.into()));
}

#[test]
fn when_it_cannot_be_written_it_is_said_and_written_with_the_next_word() {
    let place = Place::new();
    let costs = place.open(0);
    let me = who(41, 7);
    // A folder in the place of the new file.
    let new = place.path().join(FILE).with_extension("new");
    fs::create_dir(&new).unwrap();
    costs.says(&me, day(0), totals(&[], nothing()));
    assert!(matches!(costs.seen().1, Some(Trouble::NotWritten(_))));
    fs::remove_dir(&new).unwrap();
    costs.says(&me, day(0), totals(&[("opus", claude(5, 5, 5))], nothing()));
    assert_eq!(costs.seen().1, None);
    assert_eq!(spent(&place.open(0).seen().0), [(day(0), 41, "opus".into(), claude(5, 5, 5))]);
}
