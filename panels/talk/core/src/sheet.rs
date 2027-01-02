//! What stands in a conversation, and what of it the page has not seen yet. The maker of the
//! conversation tells what happens; nothing here speaks with a program, and nothing here answers
//! a request: only [`Sheet::settled`] takes one away, with what the person or the program did.

use crate::glance::{Beside, Glance};
use crate::view::{By, Entry, Request, Waits};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};

/// How many sheets were made since the start of the program.
static MADE: AtomicU64 = AtomicU64::new(0);

/// `O` are the kinds of entry that only this program has. `K` names a message or a use of a tool
/// that comes in parts, by the words of the program. `R` is what the maker needs to answer a
/// request.
#[derive(Debug)]
pub struct Sheet<O, K, R> {
    entries: Vec<Entry<O>>,
    changed: BTreeSet<usize>,
    added: BTreeMap<usize, String>,
    /// The page must forget what it has.
    whole: bool,
    /// The entry of each message and each use of a tool.
    items: HashMap<K, usize>,
    asked: BTreeMap<u32, Asked<R>>,
    /// How many were asked since the beginning: no number is given twice.
    requests: u32,
    /// No other sheet has this number, also not the next one of the same conversation.
    made: u64,
}

#[derive(Debug)]
struct Asked<R> {
    of: R,
    /// Its place in the conversation.
    at: usize,
}

/// What the page has not seen yet, for an [`Update`](crate::Update).
#[derive(Debug, PartialEq)]
pub struct Changed<O> {
    pub whole: bool,
    pub entries: Vec<(usize, Entry<O>)>,
    pub added: Vec<(usize, String)>,
}

impl<O, K, R> Default for Sheet<O, K, R> {
    fn default() -> Self {
        Self {
            entries: vec![],
            changed: BTreeSet::new(),
            added: BTreeMap::new(),
            whole: false,
            items: HashMap::new(),
            asked: BTreeMap::new(),
            requests: 0,
            made: MADE.fetch_add(1, Ordering::Relaxed),
        }
    }
}

impl<O: Clone, K: Eq + Hash, R> Sheet<O, K, R> {
    pub fn entries(&self) -> &[Entry<O>] {
        &self.entries
    }

    /// Puts something at the end. Gives its place.
    pub fn push(&mut self, entry: Entry<O>) -> usize {
        self.entries.push(entry);
        self.changed.insert(self.entries.len() - 1);
        self.entries.len() - 1
    }

    /// Changes what stands at a place that [`Sheet::push`] gave. Nothing when the sheet was
    /// cleared since then.
    pub fn change(&mut self, at: usize, how: impl FnOnce(&mut Entry<O>)) {
        if let Some(entry) = self.entries.get_mut(at) {
            how(entry);
            self.changed.insert(at);
        }
    }

    /// A part of a text. The first one begins an answer, which `by` wrote.
    pub fn text(&mut self, key: K, more: &str, by: Option<&By>) {
        let at = match self.items.get(&key) {
            Some(at) => *at,
            None => {
                let by = by.cloned();
                let at = self.push(Entry::Answer { text: String::new(), finished: false, by });
                self.items.insert(key, at);
                at
            }
        };
        if let Entry::Answer { text, .. } = &mut self.entries[at] {
            text.push_str(more);
            self.added.entry(at).or_default().push_str(more);
        }
    }

    /// A whole message, or a tool and later its result: it takes the place of what came before
    /// under the same key.
    pub fn item(&mut self, key: K, entry: Entry<O>) {
        match self.items.get(&key) {
            Some(&at) => self.change(at, |old| *old = entry),
            None => {
                let at = self.push(entry);
                self.items.insert(key, at);
            }
        }
    }

    /// The keys are those of a program that has ended: another one can give the same again.
    pub fn forget_keys(&mut self) {
        self.items.clear();
    }

    /// A request or a question begins to wait for the person. `entry` gets its number, by which the
    /// page answers.
    pub fn wait(&mut self, of: R, entry: impl FnOnce(u32) -> Entry<O>) -> u32 {
        self.requests += 1;
        let number = self.requests;
        let at = self.push(entry(number));
        self.asked.insert(number, Asked { of, at });
        number
    }

    /// It does not wait any more, and this is why. Nothing when it did not wait.
    pub fn settled(&mut self, number: u32, how: Waits) {
        let Some(asked) = self.asked.remove(&number) else { return };
        self.change(asked.at, |entry| entry.settle(how));
    }

    /// Changes the entry of a request that waits.
    pub fn change_asked(&mut self, number: u32, how: impl FnOnce(&mut Entry<O>)) {
        if let Some(at) = self.asked.get(&number).map(|asked| asked.at) {
            self.change(at, how);
        }
    }

    /// Those that wait, the oldest first, each with what the maker keeps of it.
    pub fn asked(&self) -> impl Iterator<Item = (u32, &R, &Entry<O>)> {
        self.asked.iter().map(|(number, asked)| (*number, &asked.of, &self.entries[asked.at]))
    }

