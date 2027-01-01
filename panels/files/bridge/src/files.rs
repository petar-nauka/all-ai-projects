//! What the commands do, without Tauri, so that it can be tested by itself.
use crate::outside::{Known, Outside, is_no_program, opens};
use crate::shapes::*;
use desk_files::{
    Bin, DEFAULT_SKIP, DraftLimits, Drafts, Encoding, FileError, Kind, Opened, Root, Search,
    TextSearch, Watched, WhyViewOnly,
};
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The most rows in one answer.
pub const PORTION: usize = 500;
/// A larger file is not opened for editing.
pub const EDIT_LIMIT: u64 = 5 * 1024 * 1024;
/// How much of a file is shown when it is only for viewing.
pub const VIEW_LIMIT: u64 = 1024 * 1024;
/// A larger picture is not shown. The words for `tooLarge` in `src/bridge.ts` name this number.
pub const PICTURE_LIMIT: u64 = 20 * 1024 * 1024;
/// For one project. The words for `draftTooLarge` and `tooMany` in `src/bridge.ts` name these
/// numbers.
pub const DRAFT_LIMITS: DraftLimits =
    DraftLimits { text: EDIT_LIMIT, count: 100, bytes: 50 * 1024 * 1024 };
/// The time between two looks at what is watched. Everything that changed in it is told together.
pub const LOOK_EVERY: Duration = Duration::from_millis(500);
/// The most lines from one file in a search inside.
pub const LINES_OF_A_FILE: usize = 50;

/// The folders that the Rust side allowed, each under a number. The web side knows only the
/// numbers and names paths inside them.
#[derive(Default)]
pub struct Files {
    roots: Mutex<HashMap<u32, Root>>,
    /// Where each of them really is.
    places: Mutex<HashMap<u32, PathBuf>>,
    last_root: AtomicU32,
    drafts: Mutex<HashMap<u32, Drafts>>,
    search: Mutex<Running>,
    search_inside: Mutex<Running>,
    watches: Mutex<HashMap<(u32, Who), Running>>,
}

/// The longest path that the Explorer and most programs take.
const LONGEST: usize = 259;

fn for_others(real: &Path) -> Answer<&str> {
    let path = real.to_str().ok_or(Problem::new("badName"))?;
    if path.encode_utf16().count() > LONGEST {
        return Err(Problem::new("longPath"));
    }
    Ok(path)
}

fn how(real: &Path, ask: &dyn Fn(&str) -> Known) -> Opens {
    opens(real.extension().and_then(|ending| ending.to_str()).unwrap_or_default(), ask)
}

/// One at a time of each kind. The web side numbers them upwards.
#[derive(Default)]
struct Running {
    id: u64,
    cancel: Arc<AtomicBool>,
}

impl Files {
    /// Allows a folder and gives its number. Only Rust code can call this: it is no command.
    pub fn allow(&self, folder: &Path) -> Result<u32, FileError> {
        let root = Root::open(folder)?;
        let place = folder.canonicalize().map_err(FileError::from)?;
        let number = self.last_root.fetch_add(1, Ordering::Relaxed) + 1;
        lock(&self.places).insert(number, place);
        lock(&self.roots).insert(number, root);
        Ok(number)
    }

    pub fn forget(&self, root: u32) {
        lock(&self.roots).remove(&root);
        lock(&self.places).remove(&root);
        lock(&self.drafts).remove(&root);
        lock(&self.watches).retain(|(of, _), watch| {
            let stays = *of != root;
            if !stays {
                watch.cancel.store(true, Ordering::Relaxed);
            }
            stays
        });
    }

    /// Where the drafts of this project are, from one start of the program to the next. Only Rust
    /// code can call this. The folder is made; one inside an allowed project is refused.
    pub fn keep_drafts(&self, root: u32, folder: &Path) -> Result<(), FileError> {
        let projects = self.projects();
        let drafts = Drafts::open(folder, &projects.iter().collect::<Vec<_>>())?;
        lock(&self.drafts).insert(root, drafts);
        Ok(())
    }

