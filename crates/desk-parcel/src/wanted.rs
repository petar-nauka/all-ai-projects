//! What of the file comes, one by one, and what of it the database gets. Nothing is written yet.

use crate::bring::{Change, Write};
use crate::carried::new_mark;
use crate::check::{Area, area};
use crate::compare::{Difference, Here, Take, What, session_here};
use crate::form::*;
use crate::going::{Move, Placed, Thing};
use crate::kept::{self, Kept};
use crate::look::Found;
use crate::out::KEPT_FRAME;
use crate::replaced::Spare;
use crate::zip::local_time;
use crate::{Parcel, Parcels, Refused, git, names, now, records};
use desk_words::say;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

/// As the database calls the way of a session outside a terminal.
const CONVERSATION: &str = "conversation";
/// Windows gives the room on a disk in such pieces.
const PIECE: u64 = 4096;
const LONGEST_NAME: usize = 80;
/// For a file with what is replaced, without its parts: what it says of itself, and its end.
const COPY_FRAME: u64 = 2048;
/// In the place of a sum: it is not any more as he saw it when he chose.
pub const CHANGED: &str = "changed";

pub fn replaces(m: &Move) -> bool {
    m.seen.as_ref().is_some_and(|seen| seen != CHANGED)
}

/// What of the file is unpacked, and where it waits.
#[derive(Default)]
pub struct Wanted {
    pub moves: Vec<Move>,
    /// By the name of the part. What has no move of its own is a part of a history.
    pub parts: BTreeMap<String, Waits>,
    /// The sessions that come: the mark, and the number here of one that is here.
    pub sessions: Vec<(String, Option<i64>)>,
}

pub struct Waits {
    /// In the project, or in the data folder.
    pub near: bool,
    pub name: String,
    /// The session whose text it is, by its place in [`Wanted::sessions`].
    pub session: Option<usize>,
}

