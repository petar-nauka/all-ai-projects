//! The MCP servers for the page: the list, what one would run, and his "yes" for exactly that. Nothing is
//! started here. The window keeps the list in its database, as the choices for the helpers.

use crate::desk::lock;
use crate::helpers::KeyName;
use desk_secret_use::{
    McpKept, McpKey, McpLook, McpPlaces, McpSeen, McpServer, McpTrouble, McpWay, line_of, short_of,
    words_of,
};
use desk_secrets::{For, Project, Store};
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// One in the place where they are kept: as a text, with what his "yes" has left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptServer {
    pub number: i64,
    pub server: String,
    pub mark: Vec<u8>,
}

/// Each call in one step: after a sudden end the old one is there or the new one.
pub trait KeepsServers: Send + Sync {
    /// In the order in which they were added.
    fn all(&self) -> io::Result<Vec<KeptServer>>;
    /// A number for a new one, that no other has had.
    fn next(&self) -> io::Result<i64>;
    /// In place of the one with the same number.
    fn put(&self, server: &KeptServer) -> io::Result<()>;
    fn remove(&self, number: i64) -> io::Result<()>;
}

/// Until the program ends, for a trial and a test.
#[derive(Default)]
pub struct ServersInMemory(Mutex<(i64, Vec<KeptServer>)>);

impl KeepsServers for ServersInMemory {
    fn all(&self) -> io::Result<Vec<KeptServer>> {
        Ok(lock(&self.0).1.clone())
    }

    fn next(&self) -> io::Result<i64> {
        let mut own = lock(&self.0);
        own.0 += 1;
        Ok(own.0)
    }

    fn put(&self, server: &KeptServer) -> io::Result<()> {
        let own = &mut lock(&self.0).1;
        match own.iter_mut().find(|one| one.number == server.number) {
            Some(before) => *before = server.clone(),
            None => own.push(server.clone()),
        }
        Ok(())
    }

    fn remove(&self, number: i64) -> io::Result<()> {
        lock(&self.0).1.retain(|one| one.number != number);
        Ok(())
    }
}

/// A project as the window knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KnownProject {
    #[serde(flatten)]
    pub project: Project,
    pub name: String,
}

/// What stands in the form. A program is one line, as he pasted it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerDraft {
    pub name: String,
    pub short: String,
    /// The line of a program, or an address.
    pub line: String,
    pub address: bool,
    pub all: bool,
    pub projects: Vec<Project>,
    pub claude: bool,
    pub codex: bool,
    pub key: Option<McpKey>,
    /// It works in the folder of the project. Not for an address.
    pub in_project: bool,
}

/// Why a server is not kept, or why it would not start now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "more")]
pub enum ServerTrouble {
    /// Of the server itself.
    Server(McpTrouble),
    /// A quotation mark that is not closed.
    BadLine,
    /// The key is gone, or is not for each project of the server.
    NoKey,
    /// It was removed meanwhile.
    Gone,
    Disk,
}

impl From<McpTrouble> for ServerTrouble {
    fn from(why: McpTrouble) -> Self {
        Self::Server(why)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRow {
    pub number: i64,
    pub server: ServerDraft,
    pub key_name: Option<String>,
    pub seen: McpSeen,
    pub trouble: Option<ServerTrouble>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServersPage {
    pub servers: Vec<ServerRow>,
    /// So many that stand in the list and cannot be read. They do not start.
    pub damaged: usize,
    pub projects: Vec<KnownProject>,
    pub keys: Vec<KeyOf>,
}

/// A key and for whom it is, so that the page offers only what fits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyOf {
    #[serde(flatten)]
    pub key: KeyName,
    pub all: bool,
    pub projects: Vec<Project>,
}

/// What a session of Claude Code gets at a start.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AtStart {
    pub goes: Vec<(i64, McpServer)>,
    /// The names of those that are for it and do not go: not seen by him, or changed since.
    pub stays: Vec<String>,
}

type Variables = Arc<dyn Fn() -> Vec<(OsString, OsString)> + Send + Sync>;
type Projects = Arc<dyn Fn() -> Vec<KnownProject> + Send + Sync>;

#[derive(Clone)]
pub struct Servers {
    place: Arc<dyn KeepsServers>,
    variables: Variables,
    projects: Projects,
    /// Held while the list is read and written anew.
    alone: Arc<Mutex<()>>,
}

impl Servers {
    /// `variables`: the clean ones of the window, as for a command with a key: in their PATH the programs are
    /// looked for.
    pub fn at(
        place: Arc<dyn KeepsServers>,
        variables: impl Fn() -> Vec<(OsString, OsString)> + Send + Sync + 'static,
        projects: impl Fn() -> Vec<KnownProject> + Send + Sync + 'static,
    ) -> Self {
        Self {
            place,
            variables: Arc::new(variables),
            projects: Arc::new(projects),
            alone: Arc::default(),
        }
    }

