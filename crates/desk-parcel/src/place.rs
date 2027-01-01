//! Everything that waits gets its place. After the database has the rows this only goes forward,
//! and it can be begun again from any point.

use crate::bring::{Brought, Change, Rows};
use crate::carried::{Line, State};
use crate::compare::{inside, inside_too, sum_of};
use crate::disk;
use crate::going::{Going, Move, Phase, Thing};
use crate::kept::{self, Kept};
use crate::replaced::Spare;
use crate::wanted::{CHANGED, replaces};
use crate::{Go, Parcels, Refused, Step, git, names};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

impl Parcels {
    /// Goes on from where everything is ready, also after a sudden end in the middle.
    pub(crate) fn finish(
        &self,
        mut going: Going,
        rows: &mut dyn Rows,
        go: Go,
    ) -> Result<Brought, Refused> {
        if let Err(e) = self.to_rows(&mut going, rows) {
            let _ = self.sweep(going, true);
            return Err(e);
        }
        let Phase::Ready(ready) = &going.phase else { return Err(Refused::Unfinished) };
        let (project, new) = ready.written.clone().ok_or(Refused::Unfinished)?;
        let (near, far) = (going.near(), going.far(self));
        let mut stayed = BTreeSet::new();
        let (mut files, mut histories, mut drafts, mut removed) = (0, 0, 0, 0);
        // What is left of a session after something of it stayed, stays with it.
        let mut with = BTreeSet::new();
        let mut state = ready.state.clone();
        let (count, mut good) = (ready.moves.len() as u64, HashSet::new());
        let kept = |copy| going.copy(copy).filter(|kept| kept.exists()).cloned();
        let (replaced, texts) = (kept(Spare::Project), kept(Spare::Texts));
        // Nothing is replaced of which no copy is left.
        let is_safe = |what: &Thing| match Spare::of(what) {
            Spare::Project => replaced.is_some() || going.replaced.is_none(),
            Spare::Texts => texts.is_some() || going.texts.is_none(),
        };
        for (at, m) in (0..).zip(&ready.moves) {
            // The second half. It cannot be stopped any more.
            go(Step { done: count + at, all: count * 2 });
            let place = match &m.what {
                Thing::File(path) => inside_too(&going.folder, path, &mut good),
                what => self.place(Some(project), &going.folder, what, &new),
            };
            let is_near = matches!(m.what, Thing::File(_) | Thing::Git(_));
            let waits = m.new.as_ref().map(|new| if is_near { &near } else { &far }.join(new));
            let mark = match &m.what {
                Thing::Session { mark, .. } => mark.clone(),
                _ => String::new(),
            };
            let changed = m.seen.as_deref() == Some(CHANGED) || with.contains(&mark);
            let done = !changed
                && place.is_some_and(|place| match &m.what {
                    Thing::File(_) if m.new.is_none() && m.seen.is_none() => {
                        fs::create_dir_all(place).is_ok()
                    }
                    what => match stands(what, &place) {
                        // Before a sudden end it may have got its place already.
                        Ok(now) if now == m.sum => m.sum.is_some() || m.new.is_none(),
                        Ok(now) => {
                            let may = is_safe(&m.what) || !replaces(m);
                            may && self.put(&place, waits.as_deref(), &near, m, now.as_ref())
                        }
                        Err(_) => false,
                    },
                });
            if done {
                match &m.what {
                    // The parts of a session are told as the session.
                    Thing::Session { .. } => {}
                    // An empty folder has neither.
                    _ if m.new.is_none() => removed += usize::from(m.seen.is_some()),
                    Thing::File(_) => files += 1,
                    Thing::Git(_) => histories += 1,
                    Thing::Other(part) => drafts += usize::from(part.starts_with("drafts/")),
                }
            } else {
                if let Thing::Git(path) = &m.what
                    && let Some(place) = inside(&going.folder, path)
                {
                    not_without(&place, waits.as_deref(), &near, m);
                }
                stayed.insert(m.name.clone());
                with.extend((!mark.is_empty()).then_some(mark));
                unsettled(&mut state, m);
            }
        }

        let is_new = matches!(ready.rows.project, Change::New(_));
        let marks = new.iter().copied().zip(ready.marks.iter().cloned());
        let mut line = self.line(project, &going.folder).unwrap_or_else(|| Line {
            mark: String::new(),
            folder: going.folder.to_string_lossy().into(),
            sessions: BTreeMap::new(),
            files: vec![],
        });
        let sessions = ready.rows.changed() + ready.rows.added().len();
        let took = files + histories + drafts + removed + sessions > 0;
        // One that took nothing of a project that is not its own does not become it.
        if took || is_new || line.mark == ready.about.mark {
            line.mark.clone_from(&ready.about.mark);
            line.sessions.extend(marks);
            self.remember(project, &mut line, &ready.about, &state)?;
        }
        let brought = Brought {
            project,
            files,
            sessions,
            histories,
            drafts,
            removed,
            replaced,
            texts,
            stayed: stayed.into_iter().collect(),
            records: going.records.len(),
            without: going.without.clone(),
        };
        // All is in its place. What does not go now of our own folders goes at the next start.
        let _ = self.sweep(going, false);
        Ok(brought)
    }

