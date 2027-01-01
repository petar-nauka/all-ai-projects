//! The lock by a password, as it stands in the file: from the password Argon2id makes a key, and
//! that key opens the key of the file.
use crate::SecretError;
use crate::aead::{self, KEY, random};
use crate::digits::{bytes, digits};
use crate::error::refused;
use crate::hello::HelloLock;
use crate::hidden::{Hidden, wipe};
use argon2::{Algorithm, Argon2, Block, Params, Version};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_NOT_ENOUGH_MEMORY};
use windows_sys::Win32::Globalization::{NormalizationC, NormalizeString};

/// In signs. There is no other rule.
pub const SHORTEST_PASSWORD: usize = 15;

const SALT: usize = 16;
const PURPOSE: &[u8] = b"Project Desk, the key of the secrets";

/// What one try of a password costs, for him and for whoever guesses. It stands in the file, so a
/// later version can ask for more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cost {
    /// In KiB.
    pub memory: u32,
    pub rounds: u32,
    pub lanes: u32,
}

impl Cost {
    /// The second recommended choice of RFC 9106.
    pub const USUAL: Self = Self { memory: 64 * 1024, rounds: 3, lanes: 4 };
    /// More than this in a file is damage, or somebody who wants to stop the computer.
    const MOST: Self = Self { memory: 1024 * 1024, rounds: 10, lanes: 16 };