impl Parcels {
    /// Everything that changes here, one by one.
    pub(crate) fn wanted(
        &self,
        parcel: &Parcel,
        here: &Here,
        all: &[Difference],
    ) -> Result<Wanted, Refused> {
        let parts = &parcel.sums.parts;
        let of_files = parts.iter().filter_map(|p| match area(&p.name) {
            Some(Area::File(path)) => Some((names::folded(path), p)),
            _ => None,
        });
        let of_files: HashMap<_, _> = of_files.collect();
        let mut new = Wanted::default();
        let mut number = 0;
        let mut waits = |near, session| {
            number += 1;
            Waits { near, name: number.to_string(), session }
        };
        // The sessions in their order in the file: the database keeps it.
        let of_file = |d: &&Difference| {
            let own = |s: &Session<String>| d.what == What::Session(s.id.clone());
            parcel.about.project.sessions.iter().position(own)
        };
        let mut all: Vec<_> = all.iter().collect();
        all.sort_by_key(of_file);
        for d in all {
            let (Some(take @ (Take::There | Take::Both)), name) = (d.take, &d.name) else {
                continue;
            };
            let (seen, was) = (d.seen.clone(), d.was.clone());
            match &d.what {
                What::File(path) => {
                    let part = of_files.get(&names::folded(path)).copied();
                    let (path, seen) = match take {
                        Take::Both => (self.beside(here, path, &parcel.about), None),
                        _ => (path.clone(), seen),
                    };
                    let waits = part.map(|p| (p, waits(true, None)));
                    let sum = part.map(|p| p.sum.clone());
                    let of = waits.as_ref().map(|(_, w)| w.name.clone());
                    let new_one = Move::new(Thing::File(path), name, of);
                    new.moves.push(Move { sum, seen, was, ..new_one });
                    new.parts.extend(waits.map(|(p, w)| (p.name.clone(), w)));
                }
                What::Git(path) => {
                    let begin = format!("git/{path}/");
                    let place = waits(true, None).name;
                    for part in parts.iter().filter(|p| p.name.starts_with(&begin)) {
                        let name = format!("{place}/{}", &part.name[begin.len()..]);
                        new.parts
                            .insert(part.name.clone(), Waits { near: true, name, session: None });
                    }
                    let sum = parcel.sums.git.get(path).cloned();
                    let new_one = Move::new(Thing::Git(path.clone()), name, Some(place));
                    new.moves.push(Move { sum, seen, was, ..new_one });
                }
                What::Draft(own) => {
                    let part = parts.iter().find(|p| p.name == format!("drafts/{own}"));
                    let waits = part.map(|p| (p, waits(false, None)));
                    let what = Thing::Other(format!("drafts/{own}"));
                    let of = waits.as_ref().map(|(_, w)| w.name.clone());
                    new.moves.push(Move { seen, was, ..Move::new(what, name, of) });
                    new.parts.extend(waits.map(|(p, w)| (p.name.clone(), w)));
                }
                What::Session(mark) => {
                    let id = (take == Take::There).then(|| self.session_of(here, mark)).flatten();
                    if let Some(id) = id
                        && !self.is_as_seen(here, id, d)?
                    {
                        let (part, mark) = (String::new(), mark.clone());
                        let what = Thing::Session { part, id: Some(id), added: 0, mark };
                        let seen = Some(CHANGED.into());
                        new.moves.push(Move { seen, was, ..Move::new(what, name, None) });
                        continue;
                    }
                    let session = new.sessions.len();
                    let added = new.sessions.iter().filter(|(_, id)| id.is_none()).count();
                    new.sessions.push((mark.clone(), id));
                    if !here.keeps_texts {
                        continue;
                    }
                    let thing = |part: &str| {
                        let (part, mark) = (part.to_string(), mark.clone());
                        Thing::Session { part, id, added, mark }
                    };
                    let own = |p: &&Part| match kept::thing(&p.name) {
                        Some(kept::Thing::Text(of, _) | kept::Thing::Picture(of, _)) => of == mark,
                        _ => false,
                    };
                    // The pictures first: without one of them the text stays too, and so the next
                    // file brings both.
                    let is_text =
                        |p: &Part| matches!(kept::thing(&p.name), Some(kept::Thing::Text(..)));
                    let mut own: Vec<_> = parts.iter().filter(own).collect();
                    own.sort_by_key(|p| is_text(p));
                    for part in own {
                        let text = is_text(part);
                        let place = |id| {
                            let own = thing(&part.name);
                            self.place(here.project.map(|(p, _)| p), &here.folder, &own, &[id])
                        };
                        // A picture is added, and never replaced.
                        if !text && id.and_then(place).is_some_and(|path| path.exists()) {
                            continue;
                        }
                        let waits = waits(false, Some(session));
                        let (seen, was) =
                            (seen.clone().filter(|_| text && id.is_some()), was.clone());
                        let new_one = Move::new(thing(&part.name), name, Some(waits.name.clone()));
                        new.moves.push(Move { seen, was, ..new_one });
                        new.parts.insert(part.name.clone(), waits);
                    }
                    // A line that was not sent, and that is not there any more.
                    if let (Some((project, _)), Some(id)) = (here.project, id) {
                        for (_, text) in Kept::of(&self.data, project).texts(id) {
                            let part = kept::Thing::Text(mark, text).part();
                            if !new.parts.contains_key(&part) {
                                let (seen, was) = (seen.clone(), was.clone());
                                let new_one = Move::new(thing(&part), name, None);
                                new.moves.push(Move { seen, was, ..new_one });
                            }
                        }
                    }
                }
            }
        }
        if here.project.is_none() && here.keeps_texts {
            for part in parts {
                if let Some(kept::Thing::Plain(number)) = kept::thing(&part.name) {
                    let waits = waits(false, None);
                    let what = Thing::Other(part.name.clone());
                    let mut tabs = parcel.about.project.left.iter().flat_map(|left| &left.plain);
                    let tab = tabs.find(|tab| tab.number == number);
                    let name = tab.map_or(&part.name, |tab| &tab.name);
                    new.moves.push(Move::new(what, name, Some(waits.name.clone())));
                    new.parts.insert(part.name.clone(), waits);
                }
            }
        }
        Ok(new)
    }