    /// For [`Setup`](desk_secret_use::Setup): the list as it is at each start.
    pub fn setup(&self) -> Box<dyn Fn(i64) -> io::Result<Option<McpKept>> + Send + Sync> {
        let place = self.place.clone();
        Box::new(move |number| {
            let own = place.all()?.into_iter().find(|one| one.number == number);
            Ok(own.and_then(|own| Some((server_in(&own)?, own.mark))))
        })
    }

    pub fn page(&self, store: &Store) -> io::Result<ServersPage> {
        let kept = self.place.all()?;
        let (projects, secrets) = ((self.projects)(), store.list().unwrap_or_default());
        let (path, endings) = self.places();
        let whole = all_folders(&projects);
        let places = McpPlaces { path: &path, endings: &endings, projects: &whole };
        let read = kept.iter().filter_map(|one| Some((one, server_in(one)?)));
        let servers: Vec<ServerRow> = read
            .map(|(one, server)| {
                let key = server.key.as_ref();
                let entry = key.and_then(|key| secrets.iter().find(|s| s.number == key.secret));
                let folders = folders(&server, &projects);
                // Without a project of its own that is still here nothing can have changed.
                let looked = |folder| server.seen(one.number, Some(&one.mark), folder, places);
                let all: Vec<McpSeen> = folders.iter().map(|folder| looked(folder)).collect();
                let worst = |seen: McpSeen| all.contains(&seen).then_some(seen);
                let seen =
                    worst(McpSeen::Never).or(worst(McpSeen::Changed)).unwrap_or(McpSeen::Yes);
                let trouble = match seen {
                    McpSeen::Changed => {
                        server.look(one.number, &folders, places).err().map(ServerTrouble::from)
                    }
                    _ => None,
                };
                let no_key = has_key(&server, store).err();
                ServerRow {
                    number: one.number,
                    key_name: entry.map(|entry| entry.name.clone()),
                    server: draft_of(server),
                    seen,
                    trouble: trouble.or(no_key),
                }
            })
            .collect();
        let keys = secrets
            .into_iter()
            .map(|entry| KeyOf {
                key: KeyName { number: entry.number, name: entry.name, each_time: entry.ask },
                all: entry.projects == For::All,
                projects: match entry.projects {
                    For::Chosen(projects) => projects,
                    For::All => vec![],
                },
            })
            .collect();
        Ok(ServersPage { damaged: kept.len() - servers.len(), servers, projects, keys })
    }

    /// What it would run, for him to read. `number`: of one that is there.
    pub fn look(
        &self,
        store: &Store,
        number: Option<i64>,
        draft: ServerDraft,
    ) -> Result<McpLook, ServerTrouble> {
        self.ready(store, number.unwrap_or(0), draft)
    }

