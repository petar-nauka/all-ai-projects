//! The comparison of three states, on lists that are made up here: no disk is read.

use desk_versions::{Is, Left, State, Three, Way, Why, three};
use std::collections::{BTreeMap, BTreeSet};

type Files = BTreeMap<String, char>;

fn is(text: char) -> Is {
    Is { len: 1, sum: text.into() }
}

fn state(files: &[(&str, char)]) -> State {
    let files = files.iter().map(|(path, text)| ((*path).into(), is(*text))).collect();
    State { files, ..State::default() }
}

fn left(path: &str, folder: bool, why: Why) -> Left {
    Left { path: path.into(), folder, why }
}

fn paths(lines: &[desk_versions::Line]) -> Vec<&str> {
    lines.iter().map(|line| line.path.as_str()).collect()
}

/// In which list each is, and nothing else anywhere.
fn lists(all: &Three) -> [Vec<&str>; 5] {
    let blocked = all.blocked.iter().map(|one| one.path.as_str()).collect();
    [paths(&all.gone), paths(&all.changed), paths(&all.come), paths(&all.both), blocked]
}

#[test]
fn each_of_the_three_in_each_state() {
    let states = [None, Some('a'), Some('b'), Some('c')];
    for start in states {
        for copy in states {
            for project in states {
                let made = |one: Option<char>| {
                    state(&one.map(|one| ("x", one)).into_iter().collect::<Vec<_>>())
                };
                let all = three(&made(start), &made(copy), &made(project));
                let x = || vec!["x"];
                let mut wanted: [Vec<&str>; 5] = Default::default();
                if copy == start || copy == project {
                } else if project != start {
                    wanted[3] = x();
                } else if copy.is_none() {
                    wanted[0] = x();
                } else if project.is_some() {
                    wanted[1] = x();
                } else {
                    wanted[2] = x();
                }
                assert_eq!(lists(&all), wanted, "{start:?} {copy:?} {project:?}");
                for line in [&all.gone, &all.changed, &all.come, &all.both].into_iter().flatten() {
                    let told = [&line.start, &line.copy, &line.project];
                    assert_eq!(told, [&start.map(is), &copy.map(is), &project.map(is)]);
                }
            }
        }
    }
}

#[test]
fn a_file_that_is_there_and_not_compared_is_not_gone() {
    let start = state(&[("x", 'a'), ("д/y", 'a')]);
    let mut copy = state(&[]);
    copy.left = vec![left("x", false, Why::Ignored), left("д", true, Why::Repository)];
    let all = three(&start, &copy, &start);
    assert_eq!(lists(&all), <[Vec<&str>; 5]>::default());
    let mut named = copy.left.clone();
    named.sort();
    assert_eq!(all.named, named);
}

#[test]
fn what_is_left_out_in_the_project_is_in_the_way_of_a_new_file() {
    for (new, there) in [
        ("x.sqlite", left("x.sqlite", false, Why::Database)),
        ("x", left("X", false, Why::Large)),
        ("п/x", left("п", true, Why::Ignored)),
        ("п/x", left("п", false, Why::Link)),
        ("п", left("п/вътре/.env", false, Why::Key)),
    ] {
        let mut project = state(&[]);
        project.left = vec![there.clone()];
        let all = three(&state(&[]), &state(&[(new, 'a')]), &project);
        assert_eq!(lists(&all), [vec![], vec![], vec![], vec![], vec![new]]);
        assert_eq!(all.blocked[0].way, Way::Left { left: there });
    }
}

#[test]
fn what_became_left_out_in_the_project_is_not_changed_and_not_removed() {
    let start = state(&[("x", 'a')]);
    let mut project = state(&[]);
    project.left = vec![left("x", false, Why::Link)];
    for copy in [state(&[]), state(&[("x", 'b')])] {
        assert_eq!(lists(&three(&start, &copy, &project))[4], ["x"]);
    }
    assert_eq!(three(&start, &start, &project), Three::default(), "the copy did nothing with it");
}

#[test]
fn a_file_of_the_project_in_the_way_stays() {
    // The file, or what is under it, came in the project after the start.
    for (new, there) in [("п", "п/негов"), ("п/x", "п")] {
        let all = three(&state(&[]), &state(&[(new, 'a')]), &state(&[(there, 'b')]));
        assert_eq!(lists(&all), [vec![], vec![], vec![], vec![], vec![new]]);
        assert_eq!(all.blocked[0].way, Way::File { path: there.into() });
    }
    let mut project = state(&[]);
    project.empty = vec!["п".into()];
    let all = three(&state(&[]), &state(&[("п", 'a')]), &project);
    assert_eq!(all.blocked[0].way, Way::Folder { path: "п".into() });
    let all = three(&state(&[]), &state(&[("п/x", 'a')]), &project);
    assert_eq!(paths(&all.come), ["п/x"], "into an empty folder");
}

