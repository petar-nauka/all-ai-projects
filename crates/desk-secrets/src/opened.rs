//! The key of a file while the lock is open. It is in the memory of this program alone, and there
//! it is encrypted by Windows between two uses.
use crate::SecretError;
use crate::error::refused;
use crate::hidden::{Hidden, wipe};
use std::fmt;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows_sys::Win32::Security::Cryptography::{
    CRYPTPROTECTMEMORY_BLOCK_SIZE, CRYPTPROTECTMEMORY_SAME_PROCESS, CryptProtectMemory,
    CryptUnprotectMemory,
};

/// So many wrong passwords in a row cost no time.
const FREE: u32 = 5;
/// And after them so long passes between two.
const PAUSE: Duration = Duration::from_secs(30);

/// Something in clear that waits for its next use. Only this process opens it. Also for a value that
/// outlives the lock: one that he allowed to a session until its end.
pub struct Guarded {
    bytes: Vec<u8>,
    long: usize,
}

impl Guarded {
    pub fn new(clear: &Hidden) -> Result<Self, SecretError> {
        let long = clear.bytes().len();
        let mut bytes = vec![0; long.next_multiple_of(CRYPTPROTECTMEMORY_BLOCK_SIZE as usize)];
        bytes[..long].copy_from_slice(clear.bytes());
        // SAFETY: the place is ours, and its length is a multiple of what Windows asks for.
        let done = unsafe {
            CryptProtectMemory(
                bytes.as_mut_ptr().cast(),
                bytes.len() as u32,
                CRYPTPROTECTMEMORY_SAME_PROCESS,
            )
        };
        if done == 0 {
            let why = refused();
            wipe(&mut bytes);
            return Err(why);
        }
        Ok(Self { bytes, long })
    }

    pub fn clear(&self) -> Result<Hidden, SecretError> {
        let mut clear = Hidden::raw(self.bytes.clone());
        let place = clear.bytes_mut();
        // SAFETY: as above.
        let done = unsafe {
            CryptUnprotectMemory(
                place.as_mut_ptr().cast(),
                place.len() as u32,
                CRYPTPROTECTMEMORY_SAME_PROCESS,
            )
        };
        if done == 0 {
            return Err(refused());
        }
        clear.cut(self.long);
        Ok(clear)
    }
}

impl fmt::Debug for Guarded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Guarded(…)")
    }
}

struct Key {
    /// Of which lock: the closed key as it stands in the file.
    of: String,
    key: Guarded,
}

#[derive(Default)]
struct Now {
    /// Goes up with each locking.
    turn: u64,
    key: Option<Key>,
}

impl Now {
    fn shut(&mut self) {
        self.turn += 1;
        self.key = None;
    }

    fn of(&mut self, lock: &str) -> Option<&mut Key> {
        if self.key.as_ref().is_some_and(|key| key.of != lock) {
            self.shut();
        }
        self.key.as_mut()
    }
}

#[derive(Default)]
struct Tries {
    wrong: u32,
    last: Option<Instant>,
}

/// One for all copies of a store.
#[derive(Default)]
pub(crate) struct Opened {
    now: Mutex<Now>,
    tries: Mutex<Tries>,
}

impl fmt::Debug for Opened {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Opened(…)")
    }
}

impl Opened {
    pub(crate) fn turn(&self) -> u64 {
        alone(&self.now).turn
    }

    /// `false` when it was locked since `turn`: Windows may have been locked while the password was
    /// tried, and then it does not come open behind that.
    pub(crate) fn open(&self, turn: u64, of: &str, key: &Hidden) -> Result<bool, SecretError> {
        let key = Guarded::new(key)?;
        let mut now = alone(&self.now);
        if now.turn != turn {
            return Ok(false);
        }
        now.key = Some(Key { of: of.into(), key });
        Ok(true)
    }

    pub(crate) fn key(&self, of: &str) -> Result<Hidden, SecretError> {
        alone(&self.now).of(of).ok_or(SecretError::Locked)?.key.clear()
    }