    /// His "yes" for what `look` has shown him: `print` is from there. If anything of it is another by now
    /// nothing is kept. `sure`: his second "yes", to a key for something in a project.
    pub fn keep(
        &self,
        store: &Store,
        number: Option<i64>,
        draft: ServerDraft,
        print: &str,
        sure: bool,
    ) -> Result<i64, ServerTrouble> {
        let _alone = lock(&self.alone);
        let look = self.ready(store, number.unwrap_or(0), draft.clone())?;
        if look.print != print {
            return Err(McpTrouble::Changed.into());
        }
        let server = look.server();
        if (server.in_project || look.in_a_project) && server.key.is_some() && !sure {
            return Err(McpTrouble::KeyInProject.into());
        }
        let number = match number {
            Some(number) if self.all()?.iter().any(|one| one.number == number) => number,
            Some(_) => return Err(ServerTrouble::Gone),
            None => self.place.next().map_err(|_| ServerTrouble::Disk)?,
        };
        // The mark holds the number too, and what it is of is held to be what he saw.
        let marked = self.ready(store, number, draft)?;
        if !marked.is_the_same(&look) {
            return Err(McpTrouble::Changed.into());
        }
        let mark = marked.mark()?;
        // With the full paths that he was shown.
        let server = serde_json::to_string(marked.server()).map_err(|_| ServerTrouble::Disk)?;
        self.place.put(&KeptServer { number, server, mark }).map_err(|_| ServerTrouble::Disk)?;
        Ok(number)
    }

    pub fn remove(&self, number: i64) -> Result<(), ServerTrouble> {
        let _alone = lock(&self.alone);
        self.place.remove(number).map_err(|_| ServerTrouble::Disk)
    }

    /// Those for the sessions of Claude Code in this project. `carried`: `desk-mcp` is there, without which only
    /// an address without a key can go.
    pub fn at_start(
        &self,
        store: &Store,
        project: &Project,
        codex: bool,
        carried: bool,
    ) -> AtStart {
        let (path, endings) = self.places();
        let places = McpPlaces { path: &path, endings: &endings, projects: &[] };
        let folder = PathBuf::from(&project.folder);
        let mut all = AtStart::default();
        for one in self.place.all().unwrap_or_default() {
            let Some(server) = server_in(&one).filter(|own| own.is_for(project, codex)) else {
                continue;
            };
            let can = carried || !server.is_carried();
            let seen = || server.seen(one.number, Some(&one.mark), &folder, places);
            if can && has_key(&server, store).is_ok() && seen() == McpSeen::Yes {
                all.goes.push((one.number, server));
            } else {
                all.stays.push(server.name);
            }
        }
        all
    }

    /// The numbers of those that go through `desk-mcp`, without a look at any file: each is looked at when it
    /// starts.
    pub fn carried_of(&self, project: &Project, codex: bool) -> Vec<i64> {
        let all = self.place.all().unwrap_or_default();
        let all = all.iter().filter_map(|one| Some((one.number, server_in(one)?)));
        all.filter(|(_, own)| own.is_for(project, codex) && own.is_carried())
            .map(|(number, _)| number)
            .collect()
    }

    /// A short name for a new one, free among the others.
    pub fn short(&self, name: &str) -> String {
        let all = self.all().unwrap_or_default();
        let servers: Vec<McpServer> = all.iter().filter_map(server_in).collect();
        short_of(name, &servers.iter().map(|one| one.short.as_str()).collect::<Vec<_>>())
    }

    fn all(&self) -> Result<Vec<KeptServer>, ServerTrouble> {
        self.place.all().map_err(|_| ServerTrouble::Disk)
    }

    fn places(&self) -> (String, String) {
        let variables = (self.variables)();
        let of = |name: &str| {
            let own = variables.iter().find(|(given, _)| given.eq_ignore_ascii_case(name));
            own.map(|(_, value)| value.to_string_lossy().into_owned()).unwrap_or_default()
        };
        (of("PATH"), of("PATHEXT"))
    }