    /// The records of Claude Code that come with the wanted sessions, and the names of the sessions
    /// whose record stays in the file. **This looks into the folders of the accounts.**
    pub(crate) fn records_in(
        &self,
        parcel: &Parcel,
        here: &Here,
        chosen: &[(Account, Option<String>)],
        wanted: &mut Wanted,
        computer: &Computer,
    ) -> (Vec<Placed>, Vec<String>) {
        let (mut come, mut stay) = (Vec::<Placed>::new(), vec![]);
        for (mark, id) in &wanted.sessions {
            let name = kept::Thing::Record(mark).part();
            let Some(part) = parcel.sums.parts.iter().find(|p| p.name == name) else { continue };
            let sessions = &parcel.about.project.sessions;
            let Some(new) = sessions.iter().find(|s| s.id == *mark) else { continue };
            let ours = here.project.map_or(&[][..], |(_, p)| &p.sessions);
            let own = ours.iter().find(|s| Some(s.id) == *id);
            let place = || {
                let number = records::number_of(new)?;
                // The conversation that a session has here is not changed for another one.
                let own_number = own.and_then(|own| own.conversation.as_deref());
                let is_free = |s: &Session<i64>| {
                    Some(s.id) == *id || s.conversation.as_deref() != Some(number)
                };
                if own_number.is_some_and(|own| own != number) || !ours.iter().all(is_free) {
                    return None;
                }
                let account = own.map_or(&new.account, |own| &own.account);
                let given =
                    chosen.iter().find(|(a, _)| a == account).and_then(|(_, id)| id.clone());
                let account = here.known(account).map(String::from).or(given);
                let home = records::home(&here.records, account.as_deref())?;
                Some((home, records::place(home, &here.folder, number), number, own_number))
            };
            let Some((home, path, number, own_number)) = place() else {
                stay.push(new.name.clone());
                continue;
            };
            let is_there = |path: &Path| come.iter().any(|one| one.path == *path);
            match (records::all(home, number), records::missing(&path)) {
                (Ok(all), Ok(made)) if all.is_empty() && !is_there(&path) => {
                    let new = format!("record-{}", come.len() + 1);
                    let waits = Waits { near: false, name: new.clone(), session: None };
                    wanted.parts.insert(part.name.clone(), waits);
                    let (mark, sum) = (mark.clone(), part.sum.clone());
                    let number = number.to_string();
                    come.push(Placed { mark, new, path, sum, made, number });
                }
                // It goes on with the record that is here.
                (Ok(_), _) if own_number.is_some() => {}
                (Ok(_), _)
                    if parcel.about.computer.mark == computer.mark
                        && own.is_none()
                        && here.known(&new.account).is_some()
                        && self.session_of(here, mark).is_none() => {}
                _ => stay.push(new.name.clone()),
            }
        }
        (come, stay)
    }

    pub(crate) fn is_as_seen(&self, here: &Here, id: i64, d: &Difference) -> Result<bool, Refused> {
        let Some((project, rows)) = here.project else { return Ok(true) };
        let Some(session) = rows.sessions.iter().find(|s| s.id == id) else { return Ok(false) };
        let now = session_here(&Kept::of(&self.data, project), session, &here.emails)?;
        // Without the texts it has only its first half.
        Ok(d.seen.as_ref().is_some_and(|seen| now.starts_with(seen)))
    }

    pub(crate) fn session_of(&self, here: &Here, mark: &str) -> Option<i64> {
        let (project, rows) = here.project?;
        let line = self.line(project, &here.folder)?;
        let id = line.sessions.iter().find(|(_, own)| *own == mark).map(|(id, _)| *id)?;
        rows.sessions.iter().any(|s| s.id == id).then_some(id)
    }

    /// A free name for the one that comes beside the one that is here.
    pub(crate) fn beside(&self, here: &Here, path: &str, about: &About) -> String {
        let (folder, name) = path.rsplit_once('/').map_or(("", path), |(f, n)| (f, n));
        let (stem, end) = match name.rsplit_once('.') {
            Some((stem, end)) if !stem.is_empty() => (stem, format!(".{end}")),
            _ => (name, String::new()),
        };
        let from = origin(about);
        let one = |number: u32| {
            let more = if number > 1 { format!(" {number}") } else { String::new() };
            let name = format!("{stem} ({from}){more}{end}");
            if folder.is_empty() { name } else { format!("{folder}/{name}") }
        };
        let free = |path: &String| !here.folder.join(path).exists();
        (1..).map(one).find(free).unwrap_or_else(|| path.into())
    }

