//! The MCP servers that he has added: what one of them is, whether it may be taken, and whether it is still what
//! he has seen. Nothing is started here.
//!
//! The mark of what he has seen is sealed by Windows for its user. It stops a change by mistake and a simple
//! edit of the kept list; a program that runs as the user can make such a mark itself.
use crate::command::{self, Command, Piece};
use crate::refusal::{Refusal, Unreadable};
use desk_secrets::Project;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::hash::RandomState;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

mod address;
mod fetch;
pub(crate) mod here;
mod script;
pub(crate) mod web;

/// Windows asks for it again when it opens a mark. It is no password.
const PURPOSE: &str = "an MCP server that he has seen";
/// How the short name begins where a client reads it, so that it is not one of his own.
pub const BEFORE_SHORT: &str = "desk-";
const LONGEST_NAME: usize = 60;
const LONGEST_SHORT: usize = 24;
/// Of a larger file the size and the time are compared.
const LONGEST_COMPARED: u64 = 64 * 1024 * 1024;
/// What a server itself writes in while it works: it would be another one after each use.
const DATA: [&str; 9] =
    ["db", "db3", "sqlite", "sqlite3", "duckdb", "log", "csv", "db-wal", "db-shm"];

/// By these uv decides what it installs, in the folder into which a line leads it.
const SETTINGS: [&str; 4] = ["pyproject.toml", "uv.lock", "uv.toml", ".python-version"];

/// In the place of a folder where none counts. No file can have such a path.
pub(crate) const NOWHERE: &str = r"C:\:";

/// One server, as it is kept and as the page gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServer {
    pub name: String,
    /// Small Latin letters, digits and `-`: the name for the clients.
    pub short: String,
    pub way: McpWay,
    /// `None`: for every project, those that come later too.
    pub projects: Option<Vec<Project>>,
    pub claude: bool,
    pub codex: bool,
    pub key: Option<McpKey>,
    /// It starts in the folder of the project, where a session can put files that decide what runs. Otherwise in
    /// an empty one of ours.
    #[serde(default)]
    pub in_project: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum McpWay {
    /// The program and its arguments.
    Program(Vec<String>),
    Address(String),
}

/// A key goes only to the server: into a variable of its program, or into a header of the request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpKey {
    /// Its number in „Тайни“.
    pub secret: i64,
    pub into: String,
    /// `Bearer ` before the key. Only in a header.
    pub bearer: bool,
}

/// Why it is not taken as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "more")]
pub enum McpTrouble {
    NoName,
    NameTaken,
    BadShort,
    ShortTaken,
    /// For no program.
    NoClient,
    /// For no project.
    NoProject,
    NoProgram(String),
    /// Found, but it is not something that Windows starts.
    NotAProgram(String),
    /// `cmd /c …`: what stands after it is started without it.
    ThroughCmd,
    /// A sign that is not seen, a text that is encoded, or too long.
    CannotBeRead,
    /// These mean something to `cmd.exe`, which has to run this one.
    SignsForCmd(String),
    NoVersion(String),
    Unclear,
    /// It counts from the folder of a project, and there is not just one.
    NotFull(String),
    /// What the program is to run is no file, so nobody can say what will run.
    NoScript(String),
    /// What is fetched is decided by files in the folder too.
    FetchesInProject,
    /// An option that is not known here to be harmless: it could lead to another folder, file or registry.
    BadOption(String),
    /// It runs what a folder holds, as `npm run` does.
    RunsAFolder(String),
    /// The program or something in its line lies in a project, or it starts there, and he has not said "yes" to a key
    /// for that by itself.
    KeyInProject,
    /// The port of an address on this computer, on which nobody listens now. Until somebody does he cannot see who
    /// would get the key.
    NobodyListens(String),
    /// Their names.
    SeveralListen(String),
    ListenerUnknown(String),
    NotAnAddress,
    /// `http` to another computer.
    OpenAddress,
    KeyInAddress,
    NoKey,
    BadVariable(String),
    BadHeader(String),
    /// It is not what the page has shown.
    Changed,
    Windows,
}

/// What he is shown before he says "yes", and by what a change is known later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpLook {
    /// The program with its full path and each argument, or the address alone.
    pub line: Vec<Vec<Piece>>,
    /// Fetched at the start, when it is not here yet: with its version.
    pub fetches: Option<String>,
    /// A shell, or a program written into the line itself.
    pub code: bool,
    /// uv, Deno and Bun: it may fetch what the file or the settings beside it want.
    pub installs: bool,
    /// It works in a project, or the program or something in the line lies in one: a session can change it, or a file that
    /// it uses.
    pub in_a_project: bool,
    /// The program that listens now at an address of this computer to which a key goes.
    pub listens: Option<String>,
    /// Or the name of the Windows service that listens there.
    pub service: Option<String>,
    /// The files of the line that are compared at each start, by their names in it.
    pub watched: Vec<String>,
    /// Files into which it writes itself, by their endings: these are not compared.
    pub not_watched: Vec<String>,
    /// Of all this, to be given back with his "yes".
    pub print: String,
    #[serde(skip)]
    seen: SeenServer,
}

/// What is sealed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SeenServer {
    /// The mark of one does not fit another.
    number: i64,
    server: McpServer,
    /// Or, for an address of this computer to which a key goes, the one that listened there.
    program: Option<PathBuf>,
    /// By the folder from which the names count, [`NOWHERE`] too.
    files: Vec<(PathBuf, Vec<SeenFile>)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SeenFile {
    path: PathBuf,
    size: u64,
    /// SHA-256, or of a large file the time of its last writing. `None`: Windows lets nobody read it, as a
    /// program of the Store.
    what: Option<String>,
}

/// Whether it may start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum McpSeen {
    Yes,
    /// Or what was kept of it does not open.
    Never,
    /// Its line, its key, its projects or one of its files.
    Changed,
}

/// Where the programs are looked for: of the window, and never of a session.
#[derive(Debug, Clone, Copy)]
pub struct McpPlaces<'a> {
    pub path: &'a str,
    pub endings: &'a str,
    /// The folders of all projects of the window, for [`McpLook::in_a_project`].
    pub projects: &'a [PathBuf],
}

impl McpServer {
    /// Whether a session of this project and this client gets it.
    pub fn is_for(&self, project: &Project, codex: bool) -> bool {
        (if codex { self.codex } else { self.claude })
            && self.projects.as_ref().is_none_or(|all| all.contains(project))
    }

    /// Whether the window speaks with it and the client only with `desk-mcp`: every program, and an address that
    /// gets a key. The client itself goes to an address without one.
    pub fn is_carried(&self) -> bool {
        matches!(self.way, McpWay::Program(_)) || self.key.is_some()
    }

