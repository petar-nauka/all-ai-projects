//! The board of a project: what its `tablo.json` says, what is missing in it, and whether its texts are as
//! short and as plain as the board wants them. The form and the limits are those of the skill `tablo-proekt`
//! of the owner. Nothing that stands in the file is run, and nobody gets a permission by it.

mod check;
mod copied;
mod form;
mod leads;
mod time;

pub use check::{HELP, Report, check};
pub use form::{
    Auto, Board, Choice, Copy, Done, From, Gap, Health, JUST_NOW, KINDS, Link, Next, NoCopy,
    Number, Place, Station, Task, Topic, WHEN, Way, Word,
};
pub use leads::There;
pub use time::Time;

use desk_files::{FileError, Opened, Root, WhyViewOnly};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const FILE: &str = "tablo.json";
/// The page that the skill makes from it.
const PAGE: &str = "TABLO.html";
/// A project with this has a board of its own, in a form of its own.
const OWN: &str = ".claude/skills/tablo/tablo.py";
/// In bytes.
const LARGEST: u64 = 1024 * 1024;
/// The skill writes the page right after the file.
const TOGETHER: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Serialize)]
pub struct Found {
    pub board: Board,
    pub gaps: Vec<Gap>,
    /// Of all that stands in the file but the hour: the same text has the same mark.
    pub mark: String,
    /// When the file was written last, in milliseconds since 1970.
    pub written: Option<u64>,
    /// When the page was written last, if it is older than the file.
    pub page: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Fault {
    /// Not JSON, from this line on.
    Broken {
        line: usize,
    },
    /// JSON, and no board.
    NotBoard,
    NotText,
    TooLarge,
    /// The project has a board in a form of its own.
    Own,
    /// The folder of the project.
    Gone,
    /// It cannot be read now.
    Busy,
}

fn ms(time: Option<SystemTime>) -> Option<u64> {
    time?.duration_since(UNIX_EPOCH).ok()?.as_millis().try_into().ok()
}

/// `None`: the project has no board. `far`: the files on other computers, as the board names them, that the
/// person has said may be read.
pub fn read(root: &Root, far: &[String]) -> Result<Option<Found>, Fault> {
    Ok(read_whole(root, far)?.map(|(found, _)| found))
}

/// The mark of the text that stands there now, as in [`Found`]. None of the files that it names is read.
pub fn mark(root: &Root) -> Option<String> {
    let (_, mut all) = file(root).ok()??;
    form::read(&all)?;
    Some(mark_of(&mut all))
}

/// Without the hour. `all` has none after it.
fn mark_of(all: &mut Value) -> String {
    if let Some(all) = all.as_object_mut() {
        all.remove("updated");
    }
    Sha256::digest(all.to_string()).iter().map(|one| format!("{one:02x}")).collect()
}

fn file(root: &Root) -> Result<Option<(desk_files::TextFile, Value)>, Fault> {
    let file = match root.read(Path::new(FILE), LARGEST) {
        Ok(Opened::Text(file)) => file,
        Ok(Opened::ViewOnly(WhyViewOnly::TooLarge { .. })) => return Err(Fault::TooLarge),
        Ok(Opened::ViewOnly(WhyViewOnly::NotUtf8)) => return Err(Fault::NotText),
        Err(FileError::NotFound) => return Ok(None),
        Err(FileError::FolderGone | FileError::NotAFolder) => return Err(Fault::Gone),
        Err(_) => return Err(Fault::Busy),
    };
    if root.about(Path::new(OWN)).is_ok() {
        return Err(Fault::Own);
    }
    let all = serde_json::from_str(&file.text).map_err(|e| Fault::Broken { line: e.line() })?;
    Ok(Some((file, all)))
}

fn read_whole(root: &Root, far: &[String]) -> Result<Option<(Found, desk_files::TextFile)>, Fault> {
    let Some((file, mut all)) = file(root)? else { return Ok(None) };
    let (mut board, gaps) = form::read(&all).ok_or(Fault::NotBoard)?;
    let own = board.tasks.iter_mut().flat_map(|task| {
        let choices = task.choices.iter_mut().map(|choice| &mut choice.copy);
        std::iter::once(&mut task.copy).chain(choices)
    });
    for copy in own {
        let Some(from) = &copy.from else { continue };
        match copied::copied(root, from, far.contains(&from.file)) {
            Ok((text, there)) => {
                copy.text = text;
                copy.outside = there.outside.then(|| there.path.to_string_lossy().into_owned());
            }
            // What stands beside it in the file is not what was meant.
            Err(why) => (copy.text, copy.fault) = (String::new(), Some(why)),
        }
    }
    let mark = mark_of(&mut all);
    let page = root.about(Path::new(PAGE)).ok().and_then(|page| page.stamp.modified);
    let older =
        page.filter(|page| file.version.modified.is_some_and(|file| *page + TOGETHER < file));
    let found = Found { board, gaps, mark, written: ms(file.version.modified), page: ms(older) };
    Ok(Some((found, file)))
}

/// Where a file that the board names in `source` or `links` is. `may_far` as in [`read`]: a press that opens it
/// says so.
pub fn there(root: &Root, path: &str, may_far: bool) -> Result<There, NoCopy> {
    leads::leads(root, path.split('#').next().unwrap_or_default(), may_far)
}

static HOUR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r#"("updated"\s*:\s*)"(?:{})""#, JUST_NOW.join("|")))
        .expect("a pattern of our own")
});

/// Reads the board and looks whether it is as it has to be. When it is, and it says „сега“, the hour is
/// written in its place. Nothing else is changed.
pub fn check_here(root: &Root, now: Time) -> Result<Option<Report>, Fault> {
    let Some((mut found, file)) = read_whole(root, &[])? else { return Ok(None) };
    let just_now = JUST_NOW.contains(&&*found.board.updated);
    if just_now {
        found.board.updated = now.to_string();
    }
    let mut report = check(&found, root, now);
    if just_now && report.errors.is_empty() {
        let text =
            HOUR.replace(&file.text, |found: &regex::Captures| format!("{}\"{now}\"", &found[1]));
        if root.save(Path::new(FILE), &file.version, &text).is_err() {
            report.warns.push("the hour was not written in \"updated\": somebody else writes in the file; run the check again".into());
        }
    }
    Ok(Some(report))
}