    /// Up to where the database has the rows. Until then all can be undone.
    pub(crate) fn to_rows(&self, going: &mut Going, rows: &mut dyn Rows) -> Result<(), Refused> {
        let far = going.far(self);
        let Phase::Ready(ready) = &going.phase else { return Err(Refused::Unfinished) };
        if ready.written.is_some() {
            return Ok(());
        }
        self.note(going)?;
        // A sudden end may have come between the database and our note of it.
        let found = rows.find(&ready.rows.folder).map_err(Refused::Rows)?;
        let added = ready.rows.added().len();
        let is_new = matches!(ready.rows.project, Change::New(_));
        let written = found.and_then(|(project, sessions)| {
            let new: Vec<_> =
                sessions.into_iter().filter(|id| !ready.before.contains(id)).collect();
            (new.len() == added && (is_new || added > 0)).then_some((project, new))
        });
        for copy in Spare::BOTH {
            let Some(place) = going.copy(copy) else { continue };
            let waits = far.join(copy.waits());
            if waits.exists() {
                fs::create_dir_all(copy.folder(&self.data))?;
                self.disk.moves(place)?;
                disk::name(&waits, place)?;
            } else if written.is_none() && !place.exists() {
                return Err(Refused::Lost);
            }
        }
        if written.is_none() {
            self.place_records(going).map_err(|_| Refused::BrokeInside)?;
        }
        self.disk.moves(&self.data)?;
        if !going.records.is_empty() && !going.asked {
            going.asked = true;
            self.note(going)?;
        }
        let Phase::Ready(ready) = &mut going.phase else { return Err(Refused::Unfinished) };
        ready.written = Some(match written {
            Some(written) => written,
            None => rows.write(&ready.rows).map_err(Refused::Rows)?,
        });
        // From here on it only goes forward. Without this note the next start finds the rows.
        let _ = self.note(going);
        Ok(())
    }

    /// Where a thing belongs here. `new` are the numbers of the new sessions.
    pub(crate) fn place(
        &self,
        project: Option<i64>,
        folder: &Path,
        what: &Thing,
        new: &[i64],
    ) -> Option<PathBuf> {
        match what {
            Thing::File(path) | Thing::Git(path) => inside(folder, path),
            Thing::Session { part, id, added, .. } => {
                let kept = Kept::of(&self.data, project?);
                let id = id.or_else(|| new.get(*added).copied())?;
                match kept::thing(part)? {
                    kept::Thing::Text(_, text) => Some(kept.text(id, text)),
                    kept::Thing::Picture(_, name) => Some(kept.picture(id, name)),
                    _ => None,
                }
            }
            Thing::Other(part) => {
                let kept = Kept::of(&self.data, project?);
                match kept::thing(part)? {
                    kept::Thing::Draft(name) => Some(kept.drafts.join(name)),
                    kept::Thing::Plain(number) => Some(kept.plain(number)),
                    _ => None,
                }
            }
        }
    }