    fn ready(
        &self,
        store: &Store,
        number: i64,
        draft: ServerDraft,
    ) -> Result<McpLook, ServerTrouble> {
        let server = server_of(draft)?;
        let others = self.all()?;
        let others: Vec<McpServer> =
            others.iter().filter(|one| one.number != number).filter_map(server_in).collect();
        server.check(&others.iter().collect::<Vec<_>>())?;
        has_key(&server, store)?;
        let (path, endings) = self.places();
        let known = (self.projects)();
        let (folders, projects) = (folders(&server, &known), all_folders(&known));
        let places = McpPlaces { path: &path, endings: &endings, projects: &projects };
        Ok(server.look(number, &folders, places)?)
    }
}

fn server_in(kept: &KeptServer) -> Option<McpServer> {
    serde_json::from_str(&kept.server).ok()
}

fn server_of(draft: ServerDraft) -> Result<McpServer, ServerTrouble> {
    let way = if draft.address {
        McpWay::Address(draft.line.trim().into())
    } else {
        McpWay::Program(words_of(&draft.line).ok_or(ServerTrouble::BadLine)?)
    };
    Ok(McpServer {
        name: draft.name.trim().into(),
        short: draft.short,
        way,
        projects: (!draft.all).then_some(draft.projects),
        claude: draft.claude,
        codex: draft.codex,
        key: draft.key,
        in_project: draft.in_project && !draft.address,
    })
}

fn draft_of(server: McpServer) -> ServerDraft {
    let (line, address) = match server.way {
        McpWay::Program(words) => (line_of(&words), false),
        McpWay::Address(address) => (address, true),
    };
    ServerDraft {
        name: server.name,
        short: server.short,
        line,
        address,
        all: server.projects.is_none(),
        projects: server.projects.unwrap_or_default(),
        claude: server.claude,
        codex: server.codex,
        key: server.key,
        in_project: server.in_project,
    }
}

/// Of the projects that the window still has.
fn folders(server: &McpServer, known: &[KnownProject]) -> Vec<PathBuf> {
    let is_of_it =
        |one: &&KnownProject| server.projects.as_ref().is_none_or(|own| own.contains(&one.project));
    known.iter().filter(is_of_it).map(|one| PathBuf::from(&one.project.folder)).collect()
}

fn all_folders(known: &[KnownProject]) -> Vec<PathBuf> {
    known.iter().map(|one| PathBuf::from(&one.project.folder)).collect()
}

/// A key for fewer projects than the server would be missing in the others.
fn has_key(server: &McpServer, store: &Store) -> Result<(), ServerTrouble> {
    let Some(key) = &server.key else { return Ok(()) };
    let all = store.list().map_err(|_| ServerTrouble::NoKey)?;
    let entry = all.iter().find(|entry| entry.number == key.secret);
    let fits = entry.is_some_and(|entry| match &server.projects {
        Some(projects) => projects.iter().all(|project| entry.is_for(project)),
        None => entry.projects == For::All,
    });
    if fits { Ok(()) } else { Err(ServerTrouble::NoKey) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_secrets::Hidden;
    use serde_json::json;
    use std::collections::BTreeSet;
    use std::fs;

    struct Place {
        dir: tempfile::TempDir,
        store: Store,
        kept: Arc<ServersInMemory>,
        servers: Servers,
        shop: Project,
        other: Project,
    }

    fn place() -> Place {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir(&bin).unwrap();
        for name in ["node.exe", "npx.cmd"] {
            fs::write(bin.join(name), name).unwrap();
        }
        let [shop, other] = [(1, "Магазин"), (2, "Списание")].map(|(number, name)| {
            let folder = dir.path().join(name);
            fs::create_dir(&folder).unwrap();
            Project { number, folder: folder.to_string_lossy().into_owned() }
        });
        fs::write(dir.path().join("Магазин").join("server.mjs"), "one").unwrap();
        let known = [(&shop, "Магазин"), (&other, "Списание")]
            .map(|(project, name)| KnownProject { project: project.clone(), name: name.into() });
        let variables =
            vec![("Path".into(), bin.into_os_string()), ("PATHEXT".into(), ".EXE;.CMD".into())];
        let kept = Arc::new(ServersInMemory::default());
        let servers = Servers::at(kept.clone(), move || variables.clone(), move || known.to_vec());
        Place { store: Store::at(dir.path()), dir, kept, servers, shop, other }
    }

    impl Place {
        fn draft(&self, line: &str) -> ServerDraft {
            ServerDraft {
                name: "Склад".into(),
                short: "sklad".into(),
                line: line.into(),
                address: false,
                all: false,
                projects: vec![self.shop.clone()],
                claude: true,
                codex: false,
                key: None,
                in_project: false,
            }
        }

        /// The same script from every project.
        fn full(&self) -> String {
            let script = self.dir.path().join("Магазин").join("server.mjs");
            format!("node \"{}\"", script.display())
        }

        fn keep(&self, number: Option<i64>, draft: &ServerDraft) -> Result<i64, ServerTrouble> {
            let look = self.servers.look(&self.store, number, draft.clone())?;
            self.servers.keep(&self.store, number, draft.clone(), &look.print, true)
        }

        fn rows(&self) -> Vec<ServerRow> {
            self.servers.page(&self.store).unwrap().servers
        }

        fn secret(&self, projects: For) -> i64 {
            let name = format!("Ключ {}", self.store.list().unwrap().len());
            let value = Hidden::new("example-key-not-real".into());
            self.store.add(&name, &value, projects, false).unwrap()
        }
    }

    #[test]
    fn what_he_has_seen_is_kept_as_it_was_shown() {
        let p = place();
        let draft = p.draft("node server.mjs --name \"Два склада\"");
        let number = p.keep(None, &draft).unwrap();
        let rows = p.rows();
        let script = p.dir.path().join("Магазин").join("server.mjs").display().to_string();
        let words = ["node".into(), script, "--name".into(), "Два склада".into()];
        let shown = ServerDraft { line: line_of(&words), ..draft };
        assert_eq!((rows[0].number, &rows[0].server), (number, &shown));
        assert_eq!((rows[0].seen.clone(), rows[0].trouble.clone()), (McpSeen::Yes, None));

        let changed = p.draft("node server.mjs");
        assert_eq!(p.keep(Some(number), &changed), Ok(number));
        assert_eq!(p.rows().len(), 1);
        assert_eq!(p.keep(None, &changed), Err(McpTrouble::NameTaken.into()));
        p.servers.remove(number).unwrap();
        assert_eq!(p.keep(Some(number), &changed), Err(ServerTrouble::Gone));
        assert!(p.keep(None, &changed).unwrap() > number, "no number is given twice");
    }

    #[test]
    fn a_yes_is_only_for_what_was_shown() {
        let p = place();
        let draft = p.draft("node server.mjs");
        let look = p.servers.look(&p.store, None, draft.clone()).unwrap();
        let script = p.dir.path().join("Магазин").join("server.mjs");
        fs::write(&script, "two").unwrap();
        let kept = p.servers.keep(&p.store, None, draft.clone(), &look.print, false);
        assert_eq!(kept, Err(McpTrouble::Changed.into()));
        let look = p.servers.look(&p.store, None, draft).unwrap();
        let other = p.draft("node server.mjs -x");
        let other = p.servers.keep(&p.store, None, other, &look.print, false);
        assert_eq!(other, Err(McpTrouble::Changed.into()));
        assert!(p.rows().is_empty());
    }

    #[test]
    fn a_key_in_the_folder_of_a_project_needs_a_second_yes() {
        let p = place();
        let secret = p.secret(For::All);
        let there = ServerDraft { in_project: true, ..p.draft("node server.mjs") };
        p.keep(None, &there).unwrap();
        assert_eq!(p.rows()[0].server, there, "the line stays as it is");
        let with_key = ServerDraft {
            key: Some(McpKey { secret, into: "SHOP_KEY".into(), bearer: false }),
            ..there
        };
        // Also when it starts elsewhere and only its script lies in a project, be it one of another.
        let only_script = ServerDraft { in_project: false, ..with_key.clone() };
        let others = ServerDraft { projects: vec![p.other.clone()], ..only_script.clone() };
        let others = ServerDraft { line: p.full(), ..others };
        for one in [with_key.clone(), only_script, others] {
            let look = p.servers.look(&p.store, Some(1), one.clone()).unwrap();
            assert!(look.in_a_project);
            let kept = p.servers.keep(&p.store, Some(1), one.clone(), &look.print, false);
            assert_eq!(kept, Err(McpTrouble::KeyInProject.into()));
            assert_eq!(p.rows()[0].server.key, None);
        }
        assert_eq!(p.keep(Some(1), &with_key), Ok(1));
        // Outside of all projects one "yes" is enough.
        let away = p.dir.path().join("tool.mjs");
        fs::write(&away, "x").unwrap();
        let away = ServerDraft {
            in_project: false,
            line: format!("node \"{}\"", away.display()),
            ..with_key
        };
        let look = p.servers.look(&p.store, Some(1), away.clone()).unwrap();
        assert_eq!(p.servers.keep(&p.store, Some(1), away, &look.print, false), Ok(1));
        // An address starts nowhere.
        let mut site = p.draft("https://a.example/mcp");
        (site.address, site.in_project) = (true, true);
        (site.name, site.short) = ("Сайт".into(), "site".into());
        p.keep(None, &site).unwrap();
        assert!(!p.rows()[1].server.in_project);
    }

    #[test]
    fn what_changes_outside_is_seen_in_the_list() {
        let p = place();
        let number = p.keep(None, &p.draft("node server.mjs")).unwrap();
        fs::write(p.dir.path().join("Магазин").join("server.mjs"), "two").unwrap();
        assert_eq!(
            (p.rows()[0].seen.clone(), p.rows()[0].trouble.clone()),
            (McpSeen::Changed, None)
        );
        assert_eq!(p.keep(Some(number), &p.draft("node server.mjs")), Ok(number));
        assert_eq!(p.rows()[0].seen, McpSeen::Yes);

        // The kept text itself, without his "yes".
        let mut own = p.kept.all().unwrap().remove(0);
        own.server = own.server.replace("server.mjs", "other.mjs");
        fs::write(p.dir.path().join("Магазин").join("other.mjs"), "x").unwrap();
        p.kept.put(&own).unwrap();
        assert_eq!(p.rows()[0].seen, McpSeen::Changed);
        p.kept.put(&KeptServer { mark: vec![1, 2], ..own.clone() }).unwrap();
        assert_eq!(p.rows()[0].seen, McpSeen::Never);
        p.kept.put(&KeptServer { server: "{".into(), ..own }).unwrap();
        let page = p.servers.page(&p.store).unwrap();
        assert_eq!((page.servers.len(), page.damaged), (0, 1));

        fs::remove_file(p.dir.path().join("bin").join("node.exe")).unwrap();
        let p2 = p.servers.look(&p.store, None, p.draft("node server.mjs"));
        assert_eq!(p2.unwrap_err(), McpTrouble::NoProgram("node".into()).into());
    }

    #[test]
    fn a_start_gets_what_he_has_seen_for_that_project() {
        let p = place();
        let names = |all: &AtStart| {
            let goes = all.goes.iter().map(|(_, one)| one.name.clone()).collect::<Vec<_>>();
            (goes, all.stays.clone())
        };
        let own = |name: &str, short: &str, change: &dyn Fn(&mut ServerDraft)| {
            let mut draft = p.draft(&p.full());
            (draft.name, draft.short) = (name.into(), short.into());
            change(&mut draft);
            p.keep(None, &draft).unwrap()
        };
        let stock = own("Склад", "sklad", &|_| {});
        own("Чужд", "chuzhd", &|d| d.projects = vec![p.other.clone()]);
        let codex = own("Codex", "codex", &|d| (d.claude, d.codex) = (false, true));
        own("Сайт", "site", &|d| (d.line, d.address) = ("https://a.example/mcp".into(), true));
        let secret = p.secret(For::All);
        let n8n = own("n8n", "n8n", &|d| {
            (d.line, d.address) = ("https://b.example/mcp".into(), true);
            d.key = Some(McpKey { secret, into: "Authorization".into(), bearer: true });
        });
        let at = |carried| p.servers.at_start(&p.store, &p.shop, false, carried);
        let list = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
        assert_eq!(names(&at(true)), (list(&["Склад", "Сайт", "n8n"]), list(&[])));
        assert_eq!(names(&at(false)), (list(&["Сайт"]), list(&["Склад", "n8n"])));
        assert_eq!(p.servers.carried_of(&p.shop, false), [stock, n8n]);
        assert_eq!(p.servers.carried_of(&p.shop, true), [codex]);
        assert_eq!(names(&p.servers.at_start(&p.store, &p.shop, true, true)).0, list(&["Codex"]));
        assert_eq!(p.servers.carried_of(&p.other, false).len(), 1);

        fs::write(p.dir.path().join("Магазин").join("server.mjs"), "two").unwrap();
        assert_eq!(names(&at(true)), (list(&["Сайт", "n8n"]), list(&["Склад"])));
        let (server, mark) = p.servers.setup()(stock).unwrap().unwrap();
        assert_eq!((server.name.as_str(), mark.is_empty()), ("Склад", false));
        assert!(p.servers.setup()(99).unwrap().is_none());
    }

    #[test]
    fn a_key_is_for_every_project_of_its_server() {
        let p = place();
        let key = |secret| Some(McpKey { secret, into: "SHOP_KEY".into(), bearer: false });
        let for_shop = p.secret(For::Chosen(vec![p.shop.clone()]));
        let for_all = p.secret(For::All);
        let one = |secret| ServerDraft { key: key(secret), ..p.draft(&p.full()) };
        let both =
            |secret| ServerDraft { projects: vec![p.shop.clone(), p.other.clone()], ..one(secret) };
        let all = |secret| ServerDraft { all: true, projects: vec![], ..one(secret) };
        assert_eq!(p.keep(None, &both(for_shop)), Err(ServerTrouble::NoKey));
        assert_eq!(p.keep(None, &all(for_shop)), Err(ServerTrouble::NoKey));
        assert_eq!(p.keep(None, &one(99)), Err(ServerTrouble::NoKey));
        let number = p.keep(None, &all(for_all)).unwrap();
        assert_eq!(p.keep(Some(number), &one(for_shop)), Ok(number));
        assert_eq!(p.rows()[0].key_name.as_deref(), Some("Ключ 0"));

        p.store.remove(for_shop).unwrap();
        let row = p.rows().remove(0);
        assert_eq!((row.key_name, row.trouble), (None, Some(ServerTrouble::NoKey)));
    }

    #[test]
    fn the_page_gets_the_names_that_it_knows() {
        let p = place();
        let key = p.secret(For::All);
        let draft = ServerDraft {
            key: Some(McpKey { secret: key, into: "SHOP_KEY".into(), bearer: false }),
            ..p.draft("node server.mjs")
        };
        p.keep(None, &draft).unwrap();
        let names = |value: &serde_json::Value| {
            value.as_object().unwrap().keys().cloned().collect::<BTreeSet<_>>()
        };
        let set = |line: &str| line.split(' ').map(String::from).collect::<BTreeSet<_>>();
        let page = serde_json::to_value(p.servers.page(&p.store).unwrap()).unwrap();
        assert_eq!(names(&page), set("servers damaged projects keys"));
        assert_eq!(names(&page["servers"][0]), set("number server keyName seen trouble"));
        let server = &page["servers"][0]["server"];
        let all = "name short line address all projects claude codex key inProject";
        assert_eq!(names(server), set(all));
        assert_eq!(names(&server["key"]), set("secret into bearer"));
        assert_eq!(names(&page["projects"][0]), set("number folder name"));
        assert_eq!(names(&page["keys"][0]), set("number name eachTime all projects"));
        assert_eq!(page["servers"][0]["seen"], "yes");
        let look = p.servers.look(&p.store, Some(1), draft).unwrap();
        let look = serde_json::to_value(look).unwrap();
        assert_eq!(
            names(&look),
            set("line fetches code installs inAProject listens service watched notWatched print")
        );
        assert_eq!(names(&look["line"][0][0]), set("text mixed"));
        let trouble = |why: ServerTrouble| serde_json::to_value(why).unwrap();
        assert_eq!(trouble(ServerTrouble::NoKey), json!({"kind": "noKey"}));
        assert_eq!(
            trouble(McpTrouble::NoVersion("a".into()).into()),
            json!({"kind": "server", "more": {"kind": "noVersion", "more": "a"}})
        );
        let given: ServerDraft = serde_json::from_value(server.clone()).unwrap();
        assert!(given.line.ends_with("server.mjs") && !given.in_project);
    }

    #[test]
    fn a_line_that_cannot_be_read_and_a_new_short_name() {
        let p = place();
        assert_eq!(p.keep(None, &p.draft("node \"a")), Err(ServerTrouble::BadLine));
        assert_eq!(p.servers.short("Склад"), "sklad");
        p.keep(None, &p.draft("node server.mjs")).unwrap();
        assert_eq!(p.servers.short("Склад"), "sklad-2");
    }
}