    /// The name under which the clients have it.
    pub fn for_clients(&self) -> String {
        format!("{BEFORE_SHORT}{}", self.short)
    }

    /// All that can be said without the disk. `others`: the rest of the list.
    pub fn check(&self, others: &[&Self]) -> Result<(), McpTrouble> {
        let name = self.name.trim();
        let hidden = command::marked(name) != name || name.contains(['\n', '\t']);
        if name.is_empty() || hidden || name.chars().count() > LONGEST_NAME {
            return Err(McpTrouble::NoName);
        }
        let same = |other: &&Self| other.name.trim().to_lowercase() == name.to_lowercase();
        if others.iter().any(same) {
            return Err(McpTrouble::NameTaken);
        }
        let sign = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        let edge = |c: char| c == '-';
        if self.short.is_empty()
            || self.short.len() > LONGEST_SHORT
            || !self.short.chars().all(sign)
            || self.short.starts_with(edge)
            || self.short.ends_with(edge)
        {
            return Err(McpTrouble::BadShort);
        }
        if others.iter().any(|other| other.short == self.short) {
            return Err(McpTrouble::ShortTaken);
        }
        if !(self.claude || self.codex) {
            return Err(McpTrouble::NoClient);
        }
        if self.projects.as_ref().is_some_and(Vec::is_empty) {
            return Err(McpTrouble::NoProject);
        }
        match (&self.way, &self.key) {
            (McpWay::Address(address), key) => {
                address::check(address).map_err(|fault| match fault {
                    address::Fault::NotOne => McpTrouble::NotAnAddress,
                    address::Fault::Open => McpTrouble::OpenAddress,
                    address::Fault::Key => McpTrouble::KeyInAddress,
                })?;
                key.as_ref().map_or(Ok(()), McpKey::check_header)
            }
            (McpWay::Program(_), Some(key)) => match command::variable(&key.into, &[]) {
                Ok(()) if !key.bearer && !is_of_the_system(&key.into) => Ok(()),
                _ => Err(McpTrouble::BadVariable(command::readable(&key.into))),
            },
            (McpWay::Program(_), None) => Ok(()),
        }
    }

    /// As it is on the disk now. `folders`: of the projects for which it is, where its files may lie. What is to be
    /// kept is [`McpLook::server`]: with full paths, when it does not start in the project.
    pub fn look(
        &self,
        number: i64,
        folders: &[PathBuf],
        places: McpPlaces,
    ) -> Result<McpLook, McpTrouble> {
        let words = match &self.way {
            McpWay::Program(words) if self.in_project => words.clone(),
            McpWay::Program(words) => with_full_paths(words, folders)?,
            McpWay::Address(address) => {
                let files = vec![(PathBuf::from(NOWHERE), vec![])];
                let program = match self.address_of_its_key() {
                    None => None,
                    Some(address) => {
                        let port = || address.port_here().unwrap_or_default().to_string();
                        Some(here::owner(&address).map(|one| one.who.kept()).map_err(|why| {
                            match why {
                                here::NoOwner::Nobody => McpTrouble::NobodyListens(port()),
                                here::NoOwner::Several(names) => McpTrouble::SeveralListen(names),
                                here::NoOwner::Unknown => McpTrouble::ListenerUnknown(port()),
                            }
                        })?)
                    }
                };
                let service = program.as_deref().and_then(here::service).map(str::to_owned);
                let listens = program.as_ref().filter(|_| service.is_none());
                let listens = listens.map(|file| file.display().to_string());
                let in_a_project =
                    program.as_ref().is_some_and(|file| lies_in(file, &[], places.projects));
                let seen = SeenServer { number, server: self.clone(), program, files };
                return Ok(McpLook {
                    line: vec![command::pieces(address)],
                    fetches: None,
                    code: false,
                    installs: false,
                    in_a_project,
                    listens,
                    service,
                    watched: vec![],
                    not_watched: vec![],
                    print: seen.print(),
                    seen,
                });
            }
        };
        let (mut watched, mut not_watched, mut files) = (vec![], vec![], vec![]);
        let (mut program, mut code) = (None::<PathBuf>, false);
        let own = if self.in_project { folders } else { &[] };
        // For a project that comes later: only what stands with its full path.
        let nowhere = PathBuf::from(NOWHERE);
        for folder in own.iter().chain([&nowhere]) {
            let is_last = *folder == nowhere;
            let read = match Command::read(
                &words,
                folder,
                places.path,
                places.endings,
                &RandomState::new(),
            ) {
                // A program with a path from the folder of the project.
                Err(_) if is_last && program.is_some() => break,
                read => read?,
            };
            // A bare name is not to lead into a project, where a session can put a program.
            if !Path::new(&words[0]).is_absolute()
                && !words[0].contains(['\\', '/'])
                && folders.iter().any(|own| command::is_inside(&read.program, own))
            {
                return Err(McpTrouble::NoProgram(command::readable(&words[0])));
            }
            code |= read.code;
            if !(is_last && program.is_some()) {
                let is_file = |name: &str| command::is_file(name, folder);
                match script::missing(&command::stem(&read.program), &words[1..], is_file) {
                    None => {}
                    Some(script::Fault::NoFile(name)) => {
                        return Err(McpTrouble::NoScript(command::readable(&name)));
                    }
                    Some(script::Fault::Option(name)) => {
                        return Err(McpTrouble::BadOption(command::readable(&name)));
                    }
                }
            }
            let mut here: Vec<SeenFile> = vec![];
            for (name, path) in read.files.iter().map(|file| (&file.name, file.path())) {
                let names = if is_data(path) {
                    &mut not_watched
                } else {
                    if !here.iter().any(|file| file.path == path) {
                        here.push(SeenFile::of(path));
                    }
                    &mut watched
                };
                if !names.contains(name) {
                    names.push(name.clone());
                }
            }
            files.push((folder.clone(), here));
            // A relative path of a program is another one in each project.
            if program.as_ref().is_some_and(|before| *before != read.program) {
                return Err(McpTrouble::NoProgram(command::readable(&words[0])));
            }
            program = Some(read.program);
        }
        let program = program.ok_or(McpTrouble::Windows)?;
        let stem = program.file_stem().unwrap_or_default().to_string_lossy().to_lowercase();
        if stem == "cmd" {
            return Err(McpTrouble::ThroughCmd);
        }
        code |= fetch::is_code_in_container(&stem, &words[1..]);
        // uv takes what it is to install from the folder into which the line leads, and it looks for that in the
        // folders above too. One that is not there yet counts as not there: when it comes it is a change.
        if let Some(own) = fetch::in_a_folder(&stem, &words[1..]) {
            let folders = Path::new(&own.folder).ancestors();
            for path in folders.flat_map(|folder| SETTINGS.map(|name| folder.join(name))) {
                if path.is_file() {
                    watched.push(path.to_string_lossy().into_owned());
                }
                let here = &mut files.last_mut().ok_or(McpTrouble::Windows)?.1;
                if !here.iter().any(|file| file.path == path) {
                    here.push(SeenFile::of(&path));
                }
            }
        }
        let first = own.first().unwrap_or(&nowhere);
        let is_file = |name: &str| command::is_file(name, first);
        let fetches = match fetch::of(&stem, &words[1..], self.in_project, is_file) {
            fetch::Fetch::Nothing => None,
            fetch::Fetch::Option(name) => {
                return Err(McpTrouble::BadOption(command::readable(&name)));
            }
            fetch::Fetch::Runs(what) => {
                return Err(McpTrouble::RunsAFolder(command::readable(&what)));
            }
            fetch::Fetch::NoFile(name) => return Err(McpTrouble::NoScript(name)),
            fetch::Fetch::Exact(what) => Some(what),
            fetch::Fetch::NoVersion(what) => return Err(McpTrouble::NoVersion(what)),
            fetch::Fetch::Unclear => return Err(McpTrouble::Unclear),
        };
        if self.in_project && fetches.is_some() {
            return Err(McpTrouble::FetchesInProject);
        }
        let line = std::iter::once(command::pieces(&program.to_string_lossy()))
            .chain(words[1..].iter().map(|word| command::pieces(word)))
            .collect();
        let installs = fetch::installs(&stem, &words[1..]);
        let in_a_project = self.in_project || lies_in(&program, &words[1..], places.projects);
        let server = Self { way: McpWay::Program(words), ..self.clone() };
        let seen = SeenServer { number, server, program: Some(program), files };
        let print = seen.print();
        Ok(McpLook {
            line,
            fetches,
            code,
            installs,
            in_a_project,
            listens: None,
            service: None,
            watched,
            not_watched,
            print,
            seen,
        })
    }