    fn drafts(&self, root: u32) -> Answer<Drafts> {
        self.root(root)?;
        lock(&self.drafts).get(&root).cloned().ok_or(Problem::new("noDrafts"))
    }

    pub fn list_drafts(&self, root: u32) -> Answer<DraftList> {
        let all = self.drafts(root)?.list()?;
        let drafts = all
            .drafts
            .into_iter()
            .map(|d| Drafted { path: d.file, written: millis(Some(d.written)).unwrap_or(0) });
        Ok(DraftList { drafts: drafts.collect(), damaged: all.damaged, unreadable: all.unreadable })
    }

    pub fn read_draft(&self, root: u32, path: &str) -> Answer<Draft> {
        let draft = self.drafts(root)?.read(path)?;
        Ok(Draft {
            path: draft.file,
            text: draft.text,
            bom: draft.bom,
            endings: draft.line_endings.into(),
            version: (&draft.version).into(),
        })
    }

    pub fn write_draft(&self, root: u32, draft: Draft) -> Answer<()> {
        let drafts = self.drafts(root)?;
        if holds_keys(&draft.path) {
            return Err(Problem::new("draftOfKeys"));
        }
        let draft = desk_files::Draft {
            file: draft.path,
            text: draft.text,
            bom: draft.bom,
            line_endings: draft.endings.into(),
            version: draft.version.try_into()?,
        };
        drafts.write(&draft, &DRAFT_LIMITS).map_err(|e| match e {
            FileError::TooLarge => Problem::new("draftTooLarge"),
            e => e.into(),
        })
    }

    pub fn remove_draft(&self, root: u32, path: &str) -> Answer<()> {
        Ok(self.drafts(root)?.remove(path)?)
    }

    fn root(&self, number: u32) -> Answer<Root> {
        lock(&self.roots).get(&number).cloned().ok_or(Problem::new("unknownRoot"))
    }

    /// One level of a folder, in portions.
    pub fn list(&self, root: u32, path: &str, mut give: impl FnMut(Vec<Row>)) -> Answer<Listed> {
        let level = self.root(root)?.list(Path::new(path))?;
        for start in (0..level.len()).step_by(PORTION) {
            let part = level.portion(start, PORTION).iter().map(|e| Row {
                name: e.name.to_string_lossy().into_owned(),
                kind: e.kind.into(),
                size: e.size,
                modified: millis(e.modified),
                broken: e.name.to_str().is_none(),
            });
            give(part.collect());
        }
        Ok(Listed { count: level.len(), stamp: stamp_text(level.stamp()) })
    }

    pub fn read(&self, root: u32, path: &str) -> Answer<Reading> {
        Ok(match self.root(root)?.read(Path::new(path), EDIT_LIMIT)? {
            Opened::Text(file) => Reading::Text {
                bom: file.bom,
                endings: file.line_endings.into(),
                version: (&file.version).into(),
                text: file.text,
            },
            Opened::ViewOnly(WhyViewOnly::NotUtf8) => Reading::NotUtf8,
            Opened::ViewOnly(WhyViewOnly::TooLarge { size }) => {
                Reading::TooLarge { size, limit: EDIT_LIMIT }
            }
        })
    }

    pub fn view(&self, root: u32, path: &str, encoding: Shown) -> Answer<Viewing> {
        let encoding = match encoding {
            Shown::Utf8 => Encoding::Utf8,
            Shown::Windows1251 => Encoding::Windows1251,
        };
        let view = self.root(root)?.view(Path::new(path), encoding, VIEW_LIMIT)?;
        Ok(Viewing {
            text: view.text,
            size: view.size,
            truncated: view.truncated,
            stamp: stamp_text(view.stamp),
        })
    }

