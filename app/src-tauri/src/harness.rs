//! Project Harness in the folder of a project. What is written, and when nothing is, is decided in the
//! library `desk-harness`; here is where that folder is. The page names a project, a level and a file of
//! that level, and gives no path. Nothing is started and no text goes to a session from here.

use crate::Desk;
use desk_files_bridge::WindowsBin;
use desk_harness::{
    About, Back, Bin, Fault, Level, Listed, Offers, Pressed, Root, Still, Why, remains, still,
};
use serde::Serialize;
use std::sync::{Arc, Mutex, PoisonError};
use tauri::State;

type Done<T> = Result<T, Fault>;

/// Of the one who decides: it stands in many sentences of the files.
const LONGEST_NAME: usize = 80;
/// One press at a time, in all projects: what it made is kept before and after it.
static ALONE: Mutex<()> = Mutex::new(());

/// The name of the project, and its folder.
struct Place {
    name: String,
    root: Root,
}

fn place(desk: &Desk, project: i64) -> Done<Place> {
    let gone = || Fault::Folder { why: Why::Gone };
    // The lock of the database is let go first: the disk of a project can be away.
    let known = desk.projects().map_err(|_| gone())?.arrangement();
    let known = known.map_err(|_| gone())?;
    let one = known.projects.into_iter().find(|one| one.id == project);
    let one = one.ok_or_else(gone)?;
    let root = Root::open(one.folder.as_ref()).map_err(|e| Fault::Folder { why: e.into() })?;
    Ok(Place {
        name: one.name,
        root,
    })
}

impl Place {
    fn about<'a>(&'a self, owner: &'a str, day: &'a str) -> About<'a> {
        About {
            project: &self.name,
            owner,
            day,
        }
    }
}

