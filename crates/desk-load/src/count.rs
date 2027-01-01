//! Whose is each process, and the sums. No question to Windows is here.

use crate::win::{self, Process};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, SystemTime};

/// Windows gives it to each console program without a window. Nobody has started it.
const CONSOLE: &str = "conhost.exe";
/// The keeper of terminals of OpenCode. Seen on 2.6.7: it comes with the first command, a second command
/// starts no other, and it stays until OpenCode ends. No work left it; what runs below it was left.
const KEEPER: &str = "opencode-pty.exe";
/// Claude Code starts itself again for a moment, to search through files among other things. Only one
/// that has stayed for so long is told apart. In 100 nanoseconds.
pub const STAYS: u64 = 10 * 10_000_000;

/// The hour of Windows at the question, and how long a second program must have stayed to be told
/// apart. Both in 100 nanoseconds.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    pub now: u64,
    pub stays: u64,
}

/// What was in a group before its work.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Before {
    /// It has not worked yet.
    #[default]
    NoWork,
    /// It has worked, and Windows did not say who was there then.
    NotKnown,
    /// Who was there when its first work began, and when that was: the program and what it starts
    /// for itself.
    Known(Vec<u32>, SystemTime),
}

/// Which client a process is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Is {
    Client(Client),
    Other,
    /// Windows did not give its file: it has ended, or it may not be asked.
    NotKnown,
}

/// The programs of one place at the moment of asking.
#[derive(Debug, Clone, Default)]
pub struct Group {
    /// Another one for each start, also in the same place.
    pub run: u64,
    pub place: String,
    /// The program that was started. It may have ended.
    pub first: u32,
    pub members: Vec<u32>,
    /// The processor time of all that was ever in the group, also of what has ended.
    pub used: Duration,
    pub before_work: Before,
}

/// The two programs that a session can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Client {
    ClaudeCode,
    Codex,
}