    /// The bytes of a picture, by how the file begins: see `desk_files::Root::picture`.
    pub fn picture(&self, root: u32, path: &str) -> Answer<Vec<u8>> {
        Ok(self.root(root)?.picture(Path::new(path), PICTURE_LIMIT)?)
    }

    pub fn about(&self, root: u32, path: &str) -> Answer<AboutFile> {
        let about = self.root(root)?.about(Path::new(path))?;
        Ok(AboutFile {
            stamp: stamp_text(about.stamp),
            size: about.stamp.size,
            picture: about.picture,
        })
    }

    /// Gives `open` the real path of a page of the project, `.html` or `.htm` and nothing else:
    /// Windows would start a program from a path too. A link counts by what it leads to.
    pub fn open_page(
        &self,
        root: u32,
        path: &str,
        open: &dyn Fn(&str) -> io::Result<()>,
    ) -> Answer<()> {
        let real = self.root(root)?.real_file(Path::new(path))?;
        let kind = real.extension().unwrap_or_default().to_ascii_lowercase();
        if kind != "html" && kind != "htm" {
            return Err(Problem::new("notAPage"));
        }
        let real = real.to_str().ok_or(Problem::new("badName"))?;
        Ok(open(real).map_err(FileError::from)?)
    }

    /// What would become of this file, before he presses. `ask` says what Windows has for a kind.
    pub fn how_opens(&self, root: u32, path: &str, ask: &dyn Fn(&str) -> Known) -> Answer<Opens> {
        Ok(match self.root(root)?.real_path(Path::new(path))? {
            (real, Kind::File) => how(&real, ask),
            _ => Opens::Folder,
        })
    }