/// `2027-01-02`, as the page writes it.
fn is_day(day: &str) -> bool {
    day.len() == 10
        && day.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn is_name(owner: &str) -> bool {
    !owner.trim().is_empty() && owner.chars().count() <= LONGEST_NAME
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    #[serde(flatten)]
    listed: Listed,
    /// How many files each level has.
    all: Vec<usize>,
    /// On the PATH. It is not started, so its version is not known.
    python: bool,
    /// What the way back would do with the files of the last press.
    made: Still,
    version: &'static str,
}

/// The projects that are asked about now.
#[tauri::command(async)]
pub fn harness_asks(desk: State<'_, Arc<Desk>>) -> Done<Vec<i64>> {
    desk.harness.asks()
}

#[tauri::command(async)]
pub fn harness_look(desk: State<'_, Arc<Desk>>, project: i64, level: Level) -> Done<Seen> {
    let place = place(&desk, project)?;
    let about = place.about("", "");
    let listed = desk_harness::look(&place.root, level, &about)?;
    let count = |level| desk_harness::files(level, &about).len();
    Ok(Seen {
        listed,
        all: Level::ALL.into_iter().map(count).collect(),
        python: std::env::var_os("PATH").is_some_and(|path| desk_harness::is_python(&path)),
        // Without its small file nothing can be written, and that is said then.
        made: desk
            .harness
            .made(project)
            .ok()
            .flatten()
            .and_then(|made| still(&place.root, &made).ok())
            .unwrap_or_default(),
        version: desk_harness::VERSION,
    })
}

/// One of the files as it would be written.
#[tauri::command(async)]
pub fn harness_text(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    level: Level,
    owner: String,
    day: String,
    path: String,
) -> Done<String> {
    let place = place(&desk, project)?;
    let made = desk_harness::files(level, &place.about(&owner, &day));
    let one = made.into_iter().find(|made| made.path == path);
    Ok(one.ok_or(Fault::Changed { left: vec![] })?.text)
}

/// Answers with how many files it made. `runs`: also the one by which Claude Code runs a command.
#[tauri::command(async)]
pub fn harness_write(
    desk: State<'_, Arc<Desk>>,
    project: i64,
    level: Level,
    owner: String,
    day: String,
    runs: bool,
) -> Done<usize> {
    if !is_name(&owner) {
        return Err(Fault::Owner);
    }
    if !is_day(&day) {
        return Err(Fault::Day);
    }
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    let place = place(&desk, project)?;
    write(
        &desk.harness,
        project,
        &place,
        level,
        &place.about(&owner, &day),
        runs,
    )
}

fn write(
    kept: &Offers,
    project: i64,
    place: &Place,
    level: Level,
    about: &About,
    runs: bool,
) -> Done<usize> {
    let before = kept.made(project)?;
    let plan = desk_harness::plan(&place.root, level, about, runs)?;
    // Without a way back nothing is written.
    kept.pressed(project, &plan)?;
    match desk_harness::write(&place.root, level, about, runs) {
        Ok(pressed) => {
            // The files are there. If this is not kept, the plan stands for it.
            let _ = kept.pressed(project, &pressed);
            let _ = kept.never(project);
            Ok(pressed.files.len())
        }
        Err(fault) => {
            // What could not be taken back is ours and lies there. When that cannot be seen, all of
            // the plan counts as such: the way back looks at each file anyway.
            let left = remains(&place.root, plan.clone()).unwrap_or(Some(plan));
            let _ = kept.put_back(project, both(before, left));
            Err(fault)
        }
    }
}

fn both(before: Option<Pressed>, left: Option<Pressed>) -> Option<Pressed> {
    let (Some(mut all), Some(left)) = (before.clone(), left.clone()) else {
        return before.or(left);
    };
    all.files
        .retain(|put| left.files.iter().all(|one| one.path != put.path));
    all.files.extend(left.files);
    let new = left.folders.into_iter();
    let new: Vec<_> = new.filter(|one| !all.folders.contains(one)).collect();
    all.folders.extend(new);
    Some(all)
}

/// Into the Recycle Bin, what the last press made and nobody has changed since.
#[tauri::command(async)]
pub fn harness_back(desk: State<'_, Arc<Desk>>, project: i64) -> Done<Back> {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    back(&desk.harness, project, &place(&desk, project)?, &WindowsBin)
}

fn back(kept: &Offers, project: i64, place: &Place, bin: &dyn Bin) -> Done<Back> {
    let Some(pressed) = kept.made(project)? else {
        return Ok(Back::default());
    };
    let back = desk_harness::back(&place.root, &pressed, bin)?;
    // The files are in the bin, and that is what he has to hear. If this is not kept, nothing is lost:
    // what is offered next time is looked up on the disk.
    let _ = kept.put_back(project, left(pressed, &back));
    Ok(back)
}

/// What another press can still take: a file that was only held by a program, had no bin, or keeps
/// something out of Git. One that was changed is not ours any more.
fn left(mut pressed: Pressed, back: &Back) -> Option<Pressed> {
    pressed.files.retain(|put| {
        let stayed = back.stayed.iter().find(|one| one.path == put.path);
        stayed.is_some_and(|one| !matches!(one.why, Why::Changed | Why::Unsure))
    });
    (!pressed.files.is_empty()).then_some(pressed)
}

/// „Не сега“, „Не питай за този проект“ and „Не предлагай за нови проекти“.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Answer {
    NotNow,
    Never,
    NeverAny,
}

/// Answers with the projects that are still asked about.
#[tauri::command(async)]
pub fn harness_answer(desk: State<'_, Arc<Desk>>, project: i64, answer: Answer) -> Done<Vec<i64>> {
    match answer {
        Answer::NotNow => desk.harness.not_now(project)?,
        Answer::Never => desk.harness.never(project)?,
        Answer::NeverAny => desk.harness.never_any()?,
    }
    desk.harness.asks()
}

/// Where a session can read the whole of Project Harness.
#[tauri::command(async)]
pub fn harness_copy(desk: State<'_, Arc<Desk>>) -> Done<String> {
    let folder = desk_harness::copy_for_sessions(&desk.launcher.store.root)?;
    Ok(folder.display().to_string())
}

