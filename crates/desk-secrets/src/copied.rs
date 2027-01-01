//! The copy for the hand of the user, and its end.
use crate::{Hidden, SecretError};
use std::fmt;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// How long a copied value stays.
pub const STAYS: Duration = Duration::from_secs(30);
/// When another program holds the clipboard at the end of that time.
const AGAIN: Duration = Duration::from_secs(1);

/// The place of Windows for copied things, or what plays it in a test.
pub trait Clipboard: Send + 'static {
    /// Puts the value there and asks that it is kept in no history and in no cloud. When that
    /// cannot be asked, the value is not put there.
    fn put(&mut self, value: &Hidden) -> Result<(), SecretError>;

    /// Empties the place if it still holds this value. Anything else in it stays.
    fn clear(&mut self, value: &Hidden) -> Result<(), SecretError>;
}

/// What of ours is in the clipboard now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Holds {
    pub number: i64,
    pub left: Duration,
    /// Its time is over and another program does not let it be cleared. It is tried each second.
    pub late: bool,
}

struct Held {
    number: i64,
    value: Hidden,
    until: Instant,
    late: bool,
}

struct State {
    clipboard: Box<dyn Clipboard>,
    held: Option<Held>,
    over: bool,
}

impl State {
    fn clear(&mut self) -> Result<(), SecretError> {
        if let Some(held) = &self.held {
            self.clipboard.clear(&held.value)?;
            self.held = None;
        }
        Ok(())
    }
}

/// Copies a value and clears it when its time is over. One for the whole program: a second copy
/// takes the place of the first and begins the time anew.
///
/// Dropping it clears at once. A program that ends without dropping calls [`Copier::clear`]; one
/// that is killed leaves the value there.
pub struct Copier {
    shared: Arc<(Mutex<State>, Condvar)>,
    stays: Duration,
}

impl Copier {
    pub fn new(clipboard: impl Clipboard, stays: Duration) -> Self {
        let state = State { clipboard: Box::new(clipboard), held: None, over: false };
        let shared = Arc::new((Mutex::new(state), Condvar::new()));
        let theirs = Arc::clone(&shared);
        thread::spawn(move || watch(&theirs));
        Self { shared, stays }
    }

    /// `number` is the secret, for [`Copier::holds`]. Gives how long it stays.
    pub fn copy(&self, number: i64, value: Hidden) -> Result<Duration, SecretError> {
        let mut state = lock(&self.shared.0);
        // When this fails, an earlier copy keeps its time.
        state.clipboard.put(&value)?;
        state.held = Some(Held { number, value, until: Instant::now() + self.stays, late: false });
        self.shared.1.notify_all();
        Ok(self.stays)
    }

    /// Now, and not at the end of its time.
    pub fn clear(&self) -> Result<(), SecretError> {
        lock(&self.shared.0).clear()
    }

    /// Its time is over now. Comes back at once: it is cleared on the thread that waits for the end, and
    /// tried again each second while another program holds the clipboard.
    pub fn end_now(&self) {
        if let Some(held) = &mut lock(&self.shared.0).held {
            held.until = Instant::now();
        }
        self.shared.1.notify_all();
    }

    /// `None` when nothing of ours is there any more. What another program puts there is noticed
    /// only at the end of the time.
    pub fn holds(&self) -> Option<Holds> {
        lock(&self.shared.0).held.as_ref().map(|held| Holds {
            number: held.number,
            left: held.until.saturating_duration_since(Instant::now()),
            late: held.late,
        })
    }
}

impl fmt::Debug for Copier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Copier(…)")
    }
}

impl Drop for Copier {
    fn drop(&mut self) {
        let mut state = lock(&self.shared.0);
        let _ = state.clear();
        state.over = true;
        self.shared.1.notify_all();
    }
}

fn watch(shared: &(Mutex<State>, Condvar)) {
    let mut state = lock(&shared.0);
    while !state.over {
        let left = state.held.as_ref().map(|h| h.until.saturating_duration_since(Instant::now()));
        state = match left {
            None => shared.1.wait(state).unwrap_or_else(PoisonError::into_inner),
            Some(Duration::ZERO) => {
                if state.clear().is_err()
                    && let Some(held) = &mut state.held
                {
                    held.late = true;
                    held.until = Instant::now() + AGAIN;
                }
                state
            }
            Some(left) => {
                shared.1.wait_timeout(state, left).unwrap_or_else(PoisonError::into_inner).0
            }
        };
    }
}

/// A stand-in that panicked must not keep a value from being cleared.
fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}