    /// Gives `open` the real path of a file of the project, for the program that Windows has for
    /// it. One that would run is refused. A link counts by what it leads to.
    pub fn open_file(
        &self,
        root: u32,
        path: &str,
        ask: &dyn Fn(&str) -> Known,
        open: &dyn Fn(Outside<'_>) -> io::Result<()>,
    ) -> Answer<()> {
        let real = self.root(root)?.real_file(Path::new(path))?;
        match how(&real, ask) {
            Opens::Opens => {}
            Opens::Runs => return Err(Problem::new("runs")),
            _ => return Err(Problem::new("noProgram")),
        }
        match open(Outside::File(for_others(&real)?)) {
            Err(e) if is_no_program(&e) => Err(Problem::new("noProgram")),
            done => Ok(done.map_err(FileError::from)?),
        }
    }

    /// A file or a folder of the project, chosen in the folder that holds it. Never the root: what
    /// holds it is outside.
    pub fn show_in_folder(
        &self,
        root: u32,
        path: &str,
        open: &dyn Fn(Outside<'_>) -> io::Result<()>,
    ) -> Answer<()> {
        if path.is_empty() {
            return Err(Problem::new("badName"));
        }
        let (real, _) = self.root(root)?.real_path(Path::new(path))?;
        Ok(open(Outside::Shown(for_others(&real)?)).map_err(FileError::from)?)
    }

    /// A folder of the project, or with the empty path the project itself, in the Explorer.
    pub fn open_folder(
        &self,
        root: u32,
        path: &str,
        open: &dyn Fn(Outside<'_>) -> io::Result<()>,
    ) -> Answer<()> {
        let real = self.root(root)?.real_folder(Path::new(path))?;
        Ok(open(Outside::Folder(for_others(&real)?)).map_err(FileError::from)?)
    }

    /// The whole path of a file or a folder of the project, for the clipboard. Nothing is opened.
    pub fn whole_path(&self, root: u32, path: &str) -> Answer<String> {
        let whole = self.root(root)?.whole_path(Path::new(path))?;
        whole.into_os_string().into_string().map_err(|_| Problem::new("badName"))
    }

    pub fn save(&self, root: u32, path: &str, read: Mark, text: &str) -> Answer<Mark> {
        let root = self.root(root)?;
        let version = root.save(Path::new(path), &read.try_into()?, text)?;
        Ok((&version).into())
    }

    /// A new file with a text: a copy, or a file that is gone from the disk.
    pub fn create_text(
        &self,
        root: u32,
        path: &str,
        text: &str,
        bom: bool,
        endings: Endings,
    ) -> Answer<Mark> {
        let version = self.root(root)?.create_text(Path::new(path), text, bom, endings.into())?;
        Ok((&version).into())
    }

    pub fn create_file(&self, root: u32, path: &str) -> Answer<()> {
        Ok(self.root(root)?.create_file(Path::new(path))?)
    }

    pub fn create_folder(&self, root: u32, path: &str) -> Answer<()> {
        Ok(self.root(root)?.create_folder(Path::new(path))?)
    }

    pub fn rename(&self, root: u32, from: &str, to: &str) -> Answer<()> {
        let at = self.root(root)?;
        if self.keeps_a_project(root, from) {
            return Err(Problem::new("kept"));
        }
        Ok(at.rename(Path::new(from), Path::new(to))?)
    }

    /// `.git`, and a folder that is an open project or holds one: under another name neither
    /// would be found. The same that does not go to the Recycle Bin.
    fn keeps_a_project(&self, root: u32, path: &str) -> bool {
        let places = lock(&self.places);
        let Some(own) = places.get(&root) else { return false };
        let mut full = own.join(path);
        let Ok(about) = full.symlink_metadata() else { return false };
        // A link is renamed itself. For the rest a short name, `GIT~1`, would hide the real one.
        if !about.is_symlink() {
            let Ok(real) = full.canonicalize() else { return false };
            full = real;
        }
        let git = full.file_name().is_some_and(|name| name.eq_ignore_ascii_case(".git"));
        full.starts_with(own) && (git || places.values().any(|place| place.starts_with(&full)))
    }

    /// What would go to the Recycle Bin with `path`, for the question before it.
    pub fn what_goes(&self, root: u32, path: &str) -> Result<Going, Stopped> {
        Ok(self.root(root)?.what_goes(Path::new(path), &self.projects())?.into())
    }

    /// Gives `path` to `bin`, if it is still what the question said.
    pub fn to_bin(
        &self,
        root: u32,
        path: &str,
        asked: Going,
        bin: &dyn Bin,
    ) -> Result<(), Stopped> {
        Ok(self.root(root)?.to_bin(Path::new(path), &asked.into(), &self.projects(), bin)?)
    }

    fn projects(&self) -> Vec<Root> {
        lock(&self.roots).values().cloned().collect()
    }

    /// Search by name. A newer search ends the one before it; an older one that arrives late
    /// does not start.
    pub fn search(
        &self,
        root: u32,
        words: &str,
        id: u64,
        mut give: impl FnMut(Vec<Hit>),
    ) -> Answer<Ended> {
        let root = self.root(root)?;
        let Some(cancel) = lock(&self.search).next(id) else {
            return Ok(Ended { cancelled: true, found: 0, unreadable: 0 });
        };
        let what = Search { words, skip: DEFAULT_SKIP, portion: 100 };
        let mut given = 0;
        let end = root.search(&what, &cancel, |found| {
            let hits: Vec<_> = found
                .iter()
                .filter_map(|f| Some(Hit { path: web(&f.path)?, kind: f.kind.into() }))
                .collect();
            given += hits.len();
            give(hits);
        })?;
        Ok(Ended { cancelled: end.cancelled, found: given, unreadable: end.unreadable })
    }

    /// Ends the search with this number, also when it has not started yet.
    pub fn cancel_search(&self, id: u64) {
        lock(&self.search).end(id);
    }

    /// Search by what the files hold, with the same rules as `search`.
    pub fn search_inside(
        &self,
        root: u32,
        text: &str,
        id: u64,
        mut give: impl FnMut(Vec<Inside>),
    ) -> Answer<EndedInside> {
        let root = self.root(root)?;
        let Some(cancel) = lock(&self.search_inside).next(id) else {
            return Ok(EndedInside { cancelled: true, ..Default::default() });
        };
        let what = TextSearch {
            text,
            skip: DEFAULT_SKIP,
            limit: EDIT_LIMIT,
            lines: LINES_OF_A_FILE,
            portion: 100,
        };
        let mut told = EndedInside::default();
        let end = root.search_inside(&what, &cancel, |found| {
            let files: Vec<_> = found
                .into_iter()
                .filter_map(|f| {
                    let lines = f.lines.into_iter().map(|l| InLine {
                        number: l.number,
                        column: l.column,
                        before: l.before,
                        hit: l.hit,
                        after: l.after,
                    });
                    Some(Inside { path: web(&f.path)?, lines: lines.collect(), more: f.more })
                })
                .collect();
            told.given += files.len();
            told.found += files.iter().map(|f| f.lines.len()).sum::<usize>();
            give(files);
        })?;
        Ok(EndedInside {
            cancelled: end.cancelled,
            files: end.files,
            too_large: end.too_large,
            not_text: end.not_text,
            unreadable: end.unreadable,
            ..told
        })
    }

    pub fn cancel_search_inside(&self, id: u64) {
        lock(&self.search_inside).end(id);
    }

    /// Watches these folders or files of a root in place of those from before, until the next
    /// list; an empty one ends the watching. A list with a lower `turn` came late and is not
    /// taken. `tell` runs on a thread of its own and answers whether somebody still listens.
    pub fn watch(
        &self,
        root: u32,
        who: Who,
        turn: u64,
        items: Vec<Seen>,
        mut tell: impl FnMut(Vec<Changed>) -> bool + Send + 'static,
    ) -> Answer<()> {
        let empty = items.is_empty();
        let items = items
            .into_iter()
            .map(|item| Watched { seen: stamp_from(&item.stamp), path: item.path.into() });
        let mut watch = self.root(root)?.watch(items.collect())?;
        let stop = {
            let mut watches = lock(&self.watches);
            // Asked again under this lock: a root forgotten meanwhile would be watched for ever.
            self.root(root)?;
            let Some(stop) = watches.entry((root, who)).or_default().next(turn) else {
                return Ok(());
            };
            stop
        };
        if empty {
            return Ok(());
        }
        let look = move || {
            loop {
                std::thread::sleep(LOOK_EVERY);
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                let changes = watch.look().into_iter().filter_map(|c| {
                    let stamp = c.now.map(stamp_text).unwrap_or_default();
                    Some(Changed { path: web(&c.path)?, stamp })
                });
                let changes: Vec<_> = changes.collect();
                if stop.load(Ordering::Relaxed) || (!changes.is_empty() && !tell(changes)) {
                    return;
                }
            }
        };
        std::thread::Builder::new()
            .name("desk-files-watch".into())
            .spawn(look)
            .map_err(FileError::from)?;
        Ok(())
    }
}

impl Running {
    /// Ends the one before it. `None`: this one came late, or was ended before it started.
    fn next(&mut self, id: u64) -> Option<Arc<AtomicBool>> {
        if id <= self.id {
            return None;
        }
        self.cancel.store(true, Ordering::Relaxed);
        *self = Self { id, cancel: Arc::default() };
        Some(self.cancel.clone())
    }

    fn end(&mut self, id: u64) {
        if id >= self.id {
            self.id = id;
            self.cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// Of a project that is removed from the program.
pub fn remove_drafts(folder: &Path) -> Result<(), FileError> {
    Drafts::remove_all(folder)
}

/// Keys and passwords stay in their own file: a draft would be a second copy of them.
fn holds_keys(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or_default().to_lowercase();
    (name == ".env" || name.starts_with(".env.")) && name != ".env.example"
}

/// A path as the web side writes it. One that is not valid text it could not open.
fn web(path: &Path) -> Option<String> {
    Some(path.to_str()?.replace('\\', "/"))
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}