/// One that the user has just chosen. That it cannot be kept is no reason not to add it.
pub fn added(desk: &Desk, project: i64) {
    let _ = desk.harness.added(project);
}

pub fn without_project(desk: &Desk, project: i64) {
    let _ = desk.harness.without_project(project);
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_harness::{Put, Stayed};
    use std::fs;

    const DAY: &str = "2027-01-02";

    /// The folder of the data, and a project.
    fn made_up() -> (tempfile::TempDir, Offers, Place) {
        let all = tempfile::tempdir().unwrap();
        let [data, project] = ["data", "Магазин"].map(|name| all.path().join(name));
        fs::create_dir_all(&data).unwrap();
        fs::create_dir_all(&project).unwrap();
        let place = Place {
            name: "Магазин".into(),
            root: Root::open(&project).unwrap(),
        };
        (all, Offers::new(&data), place)
    }

    /// Not the one of Windows: what goes there would stay with the user.
    struct Made(std::path::PathBuf);
    impl Bin for Made {
        fn take(&self, path: &std::path::Path) -> Result<(), desk_harness::NotTaken> {
            fs::rename(path, self.0.join(path.file_name().unwrap())).unwrap();
            Ok(())
        }
    }

    #[test]
    fn a_press_ends_the_question_and_can_be_taken_back() {
        let (all, kept, place) = made_up();
        kept.added(1).unwrap();
        assert_eq!(kept.asks().unwrap(), [1]);
        let about = place.about("Собственик", DAY);
        assert_eq!(
            write(&kept, 1, &place, Level::Small, &about, true).unwrap(),
            13
        );
        assert!(kept.asks().unwrap().is_empty());
        assert_eq!(kept.made(1).unwrap().unwrap().files.len(), 13);
        let bin = Made(all.path().join("bin"));
        fs::create_dir(&bin.0).unwrap();
        fs::write(all.path().join("Магазин/NOW.md"), "его").unwrap();
        let back = back(&kept, 1, &place, &bin).unwrap();
        assert_eq!((back.gone, back.stayed.len()), (12, 1));
        assert_eq!(kept.made(1).unwrap(), None);
        assert_eq!(
            fs::read_to_string(all.path().join("Магазин/NOW.md")).unwrap(),
            "его"
        );
    }

    #[test]
    fn a_press_that_fails_leaves_what_the_one_before_it_made() {
        let (all, kept, place) = made_up();
        let about = place.about("Собственик", DAY);
        write(&kept, 1, &place, Level::Small, &about, true).unwrap();
        let before = kept.made(1).unwrap();
        // A file where a folder of the larger level goes.
        fs::write(all.path().join("Магазин/guides"), "x").unwrap();
        write(&kept, 1, &place, Level::Middle, &about, true).unwrap_err();
        assert_eq!(kept.made(1).unwrap(), before);
    }

    /// Holds a file so that it can be read and not removed.
    fn held(file: &std::path::Path) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(file)
            .unwrap()
    }

    /// The bin of a computer on which another program holds a file.
    struct Holds(&'static str, Made);
    impl Bin for Holds {
        fn take(&self, path: &std::path::Path) -> Result<(), desk_harness::NotTaken> {
            if path.ends_with(self.0) {
                return Err(desk_harness::NotTaken::NoBin);
            }
            self.1.take(path)
        }
    }

    #[test]
    fn what_stayed_of_the_way_back_is_offered_again() {
        let (all, kept, place) = made_up();
        let about = place.about("Собственик", DAY);
        write(&kept, 1, &place, Level::Small, &about, true).unwrap();
        let bin = all.path().join("bin");
        fs::create_dir(&bin).unwrap();
        let first = back(&kept, 1, &place, &Holds("AGENTS.md", Made(bin.clone()))).unwrap();
        assert_eq!((first.gone, first.stayed.len()), (12, 1));
        let made = kept.made(1).unwrap().unwrap();
        assert_eq!(still(&place.root, &made).unwrap().goes, ["AGENTS.md"]);
        fs::remove_dir_all(&bin).unwrap();
        fs::create_dir(&bin).unwrap();
        assert_eq!(back(&kept, 1, &place, &Made(bin)).unwrap().gone, 1);
        assert_eq!(kept.made(1).unwrap(), None);
    }

    #[test]
    fn what_a_failed_press_could_not_take_back_is_kept_beside_what_was_before_it() {
        let (all, _kept, place) = made_up();
        let folder = all.path().join("Магазин");
        let about = place.about("Собственик", DAY);
        // The program ended after the first file, and a program holds it now.
        let plan = desk_harness::plan(&place.root, Level::Small, &about, true).unwrap();
        fs::write(
            folder.join("AGENTS.md"),
            &desk_harness::files(Level::Small, &about)[0].text,
        )
        .unwrap();
        let _held = held(&folder.join("AGENTS.md"));
        let left = remains(&place.root, plan).unwrap();
        let before = Pressed {
            level: Level::Small,
            files: vec![Put {
                path: "LOG.md".into(),
                sum: "0".into(),
            }],
            folders: vec!["memory".into()],
        };
        let paths = |one: Option<Pressed>| -> Vec<String> {
            one.unwrap().files.into_iter().map(|put| put.path).collect()
        };
        assert_eq!(paths(both(None, left.clone())), ["AGENTS.md"]);
        let together = both(Some(before.clone()), left.clone());
        let folders = &together.as_ref().unwrap().folders;
        assert_eq!(folders[0], "memory");
        assert_eq!(folders.iter().filter(|one| *one == "memory").count(), 1);
        assert!(folders.contains(&"checks".into()));
        assert_eq!(paths(together), ["LOG.md", "AGENTS.md"]);
        assert_eq!(both(Some(before.clone()), None), Some(before));
    }

    #[test]
    fn he_hears_what_went_to_the_bin_also_when_the_small_file_is_not_kept() {
        let (all, kept, place) = made_up();
        let about = place.about("Собственик", DAY);
        write(&kept, 1, &place, Level::Small, &about, true).unwrap();
        let bin = Made(all.path().join("bin"));
        fs::create_dir(&bin.0).unwrap();
        // The next file cannot be made where a folder has its name.
        fs::create_dir(all.path().join("data/project-harness.json.new")).unwrap();
        assert_eq!(back(&kept, 1, &place, &bin).unwrap().gone, 13);
        let made = kept.made(1).unwrap().unwrap();
        assert_eq!(still(&place.root, &made).unwrap(), Still::default());
    }

    #[test]
    fn a_day_and_a_name_are_looked_at() {
        assert!(is_day("2027-01-02"));
        for day in ["", "2027-1-2", "2027-01-02T", "2027/01/02", "двехиляди"] {
            assert!(!is_day(day), "{day}");
        }
        assert!(is_name("Собственик"));
        assert!(!is_name(" \n") && !is_name(&"а".repeat(81)));
    }

    #[test]
    fn what_was_only_held_can_be_taken_by_the_next_press() {
        let put = |path: &str| Put {
            path: path.into(),
            sum: String::new(),
        };
        let pressed = Pressed {
            level: Level::Small,
            files: ["a", "b", "c"].map(put).into(),
            folders: vec!["checks".into()],
        };
        let stayed = |path: &str, why| Stayed {
            path: path.into(),
            why,
        };
        let back = Back {
            gone: 1,
            stayed: vec![stayed("a", Why::Changed), stayed("c", Why::Locked)],
        };
        let now = left(pressed.clone(), &back).unwrap();
        assert_eq!(
            (now.files, now.folders),
            (vec![put("c")], pressed.folders.clone())
        );
        let back = Back {
            gone: 3,
            stayed: vec![],
        };
        assert_eq!(left(pressed, &back), None);
    }
}