    /// The address, when its key goes to a program of this computer. There no certificate says who that is.
    fn address_of_its_key(&self) -> Option<desk_web::Address> {
        match &self.way {
            McpWay::Address(address) if self.key.is_some() => {
                desk_web::Address::of(address).filter(|own| own.port_here().is_some())
            }
            _ => None,
        }
    }

    /// Whether its key goes to a program of this computer.
    pub(crate) fn has_a_key_here(&self) -> bool {
        self.address_of_its_key().is_some()
    }

    /// Before a start in this project. `mark`: what his "yes" has left.
    pub fn seen(
        &self,
        number: i64,
        mark: Option<&[u8]>,
        folder: &Path,
        places: McpPlaces,
    ) -> McpSeen {
        let Some(kept) = mark.and_then(SeenServer::open) else { return McpSeen::Never };
        // Who listens at an address is looked at before each request: when nobody does nothing has changed.
        if let McpWay::Address(_) = self.way {
            let same = kept.number == number
                && kept.server == *self
                && kept.program.is_some() == self.has_a_key_here();
            return if same { McpSeen::Yes } else { McpSeen::Changed };
        }
        // Without the project nothing in the line counts from it, so nothing there is looked at either.
        let folders = if self.in_project { vec![folder.to_owned()] } else { vec![] };
        let Ok(look) = self.look(number, &folders, places) else {
            return McpSeen::Changed;
        };
        let now = look.seen;
        let of = |seen: &SeenServer, folder: &Path| {
            seen.files.iter().find(|(own, _)| own == folder).map(|(_, files)| files.clone())
        };
        let own = if self.in_project { folder } else { Path::new(NOWHERE) };
        // Both ways: also one that is gone. In its place the program could take another. Of a project that came
        // later he has seen what stands with its full path, and nothing more may be there.
        let before = of(&kept, own).or_else(|| of(&kept, Path::new(NOWHERE)));
        let same = kept.number == number
            && kept.server == now.server
            && kept.program == now.program
            && before.is_some()
            && before == of(&now, own);
        if same { McpSeen::Yes } else { McpSeen::Changed }
    }
}

/// The program that he saw listening at its address, out of the mark.
pub(crate) fn listener_in(mark: &[u8]) -> Option<PathBuf> {
    SeenServer::open(mark)?.program
}

/// Whether the program, a file or a folder of the line is in one of these folders. Also where the path stands inside
/// a word, as in `-v C:\proj:/app`, and where it is written by another name of the same folder.
fn lies_in(program: &Path, words: &[String], projects: &[PathBuf]) -> bool {
    let small = |text: &str| text.to_lowercase().replace('/', "\\");
    let real = |path: &Path| path.canonicalize().ok();
    let parts = words
        .iter()
        .flat_map(|word| [Some(word.as_str()), word.split_once('=').map(|(_, own)| own)]);
    let paths = parts.flatten().map(|part| Path::new(part.trim_start_matches('@')));
    let paths: Vec<PathBuf> = std::iter::once(program)
        .chain(paths)
        .filter(|path| path.is_absolute())
        .filter_map(real)
        .collect();
    let texts: Vec<String> =
        words.iter().map(|word| small(word)).chain([small(&program.to_string_lossy())]).collect();
    projects.iter().any(|project| {
        let name = small(&project.to_string_lossy());
        let name = name.trim_end_matches('\\');
        let ends = |rest: &str| {
            rest.chars().next().is_none_or(|c| !(c.is_alphanumeric() || " -_.()".contains(c)))
        };
        let is_named = |text: &String| {
            !name.is_empty()
                && text.match_indices(name).any(|(at, _)| ends(&text[at + name.len()..]))
        };
        texts.iter().any(is_named)
            || real(project)
                .is_some_and(|own| paths.iter().any(|path| command::is_inside(path, &own)))
    })
}

/// Whether a server writes in it while it works.
pub(crate) fn is_data(path: &Path) -> bool {
    let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    DATA.contains(&ending.as_str())
}

/// What would change how the program of a server runs, or where it is looked for.
fn is_of_the_system(variable: &str) -> bool {
    const NAMES: [&str; 14] = [
        "PATH",
        "PATHEXT",
        "COMSPEC",
        "SYSTEMROOT",
        "WINDIR",
        "TEMP",
        "TMP",
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "NODE_OPTIONS",
        "PYTHONPATH",
        "PYTHONSTARTUP",
        "HOME",
    ];
    NAMES.iter().any(|name| variable.eq_ignore_ascii_case(name))
}