    pub(crate) fn free(&self, name: &str, copy: Spare) -> PathBuf {
        let [year, month, day, hour, minute, _] = local_time(now());
        let when = format!("{year}-{month:02}-{day:02} {hour:02}-{minute:02}");
        let folder = copy.folder(&self.data);
        let one = |number: u32| {
            let more = if number > 1 { format!(" ({number})") } else { String::new() };
            folder.join(format!("{} {when}{}{more}.zip", good_name(name), copy.end()))
        };
        (1..).map(one).find(|path| !path.exists()).unwrap_or(folder)
    }

    /// Counts what each disk gets, before anything is written.
    pub(crate) fn room_for(
        &self,
        parcel: &Parcel,
        here: &Here,
        wanted: &Wanted,
    ) -> Result<(), Refused> {
        let mut needs: Vec<(PathBuf, u64)> = vec![];
        let mut folder = here.folder.as_path();
        while !folder.exists() {
            folder = folder.parent().ok_or(Refused::NoFolder)?;
        }
        // For each of the two: all of it, and the largest file.
        let (mut near, mut far) = ((0, 0), (0, 0));
        for part in &parcel.sums.parts {
            if let Some(waits) = wanted.parts.get(&part.name) {
                let (all, largest) = if waits.near { &mut near } else { &mut far };
                *all += part.len.next_multiple_of(PIECE) + PIECE;
                *largest = part.len.max(*largest);
            }
        }
        let of_here = |what: &Thing| -> Result<u64, Refused> {
            Ok(match what {
                Thing::Git(path) => {
                    let repo = git::look(&here.folder.join(path))?.ok_or(Refused::GitWorks)?;
                    if repo.locked {
                        return Err(Refused::GitWorks);
                    }
                    let all = repo.found(path);
                    all.len + all.frame
                }
                what => {
                    let place = self.place(here.project.map(|(id, _)| id), &here.folder, what, &[]);
                    let about = place.and_then(|path| fs::metadata(path).ok());
                    match (what, about) {
                        (Thing::File(path), Some(about)) => {
                            let file = Found::file(path.clone(), &about);
                            file.len + file.frame
                        }
                        // The name of a session stands in it too.
                        (_, about) => {
                            let len = about.map_or(0, |about| about.len());
                            len + len / 1000 + KEPT_FRAME
                        }
                    }
                }
            })
        };
        for one in wanted.moves.iter().filter(|m| replaces(m)) {
            far.0 += of_here(&one.what)?;
        }
        let copies =
            Spare::BOTH.into_iter().filter(|copy| wanted.moves.iter().any(|m| copy.takes(m)));
        far.0 += copies.count() as u64 * COPY_FRAME;
        for (folder, (needed, largest)) in [(folder, near), (&*self.data, far)] {
            if needed == 0 {
                continue;
            }
            let room = self.disk.room(folder)?;
            let on = |(volume, _): &&mut (PathBuf, u64)| *volume == room.volume;
            let needed = match needs.iter_mut().find(on) {
                Some((_, all)) => {
                    *all += needed;
                    *all
                }
                None => {
                    needs.push((room.volume, needed));
                    needed
                }
            };
            if needed > room.free {
                return Err(Refused::NoRoom { free: room.free, needed });
            }
            if room.most.is_some_and(|most| largest > most) {
                return Err(Refused::TooLargeForDisk);
            }
        }
        Ok(())
    }
}

/// `от ЛАПТОП, 29.12.2026`, in English `from ЛАПТОП, 2026-12-29`
fn origin(about: &About) -> String {
    let [year, month, day, ..] = local_time(about.at);
    let name = good_name(&about.computer.name);
    say!("от {name}, {day:02}.{month:02}.{year}", "from {name}, {year}-{month:02}-{day:02}")
}

/// A name of his as a part of the name of a file.
pub fn good_name(name: &str) -> String {
    let good = |c: char| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c };
    let name: String = name.chars().map(good).take(LONGEST_NAME).collect();
    name.trim().trim_end_matches('.').into()
}