/// Bytes, and a share of the whole computer from 0 to 1. `None`: not known yet.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Row {
    pub place: String,
    pub memory: u64,
    /// What was asked for and nobody else can use. A program at rest holds less of it in RAM.
    pub asked: u64,
    pub part: Option<f64>,
    /// What the first program has started and what still runs, by the name of the file.
    pub started: Vec<Program>,
    /// Those of them that were not there when the first work of the session began. `None`: something
    /// more runs, and it is not known whether it was there.
    pub left: Option<Vec<Program>>,
    /// Of a row in `seconds`: which program it is.
    pub client: Option<Client>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Program {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Computer {
    pub memory: u64,
    pub whole: u64,
    pub part: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Load {
    pub computer: Computer,
    /// One for each place, in the order in which they were given.
    pub places: Vec<Row>,
    /// A second program of the same kind that stays in the group of a place, with all that it
    /// started. It can be the one that runs the background sessions of a whole account, so nobody can
    /// say whose it is.
    pub seconds: Vec<Row>,
    /// The window itself and all that it started for itself.
    pub rest: Row,
}

/// What the next reading is compared with.
#[derive(Debug, Default)]
pub struct Last {
    computer: win::Computer,
    groups: HashMap<u64, u64>,
    processes: HashMap<(u32, u64), u64>,
}

/// By its name, and by its file where that is given: Claude Code that updates itself stands in a
/// folder of its versions, under the name of one.
pub fn client(name: &str, file: Option<&Path>) -> Option<Client> {
    let inside =
        |file: &Path| file.to_string_lossy().to_ascii_lowercase().contains(r"\claude\versions\");
    let stem = Path::new(name).file_stem()?.to_string_lossy().to_ascii_lowercase();
    match stem.as_str() {
        "claude" => Some(Client::ClaudeCode),
        "codex" => Some(Client::Codex),
        _ => file.is_some_and(inside).then_some(Client::ClaudeCode),
    }
}

pub fn count(
    own: u32,
    groups: &[Group],
    computer: win::Computer,
    all: &[Process],
    clock: Clock,
    client: &mut dyn FnMut(&Process) -> Is,
    before: Option<&Last>,
) -> (Load, Last) {
    let by_id: HashMap<u32, &Process> = all.iter().map(|p| (p.id, p)).collect();
    // The number of one that has ended can be given to another: a parent is older than its child.
    let parent = |p: &Process| {
        by_id.get(&p.parent).copied().filter(|other| other.id != p.id && other.began <= p.began)
    };
    let whole = before.map(|b| computer.all.saturating_sub(b.computer.all)).filter(|w| *w > 0);
    let part = |used: u64| whole.map(|w| (used as f64 / w as f64).min(1.0));
    // One that is new since then has used all that it has used since then.
    let since = |p: &Process| {
        let then = before.and_then(|b| b.processes.get(&(p.id, p.began))).copied();
        p.used.saturating_sub(then.unwrap_or(0))
    };

    let mut now = Last { computer, ..Last::default() };
    let mut load = Load {
        computer: Computer {
            memory: computer.memory,
            whole: computer.whole,
            part: part(before.map_or(0, |b| computer.used.saturating_sub(b.computer.used))),
        },
        ..Load::default()
    };
    let mut taken: HashSet<u32> = HashSet::new();
    for group in groups {
        // Once, whatever Windows says of a group inside another.
        let here: Vec<&Process> = group
            .members
            .iter()
            .filter(|id| taken.insert(**id))
            .filter_map(|id| by_id.get(id).copied())
            .collect();
        let ids: HashSet<u32> = here.iter().map(|p| p.id).collect();
        let mut clients: HashMap<u32, Client> = HashMap::new();
        // One of which nobody says what it is can be a second client.
        let mut are_known = true;
        for p in &here {
            match client(p) {
                Is::Client(one) => drop(clients.insert(p.id, one)),
                Is::Other => {}
                Is::NotKnown => are_known &= p.id == group.first,
            }
        }
        let above = |p: &Process| parent(p).filter(|other| ids.contains(&other.id));
        // Below another one of its kind, or left alone by the one that started it.
        let is_second = |p: &Process| {
            let stays = clock.now.saturating_sub(p.began) >= clock.stays;
            let Some(own) = clients.get(&p.id).filter(|_| stays && p.id != group.first) else {
                return false;
            };
            let mut up = above(p);
            if up.is_none() {
                // Without a first program the group is of one command.
                return group.first != 0;
            }
            while let Some(other) = up {
                if clients.get(&other.id) == Some(own) {
                    return true;
                }
                up = above(other);
            }
            false
        };
        let seconds: HashSet<u32> = here.iter().filter(|p| is_second(p)).map(|p| p.id).collect();
        let below = |p: &Process| {
            let mut at = Some(p);
            while let Some(one) = at {
                if seconds.contains(&one.id) {
                    return true;
                }
                at = above(one);
            }
            false
        };
        let (apart, its): (Vec<&Process>, Vec<&Process>) = here.iter().partition(|p| below(p));

        let used = (group.used.as_nanos() / 100) as u64;
        now.groups.insert(group.run, used);
        let then = before.and_then(|b| b.groups.get(&group.run)).copied().unwrap_or(0);
        let apart_used: u64 = apart.iter().map(|p| since(p)).sum();
        let its_used = used.saturating_sub(then).saturating_sub(apart_used);
        // The number of one that has ended can be given to another, which began later.
        let left = |of: &[&Process], first: u32| {
            let is_own = |p: &Process| p.name.eq_ignore_ascii_case(KEEPER);
            let more = || of.iter().filter(|p| p.id != first && !is_own(p));
            match &group.before_work {
                _ if !are_known => None,
                Before::NoWork => Some(vec![]),
                Before::NotKnown => programs(more()).is_empty().then(Vec::new),
                Before::Known(ids, at) => Some(programs(
                    more().filter(|p| !ids.contains(&p.id) || p.began > since_1601(*at)),
                )),
            }
        };
        let row = |of: &[&Process], used: u64, first: u32| Row {
            place: group.place.clone(),
            memory: of.iter().map(|p| p.memory).sum(),
            asked: of.iter().map(|p| p.asked).sum(),
            part: part(used),
            started: programs(of.iter().filter(|p| p.id != first)),
            left: left(of, first),
            client: None,
        };
        join(&mut load.places, row(&its, its_used, group.first));
        if !apart.is_empty() {
            // With the names of all: which one is the first of them is not known.
            let which = apart.iter().find(|p| seconds.contains(&p.id));
            let client = which.and_then(|p| clients.get(&p.id)).copied();
            join(&mut load.seconds, Row { client, ..row(&apart, apart_used, 0) });
        }
        for p in &apart {
            now.processes.insert((p.id, p.began), p.used);
        }
    }

    // The window and what came from it, without the places. A parent stands before its child in this
    // walk, whatever the order in which Windows gave them.
    let mut rest: Vec<&Process> = by_id.get(&own).into_iter().copied().collect();
    let mut found: HashSet<u32> = rest.iter().map(|p| p.id).collect();
    let mut children: HashMap<u32, Vec<&Process>> = HashMap::new();
    for p in all {
        if let Some(of) = parent(p) {
            children.entry(of.id).or_default().push(p);
        }
    }
    let mut at = 0;
    while let Some(p) = rest.get(at) {
        let more = children.get(&p.id).into_iter().flatten().copied();
        let more: Vec<_> = more.filter(|p| found.insert(p.id)).collect();
        rest.extend(more);
        at += 1;
    }
    rest.retain(|p| !taken.contains(&p.id));
    let used = rest.iter().map(|p| since(p)).sum();
    now.processes.extend(rest.iter().map(|p| ((p.id, p.began), p.used)));
    load.rest = Row {
        place: String::new(),
        memory: rest.iter().map(|p| p.memory).sum(),
        asked: rest.iter().map(|p| p.asked).sum(),
        part: part(used),
        started: programs(rest.iter().filter(|p| p.id != own)),
        left: Some(vec![]),
        ..Row::default()
    };
    (load, now)
}

/// A place that was started again has two runs for a moment.
fn join(rows: &mut Vec<Row>, more: Row) {
    let Some(row) = rows.iter_mut().find(|r| r.place == more.place) else {
        rows.push(more);
        return;
    };
    row.memory += more.memory;
    row.asked += more.asked;
    row.part = row.part.zip(more.part).map(|(a, b)| a + b);
    row.client = row.client.or(more.client);
    let with = |mut list: Vec<Program>, new: Vec<Program>| {
        for one in new {
            match list.iter_mut().find(|p| p.name.eq_ignore_ascii_case(&one.name)) {
                Some(known) => known.count += one.count,
                None => list.push(one),
            }
        }
        list
    };
    row.started = with(std::mem::take(&mut row.started), more.started);
    row.left = row.left.take().zip(more.left).map(|(a, b)| with(a, b));
}

/// As Windows writes the start of a process: in 100 nanoseconds since 1601.
pub fn since_1601(at: SystemTime) -> u64 {
    const TO_1970: u64 = 11_644_473_600 * 10_000_000;
    let since = at.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    TO_1970 + (since.as_nanos() / 100) as u64
}

/// The most frequent first, then by name.
fn programs<'a, 'b: 'a>(of: impl Iterator<Item = &'a &'b Process>) -> Vec<Program> {
    let mut names: BTreeMap<String, Program> = BTreeMap::new();
    for p in of.filter(|p| !p.name.eq_ignore_ascii_case(CONSOLE)) {
        let one = names.entry(p.name.to_lowercase());
        one.or_insert(Program { name: p.name.clone(), count: 0 }).count += 1;
    }
    let mut all: Vec<_> = names.into_values().collect();
    all.sort_by_key(|p| std::cmp::Reverse(p.count));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: u64 = 10_000_000;

    /// `began` in seconds, `memory` in whole numbers: the sums are what is tried here.
    fn one(id: u32, parent: u32, name: &str, began: u64, memory: u64) -> Process {
        let began = began * SECOND;
        Process { id, parent, name: name.into(), began, memory, asked: memory * 2, used: 0 }
    }

    fn group(run: u64, place: &str, first: u32, members: &[u32]) -> Group {
        let members = members.to_vec();
        Group { run, place: place.into(), first, members, ..Group::default() }
    }

    fn at(all: u64, used: u64) -> win::Computer {
        win::Computer { memory: 5000, whole: 9000, all: all * SECOND, used: used * SECOND }
    }

    fn by_name(p: &Process) -> Is {
        client(&p.name, None).map_or(Is::Other, Is::Client)
    }

    /// At this second.
    fn clock(now: u64) -> Clock {
        Clock { now: now * SECOND, stays: STAYS }
    }

    fn asked(groups: &[Group], all: &[Process]) -> Load {
        count(1, groups, at(10, 5), all, clock(400), &mut by_name, None).0
    }

    fn started(row: &Row) -> Vec<(&str, usize)> {
        row.started.iter().map(|p| (p.name.as_str(), p.count)).collect()
    }

    /// The window, two sessions with what they started, and a program of somebody else.
    fn window() -> Vec<Process> {
        vec![
            one(1, 900, "project-desk.exe", 100, 40),
            one(2, 1, "msedgewebview2.exe", 101, 60),
            one(3, 2, "msedgewebview2.exe", 102, 30),
            one(4, 1, "conhost.exe", 103, 5),
            one(10, 1, "claude.exe", 200, 300),
            one(11, 10, "node.exe", 201, 50),
            one(12, 11, "node.exe", 202, 20),
            one(13, 10, "git.exe", 203, 3),
            one(14, 10, "conhost.exe", 204, 2),
            one(20, 1, "codex.exe", 300, 110),
            one(500, 4, "chrome.exe", 50, 999),
            one(501, 900, "chrome.exe", 400, 999),
        ]
    }

    #[test]
    fn each_process_is_counted_once_and_in_its_place() {
        let groups = [
            group(1, "session-7", 10, &[10, 11, 12, 13, 14]),
            // One that was counted already, and one that ended before the question.
            group(2, "session-9", 20, &[20, 12, 77]),
        ];
        let load = asked(&groups, &window());
        let memory: Vec<_> =
            load.places.iter().map(|r| (r.place.as_str(), r.memory, r.asked)).collect();
        assert_eq!(memory, [("session-7", 375, 750), ("session-9", 110, 220)]);
        assert_eq!(started(&load.places[0]), [("node.exe", 2), ("git.exe", 1)]);
        assert!(load.places[1].started.is_empty() && load.seconds.is_empty());
        // The number 4 of an older parent belongs to another program now.
        assert_eq!((load.rest.memory, started(&load.rest)), (135, vec![("msedgewebview2.exe", 2)]));
        assert_eq!((load.computer.memory, load.computer.whole), (5000, 9000));
    }

    #[test]
    fn what_a_session_left_running_stays_in_its_row() {
        // The program has ended, and with it the way up to the window.
        let mut all = window();
        all.retain(|p| p.id != 10);
        let load = asked(&[group(1, "session-7", 10, &[11, 12, 13])], &all);
        assert_eq!((load.places[0].memory, load.places[0].started.len()), (73, 2));
    }

    #[test]
    fn a_share_is_what_was_used_between_two_questions() {
        let mut all = window();
        let mut groups = [group(1, "session-7", 10, &[10, 11, 12, 13, 14])];
        groups[0].used = Duration::from_secs(50);
        all[0].used = 7 * SECOND;
        let (load, first) = count(1, &groups, at(100, 40), &all, clock(400), &mut by_name, None);
        let parts = [load.computer.part, load.places[0].part, load.rest.part];
        assert_eq!(parts, [None; 3], "the first question knows no share");

        // 40 seconds of all processors later. A second session has begun since then.
        groups[0].used = Duration::from_secs(54);
        all[0].used = 8 * SECOND;
        let mut later = group(2, "session-9", 20, &[20]);
        later.used = Duration::from_secs(2);
        let both = [groups[0].clone(), later];
        let (load, _) = count(1, &both, at(140, 60), &all, clock(440), &mut by_name, Some(&first));
        assert_eq!(load.computer.part, Some(0.5));
        assert_eq!(load.places.iter().map(|r| r.part).collect::<Vec<_>>(), [Some(0.1), Some(0.05)]);
        assert_eq!(load.rest.part, Some(0.025));
    }

    #[test]
    fn a_number_that_was_given_to_another_begins_from_nothing() {
        let mut all = window();
        all[1].used = 90 * SECOND;
        let (_, first) = count(1, &[], at(100, 0), &all, clock(400), &mut by_name, None);
        // The same number, begun later, with less than the one before it had.
        all[1] = Process { used: 4 * SECOND, ..one(2, 1, "git.exe", 500, 1) };
        let (load, _) = count(1, &[], at(140, 0), &all, clock(500), &mut by_name, Some(&first));
        assert_eq!(load.rest.part, Some(0.1));
    }

    #[test]
    fn a_second_claude_that_stays_has_a_row_of_its_own() {
        let mut all = window();
        // Below the first, with a session in the background and its server; and one left alone.
        all.push(one(30, 13, "claude.exe", 205, 200));
        all.push(one(31, 30, "claude.exe", 206, 250));
        all.push(one(32, 31, "node.exe", 207, 40));
        all.push(one(33, 888, "2.1.280.exe", 208, 7));
        let members = [10, 11, 12, 13, 14, 30, 31, 32, 33];
        let mut groups = [group(1, "session-7", 10, &members)];
        let mut client = |p: &Process| {
            if p.name == "2.1.280.exe" { Is::Client(Client::ClaudeCode) } else { by_name(p) }
        };
        let (load, first) = count(1, &groups, at(100, 0), &all, clock(400), &mut client, None);
        assert_eq!(load.places[0].memory, 375);
        assert_eq!((load.seconds[0].place.as_str(), load.seconds[0].memory), ("session-7", 497));
        let names = [("claude.exe", 2), ("2.1.280.exe", 1), ("node.exe", 1)];
        assert_eq!(started(&load.seconds[0]), names);
        assert_eq!(load.seconds[0].client, Some(Client::ClaudeCode));

        // The group counts its time too, and it is taken out of the row of the session.
        groups[0].used = Duration::from_secs(12);
        all.iter_mut().find(|p| p.id == 31).unwrap().used = 8 * SECOND;
        let (load, _) = count(1, &groups, at(140, 0), &all, clock(440), &mut client, Some(&first));
        assert_eq!((load.places[0].part, load.seconds[0].part), (Some(0.1), Some(0.2)));
    }

    #[test]
    fn a_second_claude_of_a_moment_and_one_in_a_plain_terminal_are_in_the_row() {
        // Asked at 400.
        let mut all = window();
        all.push(one(30, 10, "claude.exe", 395, 9));
        let load = asked(&[group(1, "session-7", 10, &[10, 11, 12, 13, 14, 30])], &all);
        assert!(load.seconds.is_empty() && load.places[0].memory == 384);

        all.push(one(40, 1, "powershell.exe", 210, 70));
        all.push(one(41, 40, "claude.exe", 211, 300));
        let load = asked(&[group(2, "terminal-1-1", 40, &[40, 41])], &all);
        assert!(load.seconds.is_empty() && load.places[0].memory == 370);
    }

    #[test]
    fn a_place_that_was_started_again_is_one_row() {
        let mut all = window();
        all.push(one(21, 1, "codex.exe", 301, 5));
        all.push(one(22, 21, "Node.exe", 302, 1));
        all.push(one(23, 20, "node.exe", 302, 1));
        let groups = [group(2, "session-9", 20, &[20, 23]), group(3, "session-9", 21, &[21, 22])];
        let load = asked(&groups, &all);
        assert_eq!((load.places.len(), load.places[0].memory), (1, 117));
        assert_eq!(load.places[0].started[0].count, 2);
    }

    #[test]
    fn a_client_is_known_by_its_name_or_by_the_folder_of_its_versions() {
        let of = |name: &str, file: &str| client(name, Some(Path::new(file)));
        let claude = Some(Client::ClaudeCode);
        assert_eq!((client("Claude.exe", None), client("claude-helper.exe", None)), (claude, None));
        assert_eq!(client("codex.exe", None), Some(Client::Codex));
        let versions = r"C:\Users\someone\.local\share\claude\versions\2.1.280.exe";
        assert_eq!(of("2.1.280.exe", versions), claude);
        assert_eq!(of("node.exe", r"C:\claude\node.exe"), None);
    }

    #[test]
    fn a_second_codex_is_one_below_a_codex_and_not_below_another_program() {
        let mut all = window();
        // npm starts Codex through Node; and Claude Code can have Codex as a server of its own.
        all.push(one(50, 1, "node.exe", 220, 30));
        all.push(one(51, 50, "codex.exe", 221, 90));
        all.push(one(52, 10, "codex.exe", 222, 80));
        let groups = [
            group(1, "session-7", 10, &[10, 11, 12, 13, 14, 52]),
            group(2, "session-9", 50, &[50, 51]),
        ];
        assert!(asked(&groups, &all).seconds.is_empty());
        all.push(one(53, 51, "codex.exe", 223, 70));
        let groups = [group(2, "session-9", 50, &[50, 51, 53])];
        let load = asked(&groups, &all);
        assert_eq!((load.seconds[0].memory, load.seconds[0].client), (70, Some(Client::Codex)));
    }

    #[test]
    fn a_command_beside_its_session_is_no_second_one() {
        let mut all = window();
        all.push(one(60, 1, "claude.exe", 230, 300));
        let load = asked(&[group(9, "session-7", 0, &[60])], &all);
        assert!(load.seconds.is_empty() && started(&load.places[0]) == [("claude.exe", 1)]);
    }

    #[test]
    fn what_was_there_before_the_first_work_is_not_left_by_it() {
        let work = |seconds: u64| {
            let at = Duration::from_secs(seconds).checked_sub(Duration::from_secs(11_644_473_600));
            SystemTime::UNIX_EPOCH + at.unwrap()
        };
        // The days of the made-up processes are put after 1970.
        let day = 13_000_000_000;
        let mut all = window();
        all.iter_mut().for_each(|p| p.began += day * SECOND);
        let mut groups = [group(1, "session-7", 10, &[10, 11, 12, 13, 14])];
        let left = |groups: &[Group], all: &[Process]| {
            let load = asked(groups, all);
            let left = load.places[0].left.as_ref().unwrap();
            left.iter().map(|p| (p.name.clone(), p.count)).collect::<Vec<_>>()
        };
        assert!(left(&groups, &all).is_empty(), "it has not worked yet");
        // One server of its own was there, and all else came with the work.
        groups[0].before_work = Before::Known(vec![10, 11, 14], work(day + 201));
        assert_eq!(left(&groups, &all), [("git.exe".into(), 1), ("node.exe".into(), 1)]);
        // The keeper of OpenCode comes with the first command, and its own server was there before.
        let mut with_keeper = all.clone();
        with_keeper.iter_mut().filter(|p| p.name == "git.exe").for_each(|p| {
            p.name = "opencode-pty.exe".into();
        });
        assert_eq!(left(&groups, &with_keeper), [("node.exe".into(), 1)]);
        // A server below it was left, whatever its keeper is.
        let keeper = with_keeper.iter().find(|p| p.name == "opencode-pty.exe").unwrap().id;
        let mut server = with_keeper.iter().find(|p| p.name == "node.exe").unwrap().clone();
        (server.id, server.parent, server.began) = (77, keeper, (day + 901) * SECOND);
        server.name = "ping.exe".into();
        let mut with_server = with_keeper.clone();
        with_server.push(server);
        groups[0].members.push(77);
        assert!(left(&groups, &with_server).contains(&("ping.exe".into(), 1)));
        groups[0].members.pop();
        // Alone it is nothing that is not known.
        let mut alone = with_keeper;
        alone.retain(|p| [1, 10].contains(&p.id) || p.id == keeper);
        let unknown = Group { before_work: Before::NotKnown, ..groups[0].clone() };
        assert!(left(&[unknown], &alone).is_empty());
        // The server has ended, and its number was given to one that the work started.
        all[5].began = (day + 900) * SECOND;
        assert_eq!(left(&groups, &all), [("node.exe".into(), 2), ("git.exe".into(), 1)]);
    }

    // The next ones are from a second reading.

    /// The window, a session, and one more program that it has started.
    fn two(name: &str, began: u64) -> Vec<Process> {
        vec![
            one(1, 900, "project-desk.exe", 1, 1),
            one(10, 1, "claude.exe", 100, 1),
            one(11, 10, name, began, 1),
        ]
    }

    fn with(before_work: Before) -> [Group; 1] {
        [Group { before_work, ..group(1, "session-1", 10, &[10, 11]) }]
    }

    #[test]
    fn a_second_one_that_began_last_of_all_is_seen() {
        // Hours later, and no program has begun on the computer since.
        let all = two("claude.exe", 200);
        let of = |now| {
            count(1, &with(Before::NoWork), at(10, 5), &all, clock(now), &mut by_name, None).0
        };
        assert_eq!((of(209).seconds.len(), of(210).seconds.len()), (0, 1));
    }

    #[test]
    fn before_a_stop_a_young_second_one_counts_too() {
        let all = two("claude.exe", 101);
        let clock = Clock { stays: 0, ..clock(105) };
        let was_there = Before::Known(vec![10, 11], SystemTime::now());
        let load = count(1, &with(was_there), at(10, 5), &all, clock, &mut by_name, None).0;
        assert_eq!(load.seconds.len(), 1);
    }

    #[test]
    fn what_is_not_known_is_not_taken_for_nothing() {
        let all = two("node.exe", 200);
        let left = |groups: &[Group], all: &[Process]| asked(groups, all).places[0].left.clone();
        assert_eq!(left(&with(Before::NotKnown), &all), None);
        assert_eq!(left(&with(Before::NotKnown), &all[..2]), Some(vec![]), "it is alone");
        assert_eq!(left(&with(Before::NoWork), &all), Some(vec![]));
        // Of two runs in one place, one is known.
        let mut twice = all.clone();
        twice.push(one(12, 1, "node.exe", 201, 1));
        let more = Group { before_work: Before::NotKnown, ..group(2, "session-1", 77, &[12]) };
        let [first] = with(Before::NoWork);
        assert_eq!(left(&[first, more], &twice), None);
        // Windows does not say what the other one is: it can be a client under another name.
        let mut client = |p: &Process| if p.id == 11 { Is::NotKnown } else { by_name(p) };
        let was_there = with(Before::Known(vec![10, 11], SystemTime::now()));
        let load = count(1, &was_there, at(10, 5), &all, clock(400), &mut client, None).0;
        assert_eq!(load.places[0].left, None);
    }
}
