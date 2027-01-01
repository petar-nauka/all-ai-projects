//! How much memory and processor each session takes. Every session runs in a group of Windows with
//! all that it starts, so nothing is guessed by a name: the caller gives the numbers of each group,
//! and one question to Windows gives all processes. Nothing is written anywhere and nothing is
//! started, ended or changed.

mod count;
mod win;

pub use count::{Before, Client, Computer, Group, Load, Program, Row};

use count::{Clock, Is};
use std::collections::HashMap;
use std::io::Result;
use std::time::SystemTime;

/// Who asks again and again. A share of the processor is what was used between two questions, so the
/// first one has none.
#[derive(Default)]
pub struct Loads {
    before: Option<count::Last>,
    /// Which client a process of a group is, by its number and its start: the file of each is asked
    /// for once.
    clients: HashMap<(u32, u64), count::Is>,
    /// Also a second program that has only just begun is told apart.
    young: bool,
}

impl Loads {
    /// For one question before something is stopped: a second program counts however young it is. For
    /// a list that would be too much, since Claude Code starts itself for a moment too.
    pub fn before_a_stop() -> Self {
        Self { young: true, ..Self::default() }
    }

    /// The next reading begins anew: nobody has looked for a while, and a share over that time would
    /// say nothing of now.
    pub fn forget(&mut self) {
        *self = Self { young: self.young, ..Self::default() };
    }

    /// Asks Windows once for all processes. `own` is the number of the window.
    pub fn read(&mut self, own: u32, groups: &[Group]) -> Result<Load> {
        let (computer, all) = (win::computer()?, win::processes()?);
        let known = std::mem::take(&mut self.clients);
        let mut asked = HashMap::new();
        let mut client = |p: &win::Process| {
            let key = (p.id, p.began);
            let is = known.get(&key).copied();
            let is = is.unwrap_or_else(|| {
                // By the name alone where that is enough.
                if let Some(one) = count::client(&p.name, None) {
                    return Is::Client(one);
                }
                let Some(file) = win::file(p.id) else { return Is::NotKnown };
                count::client(&p.name, Some(&file)).map_or(Is::Other, Is::Client)
            });
            // What was not said is asked for again.
            if is != Is::NotKnown {
                asked.insert(key, is);
            }
            is
        };
        let clock = Clock {
            now: count::since_1601(SystemTime::now()),
            stays: if self.young { 0 } else { count::STAYS },
        };
        let last = self.before.as_ref();
        let (load, now) = count::count(own, groups, computer, &all, clock, &mut client, last);
        (self.before, self.clients) = (Some(now), asked);
        Ok(load)
    }
}
