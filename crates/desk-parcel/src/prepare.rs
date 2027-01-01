//! What comes is unpacked where it waits, and what goes is kept. Until the end of this everything
//! can still be undone.

use crate::bring::Write;
use crate::check::{self, Area, area, damaged};
use crate::compare::{Here, inside};
use crate::disk::{self, Guarded};
use crate::form::*;
use crate::going::{Going, Move, Placed, Thing, make};
use crate::kept;
use crate::out::{Out, history, is_packed, there};
use crate::replaced::Spare;
use crate::wanted::{CHANGED, Wanted};
use crate::zip::Failed;
use crate::{Go, Parcel, Parcels, Refused, Step, config, git, hex, now, texts};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

/// So many new files wait together until they are on the disk.
const TOGETHER: usize = 512;

impl Parcels {
    /// Unpacks what comes, keeps what goes, and gives the moves that are left to do.
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn prepare(
        &self,
        parcel: &Parcel,
        here: &Here,
        wanted: &mut Wanted,
        going: &Going,
        write: &Write,
        computer: &Computer,
        go: Go,
    ) -> Result<Vec<Move>, Refused> {
        let inside = |e: io::Error| match e.kind() {
            ErrorKind::NotFound => Refused::NoFolder,
            _ => Refused::BrokeInside,
        };
        if going.made {
            self.disk
                .moves(&going.folder)
                .and_then(|()| fs::create_dir(&going.folder))
                .map_err(inside)?;
        }
        let (near, far) = (going.near(), going.far(self));
        for folder in [&near, &far] {
            self.disk.moves(folder).and_then(|()| fs::create_dir_all(folder)).map_err(inside)?;
        }

        let coming = parcel.sums.parts.iter().filter(|p| wanted.parts.contains_key(&p.name));
        let coming: u64 = coming.map(|p| p.len).sum();
        let leaving = Spare::BOTH.map(|copy| -> u64 {
            let own = wanted.moves.iter().filter(|m| copy.takes(m));
            own.filter_map(|m| {
                self.place(here.project.map(|(id, _)| id), &here.folder, &m.what, &[])
            })
            .filter_map(|path| fs::metadata(path).ok())
            .map(|about| about.len())
            .sum()
        });
        let all = coming + leaving.iter().sum::<u64>();
        let mut done = 0;
        // The first half: the second is the names.
        let mut go = |step: Step| go(Step { done: step.done, all: step.all * 2 });

        let (mut from, _, sums) = check::open(parcel)?;
        let entries = from.parts.clone();
        let mut written = vec![];
        // By the name under which it waits, the sum of what waits in the data folder.
        let mut far_sums = HashMap::new();
        for (entry, part) in entries.iter().zip(&sums.parts) {
            let Some(waits) = wanted.parts.get(&part.name) else { continue };
            let path = if waits.near { &near } else { &far }.join(&waits.name);
            if part.name.ends_with('/') {
                fs::create_dir_all(&path).map_err(|_| Refused::BrokeInside)?;
                continue;
            }
            let file = make(self, &path).map_err(|_| Refused::BrokeInside)?;
            let mut to = Guarded { file, disk: &*self.disk };
            let mut tell = |n| {
                done += n;
                go(Step { done, all })
            };
            let sum = from.part(entry, &mut to, &mut tell).map_err(|e| match e {
                Failed::Target(_) => Refused::BrokeInside,
                e => damaged(e, &part.name),
            })?;
            if hex(&sum) != part.sum {
                return Err(damaged(Failed::Changed, &part.name));
            }
            let time = UNIX_EPOCH + Duration::from_millis(part.time);
            to.file.set_modified(time).map_err(|_| Refused::BrokeInside)?;
            drop(to);
            let mut sum = part.sum.clone();
            if let Some(kept::Thing::Text(..) | kept::Thing::Plain(_)) = kept::thing(&part.name) {
                let session = waits.session.map(|at| &wanted.sessions[at]);
                let came = &going.records;
                sum =
                    self.for_here(&path, &part.name, parcel, here, session, write, came, computer)?;
            }
            if !waits.near {
                far_sums.insert(waits.name.clone(), sum);
            }
            written.push(path);
            if written.len() == TOGETHER {
                disk::settle(&std::mem::take(&mut written)).map_err(|_| Refused::BrokeInside)?;
            }
        }
        disk::settle(&written).map_err(|_| Refused::BrokeInside)?;
        for m in &mut wanted.moves {
            let Some(new) = &m.new else { continue };
            if let Some(sum) = far_sums.remove(new) {
                m.sum = Some(sum);
            } else if let Thing::Git(repo) = &m.what {
                self.settings(&near.join(new), &here.folder.join(repo), repo)?;
                m.whole = git::whole(&near.join(new)).map_err(|_| Refused::BrokeInside)?;
                // Only for the eye, so a disk that does not know it is no reason to stop.
                let _ = disk::hide(&near.join(new));
            }
        }
        let mut moves = std::mem::take(&mut wanted.moves);
        let mut before = coming;
        for (copy, own) in Spare::BOTH.into_iter().zip(leaving) {
            if going.copy(copy).is_some() {
                let mut tell = |step: Step| go(Step { done: (before + step.done).min(all), all });
                self.keep(copy, going, here, &mut moves, own, &mut tell)?;
            }
            before += own;
        }
        if here.project.is_none() {
            for part in &parcel.sums.parts {
                if let Some(Area::Folder(path)) = area(&part.name) {
                    moves.push(Move::new(Thing::File(path.into()), path, None));
                }
            }
        }
        if !go(Step { done: all, all }) {
            return Err(Refused::Stopped);
        }
        Ok(moves)
    }

