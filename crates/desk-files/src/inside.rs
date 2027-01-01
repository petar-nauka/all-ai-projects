use crate::text::BOM;
use crate::{FileError, Kind, Root};
use regex::{Regex, RegexBuilder};
use std::fs::File;
use std::io::{self, Read};
use std::panic::resume_unwind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct TextSearch<'a> {
    /// Looked for as it is written, without regard to case.
    pub text: &'a str,
    /// Names of folders that are not entered, such as `DEFAULT_SKIP`.
    pub skip: &'a [&'a str],
    /// A larger file is counted and not read.
    pub limit: u64,
    /// The most lines given from one file.
    pub lines: usize,
    /// About how many lines are given at once. What was found is also given every tenth of a
    /// second.
    pub portion: usize,
}

/// What was found in one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundInside {
    /// Relative to the root.
    pub path: PathBuf,
    pub lines: Vec<Line>,
    /// The file has more such lines than were asked for.
    pub more: bool,
}

/// A line that holds the text. Only the first place in it is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// From 1, as an editor counts: `\n`, `\r\n` and `\r` each end a line.
    pub number: usize,
    /// How far in the line the text begins, in units of UTF-16.
    pub column: usize,
    /// The line, cut with `…` when it is long, in three parts: before, the text, after.
    pub before: String,
    pub hit: String,
    pub after: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextSearchEnd {
    pub cancelled: bool,
    /// Lines that were given.
    pub found: usize,
    /// Files that were looked into.
    pub files: usize,
    pub too_large: usize,
    /// Not UTF-8, or with zeros in it as programs and pictures have.
    pub not_text: usize,
    /// Files and folders that Windows did not let us read.
    pub unreadable: usize,
}

/// How many files are read at the same time. A file that nobody has read since it was written
/// costs milliseconds of waiting, so eight are twice as fast as four there; more help little.
const READERS: usize = 8;
/// Letters shown before and after the text in a long line.
const BEFORE: usize = 60;
const AFTER: usize = 160;

impl Root {
    /// Looks into every file below the root, in no fixed order. Links are not followed, and
    /// nothing is kept for the next time. Setting `cancel` from any thread stops it.
    pub fn search_inside(
        &self,
        what: &TextSearch,
        cancel: &AtomicBool,
        mut on_portion: impl FnMut(Vec<FoundInside>),
    ) -> Result<TextSearchEnd, FileError> {
        let mut end = TextSearchEnd::default();
        if what.text.trim().is_empty() {
            return Ok(end);
        }
        let text = RegexBuilder::new(&regex::escape(what.text))
            .case_insensitive(true)
            .build()
            .map_err(|e| FileError::Other(io::Error::other(e)))?;
        let real = self.existing(Path::new(""))?;
        let (give_file, files) = sync_channel::<PathBuf>(256);
        let files = Mutex::new(files);
        let (give_seen, seen) = sync_channel::<(PathBuf, Seen)>(256);

        std::thread::scope(|scope| {
            for _ in 0..READERS {
                let (files, real, text, give_seen) = (&files, &real, &text, give_seen.clone());
                scope.spawn(move || {
                    loop {
                        let next = files.lock().unwrap_or_else(PoisonError::into_inner).recv();
                        let Ok(path) = next else { break };
                        // After a cancel the rest is only taken out, so that nobody waits.
                        if !cancel.load(Ordering::Relaxed) {
                            let seen = look_into(&real.join(&path), text, what);
                            let _ = give_seen.send((path, seen));
                        }
                    }
                });
            }
            drop(give_seen);
            let walk = scope.spawn(move || {
                self.walk(what.skip, cancel, |path, kind, _| {
                    if kind == Kind::File {
                        let _ = give_file.send(path.to_owned());
                    }
                })
            });

            let mut part = vec![];
            let (mut count, mut last) = (0, Instant::now());
            for (path, seen) in seen {
                if cancel.load(Ordering::Relaxed) {
                    continue;
                }
                end.files += 1;
                match seen {
                    Seen::TooLarge => {
                        (end.files, end.too_large) = (end.files - 1, end.too_large + 1)
                    }
                    Seen::Unreadable => {
                        (end.files, end.unreadable) = (end.files - 1, end.unreadable + 1)
                    }
                    Seen::NotText => end.not_text += 1,
                    Seen::Lines(lines, _) if lines.is_empty() => {}
                    Seen::Lines(lines, more) => {
                        count += lines.len();
                        part.push(FoundInside { path, lines, more });
                    }
                }
                let due =
                    count >= what.portion.max(1) || last.elapsed() > Duration::from_millis(100);
                if due && count > 0 {
                    end.found += std::mem::take(&mut count);
                    on_portion(std::mem::take(&mut part));
                    last = Instant::now();
                }
            }
            end.cancelled = cancel.load(Ordering::Relaxed);
            if count > 0 && !end.cancelled {
                end.found += count;
                on_portion(part);
            }
            end.unreadable += walk.join().unwrap_or_else(|panic| resume_unwind(panic))?;
            Ok(end)
        })
    }
}

enum Seen {
    Lines(Vec<Line>, bool),
    NotText,
    TooLarge,
    Unreadable,
}

fn look_into(file: &Path, text: &Regex, what: &TextSearch) -> Seen {
    let mut bytes = vec![];
    let read = File::open(file).and_then(|file| {
        if file.metadata()?.len() <= what.limit {
            // One more than the limit: the file can grow while it is read.
            file.take(what.limit.saturating_add(1)).read_to_end(&mut bytes)?;
            return Ok(bytes.len() as u64 <= what.limit);
        }
        Ok(false)
    });
    match read {
        Err(_) => return Seen::Unreadable,
        Ok(false) => return Seen::TooLarge,
        Ok(true) => {}
    }
    match std::str::from_utf8(&bytes) {
        Ok(all) if !bytes.contains(&0) => {
            let (lines, more) = lines_with(all.strip_prefix(BOM).unwrap_or(all), text, what.lines);
            Seen::Lines(lines, more)
        }
        _ => Seen::NotText,
    }
}

fn lines_with(all: &str, text: &Regex, most: usize) -> (Vec<Line>, bool) {
    let mut lines = vec![];
    // The line that begins at `start` has the number `number`.
    let (mut start, mut number) = (0, 1);
    while let Some(hit) = text.find_at(all, start) {
        if lines.len() == most {
            return (lines, true);
        }
        while let Some(next) = after_line(all, start).filter(|next| *next <= hit.start()) {
            (start, number) = (next, number + 1);
        }
        let end = all[hit.end()..].find(['\r', '\n']).map_or(all.len(), |at| hit.end() + at);
        let before = &all[start..hit.start()];
        lines.push(Line {
            number,
            column: before.encode_utf16().count(),
            before: last_letters(before),
            hit: hit.as_str().into(),
            after: first_letters(&all[hit.end()..end]),
        });
        match after_line(all, start) {
            Some(next) => (start, number) = (next, number + 1),
            None => break,
        }
    }
    (lines, false)
}

/// Where the next line begins, if there is one.
fn after_line(all: &str, start: usize) -> Option<usize> {
    let end = start + all[start..].find(['\r', '\n'])?;
    Some(if all[end..].starts_with("\r\n") { end + 2 } else { end + 1 })
}

fn last_letters(text: &str) -> String {
    match text.char_indices().rev().nth(BEFORE) {
        Some((at, cut)) => format!("…{}", &text[at + cut.len_utf8()..]),
        None => text.trim_start().into(),
    }
}

fn first_letters(text: &str) -> String {
    match text.char_indices().nth(AFTER) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.into(),
    }
}