/// The rows that change, and the marks of the sessions that are added.
pub fn rows_of(
    parcel: &Parcel,
    here: &Here,
    all: &[Difference],
    chosen: &[(Account, Option<String>)],
    wanted: &Wanted,
    records: &[Placed],
    computer: &Computer,
) -> Result<(Write, Vec<String>), Refused> {
    let there = &parcel.about.project;
    let is_same = parcel.about.computer.mark == computer.mark;
    let both = |mark: &str| {
        let own = What::Session(mark.into());
        all.iter().any(|d| d.what == own && d.take == Some(Take::Both))
    };
    let comes = |mark: &str| records.iter().any(|one| one.mark == mark);
    // „Разговор“ asks the person about everything, whatever stands in the record. Also when the file
    // says that this computer made it: whoever has a file of his knows its mark and can write it.
    let way = |mark: &str, own: &str| if comes(mark) { CONVERSATION } else { own }.to_string();
    let mut marks = vec![];
    let (mut changed, mut added) = (vec![], vec![]);
    for (mark, id) in &wanted.sessions {
        let Some(new) = there.sessions.iter().find(|s| s.id == *mark) else { continue };
        let own = here.project.and_then(|(_, p)| p.sessions.iter().find(|s| Some(s.id) == *id));
        let is_both = both(mark);
        if let Some(own) = own {
            let mut session = own.clone();
            session.name.clone_from(&new.name);
            (session.model, session.effort) = (new.model.clone(), new.effort.clone());
            (session.closed, session.used) = (new.closed, new.used.max(own.used));
            session.chosen &= !session.closed;
            // Each account has its own conversations: a number of another one leads to nothing.
            let account = here.known(&new.account);
            let of_same = account.is_some() && account == here.known(&own.account);
            if is_same && of_same && new.conversation.is_some() {
                session.conversation.clone_from(&new.conversation);
                session.started = new.started;
            }
            if comes(mark) {
                session.conversation.clone_from(&new.conversation);
                session.started = new.started.or(Some(new.used));
                session.way = way(mark, &own.way);
            }
            changed.push(session);
            continue;
        }
        let mut session = new.renamed(added.len());
        if comes(mark) {
            session.started = session.started.or(Some(new.used));
            session.way = way(mark, &new.way);
        } else if !is_same || is_both || here.known(&new.account).is_none() {
            // It would lead to nothing here, or to the one of the other session.
            (session.conversation, session.started) = (None, None);
        }
        if here.project.is_some() {
            (session.lead, session.chosen) = (false, false);
        }
        if is_both {
            let from = format!(" ({})", origin(&parcel.about));
            let room = LONGEST_NAME.saturating_sub(from.chars().count());
            let name: String = session.name.chars().take(room).collect();
            session.name = name + &from;
        }
        marks.push(if is_both { new_mark() } else { mark.clone() });
        added.push(session);
    }

    let mut accounts = BTreeMap::new();
    let mut need = |account: &Account, asked: bool| {
        let known = here.known(account).map(String::from);
        let id = match (known, chosen.iter().find(|(a, _)| a == account)) {
            (Some(id), _) => Some(id),
            (None, Some((_, id))) => id.clone(),
            (None, None) if asked => return Err(Refused::NoAccount(account.clone())),
            (None, None) => None,
        };
        accounts.insert(account.clone(), id);
        Ok(())
    };
    added.iter().try_for_each(|s| need(&s.account, true))?;
    changed.iter().try_for_each(|s| need(&s.account, false))?;
    let project = match here.project {
        Some((project, _)) => Change::Old { project, changed, added },
        None => {
            need(&there.account, true)?;
            there.allowed.iter().try_for_each(|a| need(a, false))?;
            let place = |mark: &String| marks.iter().position(|own| own == mark);
            let mut project = Project { sessions: vec![], ..there.clone() }
                .renamed(place)
                .ok_or_else(|| Refused::Damaged(ABOUT.into()))?;
            project.sessions = added;
            if let Some(open) = &mut project.open {
                open.folders.retain(|path| names::plain(path));
                open.files.retain(|path| names::plain(path));
                open.front = open.front.take().filter(|path| names::plain(path));
            }
            Change::New(project)
        }
    };
    let accounts = accounts.into_iter().collect();
    Ok((Write { folder: here.folder.clone(), accounts, project }, marks))
}