    /// Gives a text the account, the folder and the number that its session has here, and says
    /// its new sum.
    #[expect(clippy::too_many_arguments)]
    pub(crate) fn for_here(
        &self,
        path: &Path,
        part: &str,
        parcel: &Parcel,
        here: &Here,
        session: Option<&(String, Option<i64>)>,
        write: &Write,
        came: &[Placed],
        computer: &Computer,
    ) -> Result<String, Refused> {
        let bytes = fs::read(path)?;
        let rows = here.project.map(|(_, rows)| rows);
        let own = session.and_then(|(_, id)| rows?.sessions.iter().find(|s| Some(s.id) == *id));
        let theirs = session
            .and_then(|(mark, _)| parcel.about.project.sessions.iter().find(|s| s.id == *mark));
        // The account of the session that is here, or the one that he chose for the new one.
        let account = match (own, theirs) {
            (Some(own), _) => here.known(&own.account).map(String::from),
            (None, Some(new)) => write.account(&new.account).map(String::from),
            _ => None,
        };
        // On the computer that made the file its number is good as it is, for the same account and
        // not for a second session beside the one that is here.
        let is_good = parcel.about.computer.mark == computer.mark
            && session.zip(theirs).is_none_or(|((mark, _), theirs)| {
                let known = here.known(&theirs.account);
                known.is_some()
                    && match own {
                        Some(own) => known == here.known(&own.account),
                        None => self.session_of(here, mark).is_none(),
                    }
            });
        let own_number = own.and_then(|s| s.conversation.as_deref()).unwrap_or_default();
        let whole = theirs.filter(|s| came.iter().any(|one| one.mark == s.id));
        let own_number = whole.and_then(|s| s.conversation.as_deref()).unwrap_or(own_number);
        let home = texts::Home {
            accounts: &|_| account.clone(),
            folder: &here.folder.to_string_lossy(),
            number: (!is_good).then_some(own_number),
            whole: whole.is_some(),
        };
        let bytes = texts::comes_in(&bytes, &home).ok_or_else(|| Refused::Damaged(part.into()))?;
        self.disk.takes(bytes.len() as u64).map_err(|_| Refused::BrokeInside)?;
        fs::write(path, &bytes).map_err(|_| Refused::BrokeInside)?;
        Ok(hex(&Sha256::digest(&bytes)))
    }

