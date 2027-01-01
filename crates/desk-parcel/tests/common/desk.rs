//! One of two made-up computers: its folders, and in the place of its database a list in memory.

use super::*;
use desk_parcel::{Brought, Change, Difference, Here, Refused, Rows, Since, Take, What, Write};

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub projects: BTreeMap<i64, (PathBuf, Project<i64>)>,
    pub next: (i64, i64),
    /// The database does not take it.
    pub refuses: bool,
    /// It does not open.
    pub is_away: bool,
}

impl Rows for Table {
    fn find(&mut self, folder: &Path) -> Result<Option<(i64, Vec<i64>)>, String> {
        if self.is_away {
            return Err("Базата я няма.".into());
        }
        let found = self.projects.iter().find(|(_, (f, _))| f == folder);
        Ok(found.map(|(id, (_, p))| (*id, p.sessions.iter().map(|s| s.id).collect())))
    }

    fn write(&mut self, what: &Write) -> Result<(i64, Vec<i64>), String> {
        if self.refuses {
            return Err("Базата отказа.".into());
        }
        let known = known();
        // One that waits has no name here.
        let here = |a: &Account| {
            let id = &what.accounts.iter().find(|(there, _)| there == a).expect("each is named").1;
            let known = id.as_ref().map(|id| known.iter().find(|k| k.id == *id).unwrap());
            known.map_or(account(&a.program, "чака"), |k| k.account.clone())
        };
        let first = self.next.1;
        let (project, added) = match &what.project {
            Change::New(new) => {
                assert!(self.find(&what.folder)?.is_none(), "written twice");
                let project = self.next.0;
                self.next.0 += 1;
                let mut rows = new.renamed(|place| Some(first + *place as i64)).unwrap();
                rows.account = here(&rows.account);
                rows.allowed = rows.allowed.iter().map(here).collect();
                self.projects.insert(project, (what.folder.clone(), rows));
                (project, new.sessions.len())
            }
            Change::Old { project, changed, added } => {
                let rows = &mut self.projects.get_mut(project).unwrap().1;
                for new in changed {
                    *rows.sessions.iter_mut().find(|s| s.id == new.id).unwrap() = new.clone();
                }
                let numbered = added.iter().map(|s| s.renamed(first + s.id as i64));
                rows.sessions.extend(numbered);
                (*project, added.len())
            }
        };
        self.next.1 += added as i64;
        let rows = &mut self.projects.get_mut(&project).unwrap().1;
        for session in rows.sessions.iter_mut().filter(|s| s.id >= first) {
            session.account = here(&session.account);
        }
        Ok((project, (first..self.next.1).collect()))
    }
}

pub struct Desk {
    pub place: Place,
    pub table: Table,
}

pub fn go(_: desk_parcel::Step) -> bool {
    true
}

impl Desk {
    /// The computer that has the project, with its history.
    pub fn first() -> Self {
        let place = Place::full().with_git();
        // A link of his is for other tests.
        fs::remove_dir(place.folder().join("връзка")).unwrap();
        let projects = [(1, (place.folder(), rows()))].into();
        Self { place, table: Table { projects, next: (3, 30), refuses: false, is_away: false } }
    }

    /// The one that has nothing yet, and other numbers.
    pub fn second() -> Self {
        let mut place = Place::empty("ВТОРИ");
        place.project = 5;
        Self {
            place,
            table: Table { projects: [].into(), next: (5, 40), refuses: false, is_away: false },
        }
    }

    /// Both, after the second one took the project.
    pub fn two() -> (Self, Self) {
        let (first, mut second) = (Self::first(), Self::second());
        let file = first.save();
        second.take(&file, |_| {}).unwrap();
        (first, second)
    }

    pub fn rows(&self) -> &Project<i64> {
        &self.table.projects[&self.place.project].1
    }

    pub fn session(&mut self, name: &str) -> &mut Session<i64> {
        let rows = &mut self.table.projects.get_mut(&self.place.project).unwrap().1;
        rows.sessions.iter_mut().find(|s| s.name == name).unwrap()
    }