impl McpKey {
    fn check_header(&self) -> Result<(), McpTrouble> {
        // Those by which the request itself is carried, and those of the protocol.
        const OURS: [&str; 9] = [
            "host",
            "connection",
            "content-length",
            "content-type",
            "transfer-encoding",
            "accept",
            "upgrade",
            "te",
            "trailer",
        ];
        let name = self.into.to_ascii_lowercase();
        let sign = |c: char| c.is_ascii_alphanumeric() || "-_".contains(c);
        let good = !name.is_empty()
            && name.len() <= 100
            && name.chars().all(sign)
            && !OURS.contains(&name.as_str())
            && !name.starts_with("mcp-")
            && !name.starts_with("proxy-");
        if good { Ok(()) } else { Err(McpTrouble::BadHeader(command::readable(&self.into))) }
    }
}

/// Where it does not start in the project, nothing in its line may count from there.
fn with_full_paths(words: &[String], folders: &[PathBuf]) -> Result<Vec<String>, McpTrouble> {
    let stem = command::stem(Path::new(words.first().map_or("", String::as_str)));
    if let Some(own) = fetch::in_a_folder(&stem, words.get(1..).unwrap_or_default()) {
        return in_its_folder(words, own, folders);
    }
    let one = |(at, word): (usize, &String)| {
        // A bare name of a program is looked for in PATH, and never here.
        if at == 0 && !word.contains(['\\', '/']) {
            return Ok(word.clone());
        }
        if at == 0 && !Path::new(word).is_absolute() {
            let [folder] = folders else {
                return Err(McpTrouble::NotFull(command::readable(word)));
            };
            let full = command::plain(&folder.join(word)).ok_or(McpTrouble::Windows)?;
            return Ok(full.to_string_lossy().into_owned());
        }
        let mut found = folders.iter().filter_map(|folder| command::from_folder(word, folder));
        match found.next() {
            None => Ok(word.clone()),
            Some(full) if folders.len() == 1 => Ok(full),
            Some(_) => Err(McpTrouble::NotFull(command::readable(word))),
        }
    };
    words.iter().enumerate().map(one).collect()
}

/// `uv --directory D run file …`: from there on every name counts from D, so it is written with its full path. The
/// program itself is one of PATH or with its full path.
fn in_its_folder(
    words: &[String],
    own: fetch::InFolder,
    folders: &[PathBuf],
) -> Result<Vec<String>, McpTrouble> {
    let not_full = |name: &str| Err(McpTrouble::NotFull(command::readable(name)));
    let program = &words[0];
    if program.contains(['\\', '/']) && !Path::new(program).is_absolute() {
        return not_full(program);
    }
    let folder = match folders {
        _ if Path::new(&own.folder).is_absolute() => PathBuf::from(&own.folder),
        [folder] => folder.join(&own.folder),
        _ => return not_full(&own.folder),
    };
    let folder = command::plain(&folder).ok_or(McpTrouble::Windows)?;
    let mut all = words.to_vec();
    all[own.at + 1] = format!("{}{}", own.begins, folder.display());
    for word in all.iter_mut().skip(own.rest + 1) {
        if let Some(full) = command::from_folder(word, &folder) {
            *word = full;
        }
    }
    Ok(all)
}

impl McpLook {
    /// To be kept beside the mark.
    pub fn server(&self) -> &McpServer {
        &self.seen.server
    }

    /// Whether both are of the same server as it is on the disk, whatever its number.
    pub fn is_the_same(&self, other: &Self) -> bool {
        let of = |look: &Self| SeenServer { number: 0, ..look.seen.clone() };
        of(self) == of(other)
    }

    /// His "yes" for exactly this. To be kept beside the server.
    pub fn mark(&self) -> Result<Vec<u8>, McpTrouble> {
        let clear = serde_json::to_vec(&self.seen).map_err(|_| McpTrouble::Windows)?;
        desk_secrets::seal(&clear, PURPOSE).map_err(|_| McpTrouble::Windows)
    }
}

impl SeenServer {
    fn open(mark: &[u8]) -> Option<Self> {
        serde_json::from_slice(&desk_secrets::unseal(mark, PURPOSE).ok()?).ok()
    }

    fn print(&self) -> String {
        let all = serde_json::to_vec(self).unwrap_or_default();
        hex(&Sha256::digest(&all))
    }
}