    /// Gives what waits its place. `now` is how that place stands. `false`: what is here stays.
    /// What waits may be gone: an antivirus took it, or a person.
    fn put(
        &self,
        place: &Path,
        waits: Option<&Path>,
        near: &Path,
        m: &Move,
        now: Option<&String>,
    ) -> bool {
        let as_seen = now == m.seen.as_ref();
        let done = match &m.what {
            Thing::Git(_) => {
                // Nothing is here also when the end came between its two names.
                return (as_seen || now.is_none()) && self.place_history(place, waits, near, m);
            }
            // Of the rest nobody but the program itself has a say.
            Thing::File(_) if !as_seen => return false,
            Thing::Other(part) if part.starts_with("drafts/") && !as_seen => return false,
            Thing::File(_) if now.is_none() => self.disk.moves(place).and_then(|()| {
                let waits = waits.ok_or(ErrorKind::NotFound)?;
                disk::name(waits, place).or_else(|_| {
                    fs::create_dir_all(place.parent().unwrap_or(place))?;
                    disk::name(waits, place)
                })
            }),
            _ => self.disk.moves(place).and_then(|()| match waits {
                Some(waits) => {
                    fs::create_dir_all(place.parent().unwrap_or(place))?;
                    fs::rename(waits, place)
                }
                None => fs::remove_file(place),
            }),
        };
        done.is_ok()
    }

    /// A whole history changes its place with the one that is here. What Git here starts by
    /// itself, and what belongs to this folder only, goes over to the new one.
    pub(crate) fn place_history(
        &self,
        place: &Path,
        waits: Option<&Path>,
        near: &Path,
        m: &Move,
    ) -> bool {
        let Some(waits) = waits else { return false };
        if m.whole.is_none() || !git::whole(waits).is_ok_and(|whole| whole == m.whole) {
            return false;
        }
        let old = old_of(near, m);
        let swap = |from: &Path, to: &Path| self.disk.moves(to).and_then(|()| disk::name(from, to));
        if place.exists() {
            let quiet = matches!(git::look(place), Ok(Some(repo)) if !repo.locked);
            if old.exists() || !quiet {
                return false;
            }
            let over = own_of(place).and_then(|own| {
                own.iter().try_for_each(|name| {
                    let to = waits.join(name);
                    if to.exists() { Ok(()) } else { swap(&place.join(name), &to) }
                })
            });
            if over.and_then(|()| swap(place, &old)).is_err() {
                back(waits, place);
                return false;
            }
        }
        let parent = place.parent().unwrap_or(place);
        fs::create_dir_all(parent).and_then(|()| swap(waits, place)).is_ok()
    }
}

/// The history that was here comes back when the new one did not get its place.
fn not_without(place: &Path, waits: Option<&Path>, near: &Path, m: &Move) {
    let old = old_of(near, m);
    if !place.exists() && old.exists() && disk::name(&old, place).is_ok() {
        waits.into_iter().for_each(|waits| back(waits, place));
    }
}

/// Where the history that was here is, while the new one gets its place.
fn old_of(near: &Path, m: &Move) -> PathBuf {
    near.join(format!("{}-old", m.new.as_deref().unwrap_or_default()))
}

/// How a place stands: the sum of what is there, or nothing when it is free.
fn stands(what: &Thing, place: &Path) -> io::Result<Option<String>> {
    match what {
        Thing::Git(_) if place.exists() => git::stands(place).map(Some),
        Thing::Git(_) => Ok(None),
        _ => sum_of(place, &mut |_| true),
    }
}

/// What is in a history here and does not travel.
fn own_of(git: &Path) -> io::Result<Vec<String>> {
    let mut own = vec![];
    for entry in fs::read_dir(git)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if !git::travels(&name) {
            own.push(name);
        }
    }
    Ok(own)
}

/// Gives back what went over from the history that is here.
fn back(from: &Path, to: &Path) {
    for name in own_of(from).unwrap_or_default() {
        let _ = disk::name(&from.join(&name), &to.join(&name));
    }
}

/// What stayed is still to be settled: for it the last common file is the one before this.
fn unsettled(state: &mut State, m: &Move) {
    let (all, name) = match &m.what {
        Thing::File(path) => match &mut state.files {
            Some(files) => (files, path.as_str()),
            None => return,
        },
        Thing::Git(path) => (&mut state.git, path.as_str()),
        Thing::Session { mark, .. } => (&mut state.sessions, mark.as_str()),
        Thing::Other(part) => (&mut state.drafts, part.strip_prefix("drafts/").unwrap_or(part)),
    };
    all.retain(|own, _| names::folded(own) != names::folded(name));
    if let Some(was) = &m.was {
        all.insert(name.into(), was.clone());
    }
}