    fn is_sane(self) -> bool {
        let most = Self::MOST;
        self.memory <= most.memory && self.rounds <= most.rounds && self.lanes <= most.lanes
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct PasswordLock {
    cost: Cost,
    salt: String,
    /// The key of the file, closed. It is another one after each change of the password, so it
    /// tells one lock from another.
    pub(crate) key: String,
    /// The same key a second time. Each password begins without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) hello: Option<HelloLock>,
    #[serde(flatten)]
    more: Map<String, Value>,
}

impl PasswordLock {
    /// A new key for a file, and the lock that gives it back for this password. Takes one from [`typed`].
    pub(crate) fn new(password: &Hidden, cost: Cost) -> Result<(Self, Hidden), SecretError> {
        let mut salt = [0; SALT];
        random(&mut salt)?;
        let mut key = Hidden::raw(vec![0; KEY]);
        random(key.bytes_mut())?;
        let closed = aead::close(&made_of(password, &salt, cost)?, key.bytes(), PURPOSE)?;
        let lock =
            Self { cost, salt: digits(&salt), key: digits(&closed), hello: None, more: Map::new() };
        Ok((lock, key))
    }

    /// Slow on purpose.
    pub(crate) fn open(&self, password: &Hidden) -> Result<Hidden, SecretError> {
        let salt = bytes(&self.salt).filter(|salt| salt.len() == SALT);
        let (Some(salt), Some(closed)) = (salt, bytes(&self.key)) else {
            return Err(SecretError::Damaged);
        };
        let key = aead::open(&made_of(password, &salt, self.cost)?, &closed, PURPOSE)?;
        let key = key.ok_or(SecretError::WrongPassword)?;
        if key.bytes().len() == KEY { Ok(key) } else { Err(SecretError::Damaged) }
    }
}

/// The memory in which Argon2 works. The key can be found from it, so it is wiped.
struct Blocks(Vec<Block>);

impl Blocks {
    fn new(count: usize) -> Result<Self, SecretError> {
        let mut blocks = Vec::new();
        let given = blocks.try_reserve_exact(count);
        given.map_err(|_| SecretError::Windows(ERROR_NOT_ENOUGH_MEMORY))?;
        blocks.resize(count, Block::new());
        Ok(Self(blocks))
    }
}

impl Drop for Blocks {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

fn made_of(password: &Hidden, salt: &[u8], cost: Cost) -> Result<Hidden, SecretError> {
    let params = Params::new(cost.memory, cost.rounds, cost.lanes, Some(KEY));
    let params = params.ok().filter(|_| cost.is_sane()).ok_or(SecretError::Damaged)?;
    let mut blocks = Blocks::new(params.block_count())?;
    let mut key = Hidden::raw(vec![0; KEY]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into_with_memory(
            password.bytes(),
            salt,
            key.bytes_mut(),
            blocks.0.as_mut_slice(),
        )
        .map_err(|_| SecretError::Damaged)?;
    Ok(key)
}

/// The password as it is used: the same letter typed in two ways is one (NFC), in the text of
/// Windows. Spaces count, at the ends too.
pub(crate) fn typed(password: &Hidden) -> Result<Hidden, SecretError> {
    let text = password.expose();
    // No sign takes more units there than bytes here, so the text does not grow out of its place.
    let mut given = Wide(Vec::with_capacity(text.len()));
    given.0.extend(text.encode_utf16());
    if given.0.is_empty() {
        return Ok(Hidden::raw(Vec::new()));
    }
    let units = i32::try_from(given.0.len()).map_err(|_| SecretError::WrongPassword)?;
    let mut made = Wide(Vec::new());
    loop {
        let place = if made.0.is_empty() { null_mut() } else { made.0.as_mut_ptr() };
        // SAFETY: both texts have the lengths that are given; without a place Windows only guesses
        // how long it must be.
        let said = unsafe {
            NormalizeString(NormalizationC, given.0.as_ptr(), units, place, made.0.len() as i32)
        };
        let next = if said > 0 && !made.0.is_empty() {
            let mut bytes = Vec::with_capacity(said as usize * 2);
            bytes.extend(made.0[..said as usize].iter().flat_map(|unit| unit.to_le_bytes()));
            return Ok(Hidden::raw(bytes));
        } else if said > 0 {
            said
        } else {
            match refused() {
                // Then it is a better guess, with a minus.
                SecretError::Windows(ERROR_INSUFFICIENT_BUFFER)
                    if said.unsigned_abs() as usize > made.0.len() =>
                {
                    said.saturating_neg()
                }
                other => return Err(other),
            }
        };
        made = Wide(vec![0; next as usize]);
    }
}

/// A new password must be long enough, and typed twice the same.
pub(crate) fn chosen(password: &Hidden, again: &Hidden) -> Result<(Hidden, Hidden), SecretError> {
    if password.expose().chars().count() < SHORTEST_PASSWORD {
        return Err(SecretError::ShortPassword);
    }
    let (password, again) = (typed(password)?, typed(again)?);
    if password.bytes() != again.bytes() {
        return Err(SecretError::PasswordsDiffer);
    }
    Ok((password, again))
}

/// A text of Windows that is wiped.
struct Wide(Vec<u16>);

impl Drop for Wide {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LITTLE: Cost = Cost { memory: 64, rounds: 1, lanes: 1 };

    fn hidden(text: &str) -> Hidden {
        Hidden::new(text.into())
    }

    /// Argon2id is the one that others mean by this name: the vector that `argon2-cffi` and the
    /// reference program give for it.
    #[test]
    fn the_key_is_the_one_that_others_make() {
        let made =
            made_of(&hidden("password"), b"somesalt", Cost { memory: 65536, rounds: 2, lanes: 1 });
        let expected = "09316115d5cf24ed5a15a31a3ba326e5cf32edc24702987c02b6566f61913cf7";
        assert_eq!(digits(made.unwrap().bytes()), expected);
    }

    #[test]
    fn only_the_same_password_opens_it() {
        let password = typed(&hidden("четири къси думи тук")).unwrap();
        let (lock, key) = PasswordLock::new(&password, LITTLE).unwrap();
        assert_eq!(lock.open(&password).unwrap().bytes(), key.bytes());
        for other in ["четири къси думи ту", "Четири къси думи тук", "четири къси думи тук ", ""]
        {
            let opened = lock.open(&typed(&hidden(other)).unwrap());
            assert!(matches!(opened, Err(SecretError::WrongPassword)), "{other}");
        }
        let (next, other) = PasswordLock::new(&password, LITTLE).unwrap();
        assert!(next.key != lock.key && next.salt != lock.salt && other.bytes() != key.bytes());
    }

    #[test]
    fn the_same_letters_typed_in_two_ways_are_one() {
        // „й“ as one sign, and as „и“ with a mark over it.
        let (one, two) = ("чай\u{439}", "ча\u{438}\u{306}\u{438}\u{306}");
        assert_eq!(typed(&hidden(one)).unwrap().bytes(), typed(&hidden(two)).unwrap().bytes());
        // Three times as long after it, by the tables of Unicode.
        let grows = "\u{1D160}".repeat(50);
        assert_eq!(typed(&hidden(&grows)).unwrap().bytes().len(), 50 * 3 * 4);
        assert!(typed(&hidden("")).unwrap().bytes().is_empty());
    }

    #[test]
    fn numbers_that_are_too_large_or_make_no_sense_are_damage() {
        let password = typed(&hidden("four short words here")).unwrap();
        let (good, _) = PasswordLock::new(&password, LITTLE).unwrap();
        for cost in [
            Cost { memory: 2 * 1024 * 1024, ..LITTLE },
            Cost { memory: u32::MAX, ..LITTLE },
            Cost { rounds: 11, ..LITTLE },
            Cost { lanes: u32::MAX, ..LITTLE },
            Cost { memory: 0, ..LITTLE },
            Cost { rounds: 0, ..LITTLE },
            Cost { lanes: 0, ..LITTLE },
        ] {
            let lock = PasswordLock { cost, ..good.clone() };
            assert!(matches!(lock.open(&password), Err(SecretError::Damaged)), "{cost:?}");
        }
        for salt in ["", "00", "zz"] {
            let lock = PasswordLock { salt: salt.into(), ..good.clone() };
            assert!(matches!(lock.open(&password), Err(SecretError::Damaged)), "{salt}");
        }
    }

    #[test]
    fn a_new_one_is_long_enough_and_typed_twice_the_same() {
        let of = |one: &str, two: &str| chosen(&hidden(one), &hidden(two)).map(|_| ());
        assert!(matches!(of("четиринайсет14", "четиринайсет14"), Err(SecretError::ShortPassword)));
        assert!(matches!(
            of("петнайсет знака", "петнайсет знакa"),
            Err(SecretError::PasswordsDiffer)
        ));
        assert!(of("петнайсет знака", "петнайсет знака").is_ok());
    }
}