#[test]
fn a_folder_that_became_a_file_needs_its_files_gone() {
    let start = state(&[("п/1", 'a'), ("п/2", 'a')]);
    let copy = state(&[("п", 'b')]);
    let all = three(&start, &copy, &start);
    assert_eq!(lists(&all), [vec!["п/1", "п/2"], vec![], vec!["п"], vec![], vec![]]);
    assert_eq!(all.come[0].needs, ["п/1", "п/2"]);
    // One of them was changed in the project.
    let all = three(&start, &copy, &state(&[("п/1", 'a'), ("п/2", 'c')]));
    assert_eq!(lists(&all), [vec!["п/1"], vec![], vec![], vec!["п/2"], vec!["п"]]);
    // And the other way round.
    let all = three(&state(&[("п", 'a')]), &state(&[("п/1", 'b')]), &state(&[("п", 'a')]));
    assert_eq!(lists(&all), [vec!["п"], vec![], vec!["п/1"], vec![], vec![]]);
    assert_eq!(all.come[0].needs, ["п"]);
}

#[test]
fn letters_of_another_size_are_the_same_file() {
    let start = state(&[("д/Readme.md", 'a')]);
    let all = three(&start, &state(&[("д/README.md", 'a')]), &start);
    assert_eq!(lists(&all), [vec![], vec!["д/README.md"], vec![], vec![], vec![]]);
    assert_eq!(all.changed[0].was.as_deref(), Some("д/Readme.md"));
    let all = three(&start, &state(&[("Д/Readme.md", 'b')]), &state(&[("Д/Readme.md", 'c')]));
    assert_eq!(paths(&all.both), ["Д/Readme.md"]);
}

#[test]
fn only_what_is_new_among_the_left_out_is_named() {
    let mut start = state(&[]);
    start.left = vec![left(".env", false, Why::Key), left("node_modules", true, Why::Ignored)];
    let mut copy = start.clone();
    copy.left.push(left("node_modules/a", true, Why::Link));
    copy.left.push(left("prod.env", false, Why::Key));
    assert_eq!(three(&start, &copy, &start).named, [left("prod.env", false, Why::Key)]);
}

/// Numbers by chance, and the same at each run.
struct Chance(u64);

impl Chance {
    fn of(&mut self, n: u64) -> u64 {
        self.0 =
            self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }

    /// A tree that a disk can hold: no file with something under it.
    fn tree(&mut self, from: &Files) -> Files {
        const PATHS: [&str; 9] = ["a", "a/b", "a/b/c", "a/d", "e", "e/f", "g", "h/i", "h/j"];
        let mut all = from.clone();
        for _ in 0..self.of(6) {
            let path = PATHS[self.of(9) as usize];
            if self.of(3) == 0 {
                all.remove(path);
                continue;
            }
            all.retain(|one, _| {
                !one.starts_with(&format!("{path}/")) && !path.starts_with(&format!("{one}/"))
            });
            all.insert(path.into(), ['a', 'b', 'c'][self.of(3) as usize]);
        }
        all
    }
}

fn of(files: &Files) -> State {
    state(&files.iter().map(|(path, text)| (path.as_str(), *text)).collect::<Vec<_>>())
}

#[test]
fn over_many_trees_no_change_of_the_project_is_lost() {
    let mut chance = Chance(1);
    let mut met = [0; 5];
    for turn in 0..20_000 {
        let start = chance.tree(&Files::new());
        let (copy, project) = (chance.tree(&start), chance.tree(&start));
        let all = three(&of(&start), &of(&copy), &of(&project));
        for (n, list) in lists(&all).iter().enumerate() {
            met[n] += list.len();
        }
        let about =
            || format!("turn {turn}\nstart {start:?}\ncopy {copy:?}\nproject {project:?}\n{all:?}");

        // All that is offered is taken.
        let mut after = project.clone();
        for line in &all.gone {
            assert!(after.remove(&line.path).is_some(), "{}", about());
        }
        for line in all.changed.iter().chain(&all.come) {
            after.insert(line.path.clone(), copy[&line.path]);
        }
        for path in after.keys() {
            let under = format!("{path}/");
            assert!(
                !after.keys().any(|one| one.starts_with(&under)),
                "no disk holds it: {}",
                about()
            );
        }
        let said: BTreeSet<&str> = lists(&all).into_iter().flatten().collect();
        for path in start.keys().chain(copy.keys()).chain(project.keys()) {
            let [then, mine, now, got] = [&start, &copy, &project, &after].map(|one| one.get(path));
            if now != then {
                assert_eq!(got, now, "{path}: {}", about());
            }
            if mine == then {
                assert_eq!(got, now, "{path}: {}", about());
                assert!(!said.contains(path.as_str()), "{path}: {}", about());
            } else if mine != now {
                assert!(said.contains(path.as_str()), "a change is said: {path}: {}", about());
            }
        }
        // Taken whole, it is offered no more.
        if all.both.is_empty() && all.blocked.is_empty() {
            let again = three(&of(&copy), &of(&copy), &of(&after));
            assert_eq!(lists(&again), <[Vec<&str>; 5]>::default(), "{}", about());
        }
    }
    assert!(met.iter().all(|&n| n > 100), "{met:?}");
}