impl SeenFile {
    /// One that cannot be read is never the same as one that could.
    fn of(path: &Path) -> Self {
        let read = || -> io::Result<(u64, String)> {
            let mut file = File::open(path)?;
            let about = file.metadata()?;
            if about.len() > LONGEST_COMPARED {
                let at = about.modified()?.duration_since(UNIX_EPOCH).unwrap_or_default();
                return Ok((about.len(), format!("written {}", at.as_nanos())));
            }
            let (mut sum, mut part) = (Sha256::new(), vec![0; 64 * 1024]);
            loop {
                match file.read(&mut part)? {
                    0 => return Ok((about.len(), hex(&sum.finalize()))),
                    n => sum.update(&part[..n]),
                }
            }
        };
        let (size, what) = read().map_or((0, None), |(size, what)| (size, Some(what)));
        Self { path: path.to_owned(), size, what }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

impl From<Refusal> for McpTrouble {
    fn from(why: Refusal) -> Self {
        match why {
            Refusal::NoProgram(name) => Self::NoProgram(command::readable(&name)),
            Refusal::NotAProgram(name) => Self::NotAProgram(command::readable(&name)),
            Refusal::SignsForCmd(signs) => Self::SignsForCmd(signs),
            Refusal::CannotBeRead(
                Unreadable::Sign(_) | Unreadable::Encoded | Unreadable::TooLong,
            ) => Self::CannotBeRead,
            _ => Self::Windows,
        }
    }
}

/// A line as he pastes it, into the program and its arguments: parted at spaces, and what stands between
/// quotation marks is one. A `\` is only a `\`. `None`: a quotation mark is not closed.
pub fn words_of(line: &str) -> Option<Vec<String>> {
    let (mut all, mut word, mut quote) = (vec![], None::<String>, None);
    for sign in line.trim().chars() {
        match (quote, sign) {
            (Some(open), sign) if sign == open => quote = None,
            (None, '"' | '\'') => {
                quote = Some(sign);
                word.get_or_insert_default();
            }
            (None, sign) if sign.is_whitespace() => all.extend(word.take()),
            (_, sign) => word.get_or_insert_default().push(sign),
        }
    }
    all.extend(word);
    quote.is_none().then_some(all)
}

/// The words as one line, for the form: [`words_of`] gives the same words back.
pub fn line_of(words: &[String]) -> String {
    let quoted = |word: &String| {
        let plain = |c: char| !c.is_whitespace() && c != '"' && c != '\'';
        if !word.is_empty() && word.chars().all(plain) {
            return word.clone();
        }
        // A quotation mark of one kind stands between two of the other.
        let parts = word.split('"').map(|part| match part {
            "" => String::new(),
            part => format!("\"{part}\""),
        });
        let whole = parts.collect::<Vec<_>>().join("'\"'");
        if whole.is_empty() { "\"\"".into() } else { whole }
    };
    words.iter().map(quoted).collect::<Vec<_>>().join(" ")
}

/// A short name for the clients out of the one that he wrote, not taken by another.
pub fn short_of(name: &str, taken: &[&str]) -> String {
    const LETTERS: [(&str, &str); 30] = [
        ("а", "a"),
        ("б", "b"),
        ("в", "v"),
        ("г", "g"),
        ("д", "d"),
        ("е", "e"),
        ("ж", "zh"),
        ("з", "z"),
        ("и", "i"),
        ("й", "y"),
        ("к", "k"),
        ("л", "l"),
        ("м", "m"),
        ("н", "n"),
        ("о", "o"),
        ("п", "p"),
        ("р", "r"),
        ("с", "s"),
        ("т", "t"),
        ("у", "u"),
        ("ф", "f"),
        ("х", "h"),
        ("ц", "ts"),
        ("ч", "ch"),
        ("ш", "sh"),
        ("щ", "sht"),
        ("ъ", "a"),
        ("ь", "y"),
        ("ю", "yu"),
        ("я", "ya"),
    ];
    let mut short = String::new();
    for sign in name.to_lowercase().chars() {
        let latin = LETTERS.iter().find(|(letter, _)| letter.starts_with(sign)).map(|(_, l)| *l);
        match latin {
            Some(latin) => short.push_str(latin),
            None if sign.is_ascii_alphanumeric() => short.push(sign),
            None if !short.ends_with('-') => short.push('-'),
            None => {}
        }
    }
    let short: String = short.trim_matches('-').chars().take(LONGEST_SHORT - 3).collect();
    let short = Some(short.trim_matches('-')).filter(|short| !short.is_empty()).unwrap_or("server");
    let mut free = short.to_owned();
    for n in 2.. {
        if !taken.contains(&free.as_str()) {
            break;
        }
        free = format!("{short}-{n}");
    }
    free
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Place {
        _dir: tempfile::TempDir,
        project: PathBuf,
        other: PathBuf,
        path: String,
        projects: Vec<PathBuf>,
    }

    fn place() -> Place {
        let dir = tempfile::tempdir().unwrap();
        let [bin, project, other] = ["bin", "Магазин", "Други"].map(|name| {
            let folder = dir.path().join(name);
            fs::create_dir(&folder).unwrap();
            folder
        });
        for name in [
            "node.exe",
            "npx.cmd",
            "cmd.exe",
            "bash.exe",
            "uvx.exe",
            "uv.exe",
            "npm.cmd",
            "docker.exe",
        ] {
            fs::write(bin.join(name), name).unwrap();
        }
        fs::write(project.join("server.mjs"), "one").unwrap();
        let path = bin.to_string_lossy().into_owned();
        let projects = vec![project.clone(), other.clone()];
        Place { _dir: dir, project, other, path, projects }
    }

    impl Place {
        fn places(&self) -> McpPlaces<'_> {
            McpPlaces { path: &self.path, endings: ".COM;.EXE;.BAT;.CMD", projects: &self.projects }
        }

        fn look(&self, server: &McpServer) -> Result<McpLook, McpTrouble> {
            server.look(3, std::slice::from_ref(&self.project), self.places())
        }

        fn seen(&self, server: &McpServer, mark: &[u8]) -> McpSeen {
            server.seen(3, Some(mark), &self.project, self.places())
        }
    }

    fn server(words: &str) -> McpServer {
        McpServer {
            name: "Склад".into(),
            short: "sklad".into(),
            way: McpWay::Program(words_of(words).unwrap()),
            projects: Some(vec![Project { number: 1, folder: "C:\\Shop".into() }]),
            claude: true,
            codex: false,
            key: None,
            in_project: false,
        }
    }

    /// The same, in the folder of the project.
    fn there(words: &str) -> McpServer {
        McpServer { in_project: true, ..server(words) }
    }

    fn address(address: &str) -> McpServer {
        McpServer { way: McpWay::Address(address.into()), ..server("x") }
    }

    fn key(into: &str, bearer: bool) -> Option<McpKey> {
        Some(McpKey { secret: 5, into: into.into(), bearer })
    }

    #[test]
    fn only_what_he_has_seen_starts() {
        let p = place();
        let one = server("node server.mjs --read-only");
        assert_eq!(one.seen(3, None, &p.project, p.places()), McpSeen::Never);
        let look = p.look(&one).unwrap();
        let script = p.project.join("server.mjs").to_string_lossy().into_owned();
        assert_eq!(look.watched, ["node", &script]);
        let mark = look.mark().unwrap();
        // What is kept has the full path, and what he wrote is not it.
        assert_eq!(p.seen(&one, &mark), McpSeen::Changed);
        let one = look.server().clone();
        let words = ["node".into(), script, "--read-only".into()];
        assert_eq!(one.way, McpWay::Program(words.to_vec()));
        assert_eq!(p.seen(&one, &mark), McpSeen::Yes);
        // Kept as text and read again.
        let again = serde_json::from_str(&serde_json::to_string(&one).unwrap()).unwrap();
        assert_eq!(p.seen(&again, &mark), McpSeen::Yes);
        assert_eq!(one.seen(4, Some(&mark), &p.project, p.places()), McpSeen::Changed);

        for other in [
            McpServer { way: McpWay::Program(words[..2].to_vec()), ..one.clone() },
            McpServer { in_project: true, ..one.clone() },
            McpServer { projects: None, ..one.clone() },
            McpServer { codex: true, ..one.clone() },
            McpServer { key: key("SHOP_KEY", false), ..one.clone() },
        ] {
            assert_eq!(p.seen(&other, &mark), McpSeen::Changed, "{other:?}");
        }
    }

    #[test]
    fn a_changed_file_of_the_line_has_to_be_seen_again() {
        let p = place();
        let look = p.look(&server("node server.mjs")).unwrap();
        let (one, mark) = (look.server(), look.mark().unwrap());
        let script = p.project.join("server.mjs");
        fs::write(&script, "two").unwrap();
        assert_eq!(p.seen(one, &mark), McpSeen::Changed);
        fs::remove_file(&script).unwrap();
        assert_eq!(p.seen(one, &mark), McpSeen::Changed, "it is gone");
        fs::write(&script, "one").unwrap();
        assert_eq!(p.seen(one, &mark), McpSeen::Yes, "the same again");
        fs::write(Path::new(&p.path).join("node.exe"), "another").unwrap();
        assert_eq!(p.seen(one, &mark), McpSeen::Changed, "the program itself");
    }

    #[test]
    fn a_file_that_is_gone_is_missed_also_where_nothing_needs_it() {
        let p = place();
        let config = p.project.join("stock.json");
        for one in [
            server("node server.mjs --config stock.json"),
            there("node server.mjs --config stock.json"),
        ] {
            fs::write(&config, "{}").unwrap();
            let look = p.look(&one).unwrap();
            let mark = look.mark().unwrap();
            assert_eq!(p.seen(look.server(), &mark), McpSeen::Yes);
            // The program can take another one in its place.
            fs::remove_file(&config).unwrap();
            assert_eq!(p.seen(look.server(), &mark), McpSeen::Changed, "{one:?}");
        }
    }

    #[test]
    fn a_program_with_no_file_to_run_is_not_taken() {
        let p = place();
        fs::create_dir(p.project.join("build")).unwrap();
        for name in ["build/server.js", "server.js", "index.js"] {
            fs::write(p.project.join(name), "x").unwrap();
        }
        for (words, name) in
            [("node build/server", "build/server"), ("node server", "server"), ("node", "node")]
        {
            for one in [server(words), there(words)] {
                assert_eq!(p.look(&one).unwrap_err(), McpTrouble::NoScript(name.into()), "{one:?}");
            }
        }
        // Node takes `server.js` as soon as `server` is gone.
        fs::write(p.project.join("server"), "one").unwrap();
        let look = p.look(&there("node server")).unwrap();
        let mark = look.mark().unwrap();
        fs::remove_file(p.project.join("server")).unwrap();
        assert_eq!(p.seen(look.server(), &mark), McpSeen::Changed);
    }

    #[test]
    fn what_counts_from_the_project_is_shown_with_its_full_path() {
        let p = place();
        fs::create_dir(p.project.join("data")).unwrap();
        fs::write(p.project.join("stock.json"), "{}").unwrap();
        let one = server("node server.mjs --config=stock.json @stock.json . data/ data ../x");
        let look = p.look(&one).unwrap();
        let McpWay::Program(words) = &look.server().way else { panic!("a program") };
        let full = |name: &str| p.project.join(name).display().to_string();
        assert_eq!(words[1..3], [full("server.mjs"), format!("--config={}", full("stock.json"))]);
        assert_eq!(
            words[3..5],
            [format!("@{}", full("stock.json")), p.project.display().to_string()]
        );
        // A bare word may be a command, and what is not there is nothing.
        assert_eq!(words[5..], [full("data"), "data".into(), "../x".into()]);
        let shown: String = look.line[1].iter().map(|piece| piece.text.as_str()).collect();
        assert_eq!(shown, words[1]);

        let both = [p.project.clone(), p.other.clone()];
        let why = server("node server.mjs").look(3, &both, p.places()).unwrap_err();
        assert_eq!(why, McpTrouble::NotFull("server.mjs".into()));
    }

    #[test]
    fn a_line_that_leads_into_a_folder_is_watched_there() {
        let p = place();
        let away = p._dir.path().join("uv-server");
        fs::create_dir(&away).unwrap();
        for folder in [&p.project, &away] {
            fs::write(folder.join("server.py"), "one").unwrap();
        }
        fs::write(away.join("stock.json"), "{}").unwrap();
        fs::write(away.join("pyproject.toml"), "[project]").unwrap();
        let folder = away.display().to_string();
        // The file of that folder, and not the one with the same name in the project.
        let one =
            server(&format!("uv --directory \"{folder}\" run server.py --config stock.json x"));
        let look = p.look(&one).unwrap();
        let McpWay::Program(words) = &look.server().way else { panic!("a program") };
        let full = |name: &str| away.join(name).display().to_string();
        assert_eq!(
            words[1..],
            [
                "--directory",
                &folder,
                "run",
                &full("server.py"),
                "--config",
                &full("stock.json"),
                "x"
            ]
        );
        for name in ["server.py", "stock.json", "pyproject.toml"] {
            assert!(look.watched.contains(&full(name)), "{name}: {:?}", look.watched);
        }
        assert!(!look.watched.contains(&full("uv.lock")));
        assert!(look.installs && !look.in_a_project);
        let mark = look.mark().unwrap();
        assert_eq!(p.seen(look.server(), &mark), McpSeen::Yes);
        for name in ["server.py", "pyproject.toml"] {
            let before = fs::read(full(name)).unwrap();
            fs::write(full(name), "two").unwrap();
            assert_eq!(p.seen(look.server(), &mark), McpSeen::Changed, "{name}");
            fs::write(full(name), before).unwrap();
            assert_eq!(p.seen(look.server(), &mark), McpSeen::Yes, "{name}");
        }
        for name in SETTINGS.iter().filter(|name| **name != "pyproject.toml") {
            fs::write(full(name), "new").unwrap();
            assert_eq!(p.seen(look.server(), &mark), McpSeen::Changed, "{name} is new");
            fs::remove_file(full(name)).unwrap();
        }
        // uv looks in the folders above too.
        let above = p._dir.path().join("uv.toml");
        fs::write(&above, "new").unwrap();
        assert_eq!(p.seen(look.server(), &mark), McpSeen::Changed, "above it");
        fs::remove_file(above).unwrap();

        let refused = |words: &str| p.look(&server(words)).unwrap_err();
        let lead = format!("uv --directory \"{folder}\" run");
        assert_eq!(refused(&format!("{lead} server")), McpTrouble::NoScript("server".into()));
        assert_eq!(
            refused(&format!("{lead} mcp-server")),
            McpTrouble::NoScript("mcp-server".into())
        );
        for line in [
            format!("npm --prefix \"{folder}\" run mcp"),
            format!("npm --prefix \"{folder}\" exec --yes -- a@1.2.3"),
        ] {
            assert_eq!(refused(&line), McpTrouble::BadOption("--prefix".into()), "{line}");
        }
        // From the folder of the project it is a path like any other, and there it is told.
        let inside = p.look(&server("uv --directory . run server.py")).unwrap();
        assert!(inside.in_a_project);
        assert!(inside.watched.contains(&p.project.join("server.py").display().to_string()));
    }

    #[test]
    fn what_lies_in_any_project_is_told() {
        let p = place();
        let tool = p._dir.path().join("tool.mjs");
        fs::write(&tool, "x").unwrap();
        fs::create_dir(p.other.join("data")).unwrap();
        fs::write(p.other.join("own.exe"), "x").unwrap();
        let beside = PathBuf::from(format!("{}-стар", p.other.display()));
        fs::create_dir(&beside).unwrap();
        fs::write(beside.join("a.mjs"), "x").unwrap();
        let tells = |line: &str| {
            p.look(&server(line)).unwrap_or_else(|e| panic!("{line}: {e:?}")).in_a_project
        };
        let (tool, other) = (tool.display().to_string(), p.other.display().to_string());
        for line in [
            "node server.mjs".to_owned(),
            format!("\"{other}\\own.exe\""),
            format!("node \"{tool}\" \"--data={other}\\data\""),
            format!("node \"{tool}\" \"{}/data\"", other.replace('\\', "/").to_uppercase()),
            format!("docker.exe run -v \"{other}:/app\" a:1.2.3"),
        ] {
            if line.starts_with("docker") {
                fs::write(Path::new(&p.path).join("docker.exe"), "x").unwrap();
            }
            assert!(tells(&line), "{line}");
        }
        for line in [
            format!("node \"{tool}\""),
            format!("node \"{}\\a.mjs\"", beside.display()),
            "npx -y a@1.2.3".into(),
        ] {
            assert!(!tells(&line), "{line}");
        }
    }

    #[test]
    fn who_listens_on_this_computer_is_shown_and_kept_when_a_key_goes_there() {
        let p = place();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let number = port.local_addr().unwrap().port();
        let here = address(&format!("http://localhost:{number}/mcp"));
        let me = std::env::current_exe().unwrap().display().to_string();
        assert_eq!(p.look(&here).unwrap().listens, None, "no key goes there");
        let with_key = McpServer { key: key("Authorization", true), ..here };
        let look = p.look(&with_key).unwrap();
        assert!(look.listens.as_ref().unwrap().eq_ignore_ascii_case(&me), "{look:?}");
        let mark = look.mark().unwrap();
        assert_eq!(listener_in(&mark), look.listens.as_ref().map(PathBuf::from));
        drop(port);
        // That it does not run now is no change of what he has seen.
        assert_eq!(p.seen(&with_key, &mark), McpSeen::Yes);
        let nobody = McpTrouble::NobodyListens(number.to_string());
        assert_eq!(p.look(&with_key).unwrap_err(), nobody);
        let far = McpServer { key: key("Authorization", true), ..address("https://a.example/mcp") };
        assert_eq!(p.look(&far).unwrap().listens, None);
    }

    #[test]
    fn nothing_is_fetched_in_the_folder_of_a_project() {
        let p = place();
        let why = p.look(&there("npx -y supergateway@3.4.3")).unwrap_err();
        assert_eq!(why, McpTrouble::FetchesInProject);
    }

    #[test]
    fn the_same_line_in_another_project_may_name_another_file() {
        let p = place();
        let one = McpServer { projects: None, ..there("node server.mjs") };
        let mark = p.look(&one).unwrap().mark().unwrap();
        fs::write(p.other.join("server.mjs"), "planted").unwrap();
        assert_eq!(one.seen(3, Some(&mark), &p.other, p.places()), McpSeen::Changed);
        let both = one.look(3, &[p.project.clone(), p.other.clone()], p.places()).unwrap();
        let mark = both.mark().unwrap();
        for folder in [&p.project, &p.other] {
            assert_eq!(one.seen(3, Some(&mark), folder, p.places()), McpSeen::Yes);
        }
    }

    #[test]
    fn a_program_that_is_another_in_each_project_is_not_taken() {
        let p = place();
        for folder in [&p.project, &p.other] {
            fs::write(folder.join("own.exe"), "x").unwrap();
        }
        let folders = [p.project.clone(), p.other.clone()];
        for (one, why) in [
            (server(".\\own.exe"), McpTrouble::NotFull(".\\own.exe".into())),
            (there(".\\own.exe"), McpTrouble::NoProgram(".\\own.exe".into())),
        ] {
            assert!(p.look(&one).is_ok());
            assert_eq!(one.look(3, &folders, p.places()).unwrap_err(), why);
        }
    }

    #[test]
    fn the_data_of_a_server_may_change() {
        let p = place();
        fs::write(p.project.join("stock.sqlite"), "1").unwrap();
        let one = server("node server.mjs --db=stock.sqlite");
        let look = p.look(&one).unwrap();
        assert_eq!(look.not_watched, [p.project.join("stock.sqlite").to_string_lossy()]);
        let mark = look.mark().unwrap();
        fs::write(p.project.join("stock.sqlite"), "2").unwrap();
        assert_eq!(p.seen(look.server(), &mark), McpSeen::Yes);
    }

    #[test]
    fn a_mark_that_somebody_wrote_is_none() {
        let p = place();
        let one = server("node server.mjs");
        let look = p.look(&one).unwrap();
        for mark in [&b""[..], b"made up", &serde_json::to_vec(&look.seen).unwrap()] {
            assert_eq!(p.seen(&one, mark), McpSeen::Never);
        }
        let of_another = desk_secrets::seal(&serde_json::to_vec(&look.seen).unwrap(), "x").unwrap();
        assert_eq!(p.seen(&one, &of_another), McpSeen::Never);
    }

    #[test]
    fn the_print_is_of_all_that_he_sees() {
        let p = place();
        let first = p.look(&server("node server.mjs")).unwrap().print;
        assert_eq!(first, p.look(&server("node server.mjs")).unwrap().print);
        assert_ne!(first, p.look(&server("node server.mjs -x")).unwrap().print);
        fs::write(p.project.join("server.mjs"), "two").unwrap();
        assert_ne!(first, p.look(&server("node server.mjs")).unwrap().print);
    }

    #[test]
    fn what_is_fetched_needs_an_exact_version() {
        let p = place();
        let look = p.look(&server("npx -y supergateway@3.4.3")).unwrap();
        assert_eq!(look.fetches.as_deref(), Some("supergateway@3.4.3"));
        let refused = |words: &str| p.look(&server(words)).unwrap_err();
        assert_eq!(refused("npx -y supergateway"), McpTrouble::NoVersion("supergateway".into()));
        assert_eq!(refused("NPX.CMD a@latest"), McpTrouble::NoVersion("a@latest".into()));
        assert_eq!(refused("uvx --with"), McpTrouble::Unclear);
        assert_eq!(refused("uvx --index a a==1.2.3"), McpTrouble::BadOption("--index".into()));
        assert_eq!(refused("node --unknown server.mjs"), McpTrouble::BadOption("--unknown".into()));
        assert_eq!(refused("npm run mcp"), McpTrouble::RunsAFolder("npm run".into()));
        assert!(p.look(&there("npm run mcp")).is_ok());
        assert_eq!(refused("cmd /c npx -y a"), McpTrouble::ThroughCmd);
        assert_eq!(refused("npx a@1.2.3 %PATH%"), McpTrouble::SignsForCmd("%".into()));
        assert_eq!(refused("nothing"), McpTrouble::NoProgram("nothing".into()));
        assert_eq!(refused("node a\u{202e}b"), McpTrouble::CannotBeRead);
        assert!(p.look(&server("bash -c \"npx a\"")).unwrap().code, "a shell is told to him");
    }

    #[test]
    fn a_shell_in_a_container_is_told_as_one_of_this_computer() {
        let p = place();
        let code = |words: &str| p.look(&server(words)).unwrap().code;
        for words in [
            "docker exec box sh -c \"npm exec -y a\"",
            "docker exec -i box sh -c \"pnpm dlx a\"",
            "docker exec box /bin/bash -c \"true;run -y a\"",
            "docker exec box ash server",
            "docker exec box python3 -c code",
            "docker run -i a/b:1.2.3 sh -c \"npm exec -y a\"",
            "docker run -i --entrypoint=sh a/b:1.2.3 server",
            "docker run -i --entrypoint sh a/b:1.2.3 server",
        ] {
            assert!(code(words), "{words}");
        }
        for words in [
            "docker exec -i -e KEY box server --stdio",
            "docker exec box node server.js",
            "docker run -i --rm -e KEY a/b:1.2.3 stdio",
            "node server.mjs sh",
        ] {
            assert!(!code(words), "{words}");
        }
    }

    #[test]
    fn a_planted_program_in_the_project_is_not_taken() {
        let p = place();
        fs::write(p.project.join("uvx.exe"), "planted").unwrap();
        let look = p.look(&server("uvx a==1.2.3")).unwrap();
        assert!(look.seen.program.unwrap().starts_with(&p.path));
    }

    #[test]
    fn a_server_that_cannot_be_is_refused_with_its_reason() {
        let good = server("node x");
        let same = McpServer { name: "СКЛАД ".into(), short: "other".into(), ..good.clone() };
        let short = McpServer { name: "Друг".into(), ..good.clone() };
        assert_eq!(good.check(&[]), Ok(()));
        assert_eq!(good.check(&[&same]), Err(McpTrouble::NameTaken));
        assert_eq!(good.check(&[&short]), Err(McpTrouble::ShortTaken));
        let with = |change: fn(&mut McpServer)| {
            let mut one = good.clone();
            change(&mut one);
            one.check(&[]).unwrap_err()
        };
        assert_eq!(with(|s| s.name = " ".into()), McpTrouble::NoName);
        assert_eq!(with(|s| s.name = "a\u{202e}b".into()), McpTrouble::NoName);
        for short in ["", "Склад", "a b", "-a", "a_b", "abcdefghijklmnopqrstuvwxyz"] {
            let one = McpServer { short: short.into(), ..good.clone() };
            assert_eq!(one.check(&[]), Err(McpTrouble::BadShort), "{short}");
        }
        assert_eq!(with(|s| s.claude = false), McpTrouble::NoClient);
        assert_eq!(with(|s| s.projects = Some(vec![])), McpTrouble::NoProject);
    }

    #[test]
    fn a_key_goes_only_where_it_does_no_other_harm() {
        let program = |into: &str, bearer| McpServer { key: key(into, bearer), ..server("node x") };
        assert_eq!(program("SHOP_KEY", false).check(&[]), Ok(()));
        for bad in ["", "NODE_OPTIONS", "Path", "OPENAI_API_KEY", "PROJECT_DESK_SESSION"] {
            let why = program(bad, false).check(&[]);
            assert_eq!(why, Err(McpTrouble::BadVariable(bad.into())));
        }
        assert!(program("SHOP_KEY", true).check(&[]).is_err());

        let n8n = "https://n8n.example.com/mcp-server/http";
        let to = |into: &str, bearer| McpServer { key: key(into, bearer), ..address(n8n) };
        assert_eq!(to("Authorization", true).check(&[]), Ok(()));
        assert_eq!(to("X-N8N-Key", false).check(&[]), Ok(()));
        for bad in ["", "Host", "Content-Length", "Mcp-Session-Id", "a b", "a:b", "x\r\ny"] {
            assert!(matches!(to(bad, false).check(&[]), Err(McpTrouble::BadHeader(_))), "{bad}");
        }
        let plain = address("http://192.168.1.5:5678/mcp");
        assert_eq!(plain.check(&[]), Err(McpTrouble::OpenAddress));
    }

    #[test]
    fn an_address_is_seen_as_a_whole_too() {
        let p = place();
        let one = address("https://n8n.example.com/mcp/4f");
        let mark = p.look(&one).unwrap().mark().unwrap();
        assert_eq!(p.seen(&one, &mark), McpSeen::Yes);
        assert_eq!(p.seen(&address("https://n8n.example.org/mcp/4f"), &mark), McpSeen::Changed);
    }

    #[test]
    fn it_is_for_its_project_and_its_client() {
        let shop = Project { number: 1, folder: "C:\\Shop".into() };
        let moved = Project { number: 1, folder: "C:\\Other".into() };
        let one = server("node x");
        assert!(one.is_for(&shop, false) && !one.is_for(&shop, true) && !one.is_for(&moved, false));
        assert!(McpServer { projects: None, ..one.clone() }.is_for(&moved, false));
        assert_eq!(one.for_clients(), "desk-sklad");
    }

    #[test]
    fn a_line_is_parted_as_he_reads_it() {
        assert_eq!(
            words_of(r#" "C:\Program Files\node.exe"  a\b --x="1 2" '' "#).unwrap(),
            [r"C:\Program Files\node.exe", r"a\b", "--x=1 2", ""]
        );
        assert_eq!(words_of("a \"b"), None);
        assert_eq!(words_of("  "), Some(vec![]));
        for words in [&["a", "b c", "", "d\\"][..], &["it's", "\"", "a\"b 'c'", "--x=1 2"]] {
            let words: Vec<String> = words.iter().map(|word| (*word).into()).collect();
            assert_eq!(words_of(&line_of(&words)).unwrap(), words, "{}", line_of(&words));
        }
    }

    #[test]
    fn a_short_name_comes_out_of_any_name() {
        assert_eq!(short_of("Склад на магазина", &[]), "sklad-na-magazina");
        assert_eq!(short_of("n8n (работа)", &["n8n-rabota"]), "n8n-rabota-2");
        assert_eq!(short_of("名前", &[]), "server");
        let long = short_of(&"щъркел ".repeat(9), &[]);
        assert!(long.len() <= LONGEST_SHORT - 3, "{long}");
    }
}