    /// The settings of a history that comes: from the file only what starts nothing, and the rest
    /// as it is here.
    pub(crate) fn settings(&self, new: &Path, old: &Path, name: &str) -> Result<(), Refused> {
        let read = |path: PathBuf| match fs::read_to_string(path) {
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Some(vec![])),
            text => text.map(|text| config::read(&text)),
        };
        let bad = || Refused::Damaged(format!("{name}/config"));
        let there = read(new.join("config")).ok().flatten().ok_or_else(bad)?;
        // One that Git does not read here either is replaced whole.
        let here = read(old.join("config")).ok().flatten().unwrap_or_default();
        for folder in ["objects", "refs"] {
            fs::create_dir_all(new.join(folder))?;
        }
        let text = config::write(&config::joined(&there, &here));
        self.disk.takes(text.len() as u64).map_err(|_| Refused::BrokeInside)?;
        let path = new.join("config");
        let done = fs::write(&path, text).and_then(|()| disk::settle(&[path]));
        done.map_err(|_| Refused::BrokeInside)
    }

    /// Writes what will be replaced into a file, one of the two, and reads it back. What is not any
    /// more as he saw it stays, and its move says so by a sum that nothing has.
    pub(crate) fn keep(
        &self,
        copy: Spare,
        going: &Going,
        here: &Here,
        moves: &mut [Move],
        all: u64,
        go: Go,
    ) -> Result<(), Refused> {
        let path = going.far(self).join(copy.waits());
        let mut out =
            Out::begin(&path, &*self.disk, None, all, go).map_err(|_| Refused::BrokeInside)?;
        let project = here.project.map(|(id, _)| id);
        let mut sessions = BTreeMap::new();
        for m in moves.iter_mut().filter(|m| copy.takes(m)) {
            match &m.what {
                Thing::File(file) => {
                    let Some(place) = inside(&here.folder, file) else { continue };
                    let packed = is_packed(file);
                    let kept = out.file(&format!("files/{file}"), &place, packed);
                    let same = |p: &Part| Some(&p.sum) == m.seen.as_ref();
                    if !kept.map_err(inner)? || !out.parts.last().is_some_and(same) {
                        m.seen = Some(CHANGED.into());
                    }
                }
                Thing::Git(repo) => {
                    let stands = history(&mut out, &here.folder, repo).map_err(inner)?;
                    if Some(stands) != m.seen {
                        m.seen = Some(CHANGED.into());
                    }
                }
                Thing::Session { part, id, mark, .. } => {
                    let place = self.place(project, &here.folder, &m.what, &[]);
                    if let Some((time, bytes)) =
                        place.and_then(|p| there(&p).transpose()).transpose()?
                    {
                        out.bytes(part, time, &bytes).map_err(inner)?;
                    }
                    let rows = here.project.map(|(_, rows)| rows);
                    let own = rows.and_then(|r| r.sessions.iter().find(|s| Some(s.id) == *id));
                    if let Some(own) = own {
                        sessions.insert(mark.clone(), own.name.clone());
                    }
                }
                Thing::Other(part) => {
                    let place = self.place(project, &here.folder, &m.what, &[]);
                    if let Some((time, bytes)) =
                        place.and_then(|p| there(&p).transpose()).transpose()?
                    {
                        out.bytes(part, time, &bytes).map_err(inner)?;
                    }
                }
            }
        }
        out.bytes(README, now(), copy.readme(&going.name, &sessions).as_bytes()).map_err(inner)?;
        let parts = std::mem::take(&mut out.parts);
        out.end("Project Desk replaced").map_err(|_| Refused::BrokeInside)?;
        check::same(&path, &parts).map_err(|_| Refused::BrokeInside)
    }
}

/// The same errors, in the words for a project that comes in.
fn inner(e: Refused) -> Refused {
    match e {
        Refused::Broke | Refused::TooLargeForDisk => Refused::BrokeInside,
        e => e,
    }
}