    /// Of one that waits: what the maker keeps of it.
    pub fn of(&self, number: u32) -> Option<&R> {
        self.asked.get(&number).map(|asked| &asked.of)
    }

    pub fn waiting(&self) -> usize {
        self.asked.len()
    }

    /// How many requests and questions came since the beginning.
    pub fn requests(&self) -> u32 {
        self.requests
    }

    /// The first that waits: its number, and in one short line what it is about.
    pub fn first(&self) -> Option<(u32, Option<String>)> {
        self.asked().next().map(|(number, _, entry)| (number, entry.asks()))
    }

    /// The first that waits, for an answer without opening the conversation. `beside` says what only the
    /// maker knows of it. Nothing when that one is no command and no change of files.
    pub fn glance(&self, beside: impl FnOnce(&R, &Request) -> Beside) -> Option<Glance> {
        let (_, of, entry) = self.asked().next()?;
        let Entry::Request(request) = entry else { return None };
        Glance::of(self.made, request, self.waiting() - 1, beside(of, request))
    }

    /// Nobody waits for any of these any more: the turn that asked is over, or the program.
    pub fn none_waits(&mut self) {
        for number in self.asked.keys().copied().collect::<Vec<_>>() {
            self.settled(number, Waits::Gone);
        }
    }

    /// An error of which the program tells while it works. The same one again, with nothing
    /// between, stands there once.
    pub fn trouble(&mut self, message: String, goes_on: bool) {
        match self.entries.last_mut() {
            Some(Entry::Trouble { why, goes_on: before }) if *why == message => {
                *before = goes_on;
                self.changed.insert(self.entries.len() - 1);
            }
            _ => {
                self.push(Entry::Trouble { why: message, goes_on });
            }
        }
    }

    /// The turn ended well, and this is how long it took: measured, or kept from an earlier time.
    /// When it is not known, nothing is told.
    pub fn worked(&mut self, turn: &str, ms: u64) {
        self.push(Entry::Worked { turn: turn.into(), ms });
    }

    /// The turn ended before its end: the person stopped it.
    pub fn interrupted(&mut self, why: String) {
        self.push(Entry::TurnEnded { how: "interrupted", why });
    }

    /// The program ended in the middle of the turn.
    pub fn lost(&mut self) {
        self.push(Entry::TurnEnded { how: "lost", why: String::new() });
    }

    /// The turn ended with an error. A program can tell of it and then end the turn with the same
    /// words. They are said once.
    pub fn failed(&mut self, why: String) {
        let ends = |e: &Entry<O>| {
            matches!(
                e,
                Entry::TurnEnded { .. }
                    | Entry::Worked { .. }
                    | Entry::Person { middle: false, .. }
            )
        };
        let turn = self.entries.iter().rposition(ends).map_or(0, |at| at + 1);
        let said = |e: &Entry<O>| matches!(e, Entry::Trouble { why: told, .. } if *told == why);
        let told = self.entries[turn..].iter().rposition(said).map(|at| turn + at);
        match told {
            Some(at) if at + 1 == self.entries.len() => {
                self.change(at, |entry| *entry = Entry::TurnEnded { how: "failed", why });
            }
            // Something came between them: the words stay where they were said.
            Some(_) => {
                self.push(Entry::TurnEnded { how: "failed", why: String::new() });
            }
            None => {
                self.push(Entry::TurnEnded { how: "failed", why });
            }
        }
    }

    /// Another model than was thought wrote the answers from this place on.
    pub fn stamp(&mut self, from: usize, new: &By) {
        for at in from..self.entries.len() {
            if let Entry::Answer { by, .. } = &mut self.entries[at]
                && by.is_some()
                && by.as_ref() != Some(new)
            {
                *by = Some(new.clone());
                self.changed.insert(at);
            }
        }
    }

    /// Another conversation, or none, takes the place of this one. The page forgets all.
    pub fn clear(&mut self) {
        let requests = self.requests;
        *self = Self { whole: true, requests, ..Self::default() };
    }

    /// A conversation from before the closing, for a page that has nothing yet.
    pub fn restore(&mut self, entries: Vec<Entry<O>>) {
        self.entries = entries;
    }

    /// What has changed since the last time. A text that grew in an entry that is given whole is
    /// not given once more.
    pub fn take(&mut self) -> Changed<O> {
        let changed = std::mem::take(&mut self.changed);
        let added = std::mem::take(&mut self.added);
        Changed {
            whole: std::mem::take(&mut self.whole),
            entries: changed.iter().map(|&at| (at, self.entries[at].clone())).collect(),
            added: added.into_iter().filter(|(at, _)| !changed.contains(at)).collect(),
        }
    }

    /// Everything, for a page that comes. What was changed until now is in it.
    pub fn whole(&self) -> Vec<(usize, Entry<O>)> {
        self.entries.iter().cloned().enumerate().collect()
    }
}