    /// Where the text of a session is.
    pub fn at(&self, name: &str) -> String {
        let session = self.rows().sessions.iter().find(|s| s.name == name);
        format!("session-{}", session.unwrap_or_else(|| panic!("{name}")).id)
    }

    pub fn folder(&self) -> PathBuf {
        self.place.folder()
    }

    pub fn put(&self, file: &str, text: &str) {
        write(&self.folder().join(file), text);
    }

    pub fn text(&self, file: &str) -> Option<String> {
        fs::read_to_string(self.folder().join(file)).ok()
    }

    /// With the files and the history.
    pub fn save(&self) -> PathBuf {
        self.save_with(Some(&Choice { git: true, ..Choice::default() }))
    }

    pub fn save_with(&self, files: Option<&Choice>) -> PathBuf {
        self.place.save(self.rows(), files)
    }

    pub fn here(&self) -> Here<'_> {
        let project = self.place.project;
        Here {
            folder: self.folder(),
            project: self.table.projects.get(&project).map(|(_, rows)| (project, rows)),
            emails: emails(),
            accounts: known(),
            keeps_texts: true,
            records: vec![],
            running: None,
        }
    }

    pub fn compare(&self, file: &Path) -> Vec<Difference> {
        let parcel = self.place.parcels().check(file, &mut go).unwrap();
        self.place.parcels().compare(&parcel, &self.here(), &mut go).unwrap()
    }

    /// Takes the file as it is proposed, after the choices of `choose`.
    pub fn take(
        &mut self,
        file: &Path,
        choose: impl Fn(&mut Difference),
    ) -> Result<Brought, Refused> {
        let mut all = self.compare(file);
        all.iter_mut().for_each(choose);
        self.bring(&self.place.parcels(), file, &all)
    }

    pub fn bring(
        &mut self,
        parcels: &Parcels,
        file: &Path,
        all: &[Difference],
    ) -> Result<Brought, Refused> {
        let parcel = self.place.parcels().check(file, &mut go).unwrap();
        let mut table = self.table.clone();
        let done = parcels.bring(&parcel, &self.here(), all, &[], &mut table, &mut go);
        self.table = table;
        done
    }

    /// The project, and what the data folder has for it, without what the library remembers.
    pub fn all(&self) -> BTreeMap<String, Vec<u8>> {
        let mut all = snapshot(self.place.all.path());
        let own = ["данни/carried", "данни/replaced", "флашка"];
        all.retain(|name, _| !own.iter().any(|own| name.starts_with(own)));
        all
    }

    /// The parts of the only file with what was replaced of the project.
    pub fn replaced(&self) -> BTreeMap<String, Vec<u8>> {
        self.only_zip("replaced")
    }

    /// The same with the replaced texts of its sessions.
    pub fn replaced_texts(&self) -> BTreeMap<String, Vec<u8>> {
        self.only_zip("replaced/texts")
    }

    fn only_zip(&self, folder: &str) -> BTreeMap<String, Vec<u8>> {
        let files = fs::read_dir(self.place.data().join(folder)).unwrap();
        let files = files.map(|f| f.unwrap().path()).filter(|path| path.is_file());
        let files: Vec<_> = files.collect();
        assert_eq!(files.len(), 1, "{files:?}");
        parts(&files[0])
    }

    /// Nothing of a bringing is left anywhere.
    pub fn clean(&self) {
        let names = snapshot(self.place.all.path());
        let left: Vec<_> = names
            .keys()
            .filter(|n| n.contains(".desk-parcel") || n.contains("going") || n.ends_with(".new"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
    }
}

/// Every difference as `what since`, without the history when it is the same.
pub fn told(all: &[Difference]) -> Vec<(&str, Since)> {
    all.iter().map(|d| (d.name.as_str(), d.since)).collect()
}

pub fn of(name: &'static str, take: Take) -> impl Fn(&mut Difference) {
    move |d| {
        if d.name == name {
            d.take = Some(take);
        }
    }
}

pub fn is_file(d: &Difference) -> bool {
    matches!(d.what, What::File(_))
}