    pub(crate) fn is_open(&self, of: &str) -> bool {
        alone(&self.now).of(of).is_some()
    }

    /// Of any lock.
    pub(crate) fn holds_key(&self) -> bool {
        alone(&self.now).key.is_some()
    }

    pub(crate) fn shut(&self) {
        alone(&self.now).shut();
    }

    /// One try of a password after the other. The pause slows a person; a program that has the file
    /// does not come through here.
    pub(crate) fn attempt<T>(
        &self,
        attempt: impl FnOnce() -> Result<T, SecretError>,
    ) -> Result<T, SecretError> {
        let mut tries = alone(&self.tries);
        if tries.wrong >= FREE
            && let Some(left) = tries.last.and_then(|last| PAUSE.checked_sub(last.elapsed()))
            && !left.is_zero()
        {
            return Err(SecretError::Wait(left));
        }
        let done = attempt();
        match done {
            Ok(_) => *tries = Tries::default(),
            Err(SecretError::WrongPassword) => {
                tries.wrong += 1;
                tries.last = Some(Instant::now());
            }
            Err(_) => {}
        }
        done
    }
}

/// A thread that ended badly has left nothing half done here.
fn alone<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> Hidden {
        Hidden::raw(b"example-key-of-32-bytes-not-real".to_vec())
    }

    #[test]
    fn what_waits_is_not_there_in_clear() {
        for text in ["example-key-of-32-bytes-not-real", "short", "seventeen signs !"] {
            let guarded = Guarded::new(&Hidden::new(text.into())).unwrap();
            assert!(!guarded.bytes.windows(5).any(|w| text.as_bytes().windows(5).any(|t| t == w)));
            assert_eq!(guarded.clear().unwrap().expose(), text);
            assert_eq!(guarded.clear().unwrap().expose(), text, "a second time");
        }
    }

    #[test]
    fn it_is_open_for_one_lock() {
        let opened = Opened::default();
        assert!(matches!(opened.key("a"), Err(SecretError::Locked)));
        assert!(!opened.is_open("a"));
        assert!(opened.open(opened.turn(), "a", &key()).unwrap());
        assert_eq!(opened.key("a").unwrap().bytes(), key().bytes());
        assert!(opened.is_open("a"));
        // Another lock in the file: somebody changed the password. The old key is let go.
        assert!(matches!(opened.key("b"), Err(SecretError::Locked)));
        assert!(matches!(opened.key("a"), Err(SecretError::Locked)));
    }

    #[test]
    fn it_does_not_come_open_behind_a_locking() {
        let opened = Opened::default();
        let turn = opened.turn();
        opened.shut();
        assert!(!opened.open(turn, "a", &key()).unwrap());
        assert!(matches!(opened.key("a"), Err(SecretError::Locked)));
    }

    #[test]
    fn after_five_wrong_ones_there_is_a_pause() {
        let opened = Opened::default();
        let wrong = || opened.attempt(|| Err::<(), _>(SecretError::WrongPassword));
        for _ in 0..4 {
            assert!(matches!(wrong(), Err(SecretError::WrongPassword)));
        }
        opened.attempt(|| Ok(())).unwrap();
        for n in 0..5 {
            assert!(matches!(wrong(), Err(SecretError::WrongPassword)), "{n} after a right one");
        }
        // Not even tried, the right one too.
        let tried = opened.attempt(|| -> Result<(), _> { panic!("tried") });
        assert!(matches!(tried, Err(SecretError::Wait(left)) if left <= PAUSE));
        alone(&opened.tries).last = Instant::now().checked_sub(PAUSE);
        assert!(matches!(wrong(), Err(SecretError::WrongPassword)));
        assert!(matches!(wrong(), Err(SecretError::Wait(_))), "one, and a pause again");
        // Another trouble is no wrong password.
        alone(&opened.tries).last = Instant::now().checked_sub(PAUSE);
        assert!(opened.attempt(|| Err::<(), _>(SecretError::Damaged)).is_err());
        opened.attempt(|| Ok(())).unwrap();
        assert!(matches!(wrong(), Err(SecretError::WrongPassword)));
    }
}
