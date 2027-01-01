//! The password, the key that is made of it, and what locks with that key. All of the arithmetic
//! is done by Windows (CNG).

use crate::Refused;
use std::fmt;
use std::io;
use std::ptr::{null, null_mut};
use std::sync::atomic::{Ordering, compiler_fence};
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_AES_ECB_ALG_HANDLE, BCRYPT_ALG_HANDLE, BCRYPT_HASH_HANDLE, BCRYPT_HMAC_SHA1_ALG_HANDLE,
    BCRYPT_HMAC_SHA256_ALG_HANDLE, BCRYPT_KEY_HANDLE, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
    BCryptCreateHash, BCryptDeriveKeyPBKDF2, BCryptDestroyHash, BCryptDestroyKey, BCryptEncrypt,
    BCryptFinishHash, BCryptGenRandom, BCryptGenerateSymmetricKey, BCryptHashData,
};

/// No shorter password locks a file: the form allows only a quick key, so the length has to hold.
const SHORTEST: usize = 12;
/// 7-Zip 25.01 says of a longer one that it is wrong, although it is the right one.
const LONGEST: usize = 99;
/// Without those that are taken for one another: 0 and o, 1 and l and i.
const SIGNS: &[u8; 31] = b"23456789abcdefghjkmnpqrstuvwxyz";
const GROUPS: usize = 4;
const IN_GROUP: usize = 4;
/// Fixed by the form (AE-2). Another program would not find the key with another number.
const ROUNDS: u64 = 1000;
const BLOCK: usize = 16;
const AES: usize = 32;
const MAC: usize = 32;
const VERIFIER: usize = 2;

pub const SALT: usize = 16;
pub type Salt = [u8; SALT];

/// What the user typed. It is not printed and not copied, and its place in memory is wiped when it
/// is let go. What the page or Windows made of it on the way here is not reached by that.
pub struct Password(Vec<u8>);

impl Password {
    /// Takes the text over, so that no second copy of it stays. Give it a text that was made in
    /// one piece: one that grew has left its earlier pieces in memory.
    pub fn new(text: String) -> Self {
        Self(text.into_bytes())
    }

    /// One that nobody guesses, and that is easily written down: 16 signs in four groups, with
    /// about 79 bits by chance.
    pub fn made_up() -> io::Result<Self> {
        let mut new = Self(Vec::with_capacity(GROUPS * (IN_GROUP + 1)));
        let mut count = 0;
        while count < GROUPS * IN_GROUP {
            let [mut byte] = random::<1>()?;
            // The rest of 256 would make the first signs come more often.
            if usize::from(byte) < 256 / SIGNS.len() * SIGNS.len() {
                if count > 0 && count % IN_GROUP == 0 {
                    new.0.push(b'-');
                }
                new.0.push(SIGNS[usize::from(byte) % SIGNS.len()]);
                count += 1;
            }
            wipe(std::slice::from_mut(&mut byte));
        }
        Ok(new)
    }

    /// Whether a file may be locked with it. For the opening none of this is asked.
    pub fn good(&self) -> Result<(), Refused> {
        let ends = [self.0.first(), self.0.last()];
        let plain = self.0.iter().all(|b| (b' '..=b'~').contains(b));
        if !plain || ends.contains(&Some(&b' ')) {
            return Err(Refused::PasswordSigns);
        }
        if self.0.len() < SHORTEST {
            return Err(Refused::ShortPassword);
        }
        if self.0.len() > LONGEST {
            return Err(Refused::LongPassword);
        }
        Ok(())
    }

    /// The text itself, to be shown to him once. Who calls this answers for where it goes.
    pub fn expose(&self) -> &str {
        // Only text is ever put in.
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl fmt::Debug for Password {
    /// Not even its length.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(…)")
    }
}

impl Drop for Password {
    fn drop(&mut self) {
        // What lies behind the end too.
        self.0.resize(self.0.capacity(), 0);
        wipe(&mut self.0);
    }
}

/// Writes zeros in a way that the compiler does not leave out.
fn wipe(place: &mut [u8]) {
    for one in place {
        // SAFETY: the reference is valid for a write.
        unsafe { std::ptr::write_volatile(one, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Bytes that nobody can foresee.
pub fn random<const N: usize>() -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    // SAFETY: the length is that of the array.
    let status = unsafe {
        BCryptGenRandom(null_mut(), bytes.as_mut_ptr(), N as u32, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
    };
    done(status)?;
    Ok(bytes)
}

fn done(status: i32) -> io::Result<()> {
    if status < 0 { Err(io::Error::other(format!("CNG {status:#010x}"))) } else { Ok(()) }
}

/// Made of the password and the salt of one file. It opens that file only, and is wiped as the
/// password is.
pub struct Key(Box<[u8; AES + MAC + VERIFIER]>);

impl Key {
    pub fn of(password: &Password, salt: &Salt) -> io::Result<Self> {
        let mut key = Self(Box::new([0; AES + MAC + VERIFIER]));
        derive(&password.0, salt, ROUNDS, &mut *key.0)?;
        Ok(key)
    }

    /// The two bytes by which other programs tell a wrong password.
    pub fn verifier(&self) -> [u8; VERIFIER] {
        [self.0[AES + MAC], self.0[AES + MAC + 1]]
    }

    fn mac(&self) -> &[u8] {
        &self.0[AES..AES + MAC]
    }

    /// What only somebody with this key could write about these bytes. It is made from the 32
    /// bytes in the middle of the key, for which a password costs three runs of the slow rounds;
    /// for the two bytes of the form it costs one. So it helps nobody to try passwords.
    pub fn sign(&self, bytes: &[&[u8]]) -> io::Result<[u8; 16]> {
        let mut mac = Mac::new(BCRYPT_HMAC_SHA256_ALG_HANDLE, self.mac())?;
        bytes.iter().try_for_each(|bytes| mac.add(bytes))?;
        let whole: [u8; 32] = mac.end()?;
        Ok(std::array::from_fn(|at| whole[at]))
    }

    /// The sum of the locked bytes, as the form has it.
    pub fn sum(&self) -> io::Result<Mac> {
        Mac::new(BCRYPT_HMAC_SHA1_ALG_HANDLE, self.mac())
    }

    pub fn cipher(&self) -> io::Result<Cipher> {
        let mut key = null_mut();
        // SAFETY: the length is that of the secret, and Windows keeps the object of the key itself.
        done(unsafe {
            BCryptGenerateSymmetricKey(
                BCRYPT_AES_ECB_ALG_HANDLE,
                &mut key,
                null_mut(),
                0,
                self.0.as_ptr(),
                AES as u32,
                0,
            )
        })?;
        Ok(Cipher { key, counters: vec![], stream: vec![] })
    }
}

impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Key(…)")
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        wipe(&mut *self.0);
    }
}

/// PBKDF2 with HMAC of SHA-1.
fn derive(password: &[u8], salt: &[u8], rounds: u64, to: &mut [u8]) -> io::Result<()> {
    // SAFETY: each length is that of its slice. A password without a sign has a good address too.
    done(unsafe {
        BCryptDeriveKeyPBKDF2(
            BCRYPT_HMAC_SHA1_ALG_HANDLE,
            password.as_ptr(),
            password.len() as u32,
            salt.as_ptr(),
            salt.len() as u32,
            rounds,
            to.as_mut_ptr(),
            to.len() as u32,
            0,
        )
    })
}

/// A sum that needs a key.
pub struct Mac(BCRYPT_HASH_HANDLE);

impl Mac {
    fn new(kind: BCRYPT_ALG_HANDLE, key: &[u8]) -> io::Result<Self> {
        let mut hash = null_mut();
        // SAFETY: the length is that of the key, and Windows keeps the object of the sum itself.
        done(unsafe {
            BCryptCreateHash(kind, &mut hash, null_mut(), 0, key.as_ptr(), key.len() as u32, 0)
        })?;
        Ok(Self(hash))
    }

    pub fn add(&mut self, bytes: &[u8]) -> io::Result<()> {
        for piece in bytes.chunks(1 << 30) {
            // SAFETY: the length is that of the piece.
            done(unsafe { BCryptHashData(self.0, piece.as_ptr(), piece.len() as u32, 0) })?;
        }
        Ok(())
    }

    /// `N` is the whole length of this kind of sum.
    pub fn end<const N: usize>(self) -> io::Result<[u8; N]> {
        let mut sum = [0; N];
        // SAFETY: the length is that of the array.
        done(unsafe { BCryptFinishHash(self.0, sum.as_mut_ptr(), N as u32, 0) })?;
        Ok(sum)
    }
}

impl Drop for Mac {
    fn drop(&mut self) {
        // SAFETY: it was made by `new` and is not used after this.
        unsafe { BCryptDestroyHash(self.0) };
    }
}

/// AES-256 that counts from 1, the lowest byte first, as the form has it. The same work locks and
/// opens, at any place of the part. Nothing may be locked twice at one place with one key.
pub struct Cipher {
    key: BCRYPT_KEY_HANDLE,
    counters: Vec<u8>,
    stream: Vec<u8>,
}

impl Cipher {
    /// `at` is where these bytes stand in the part.
    pub fn turn(&mut self, at: u64, bytes: &mut [u8]) -> io::Result<()> {
        if bytes.is_empty() {
            return Ok(());
        }
        let (first, skip) = (at / BLOCK as u64, (at % BLOCK as u64) as usize);
        let blocks = (skip + bytes.len()).div_ceil(BLOCK);
        self.counters.clear();
        for n in (first + 1..).take(blocks) {
            self.counters.extend(u128::from(n).to_le_bytes());
        }
        self.stream.resize(self.counters.len(), 0);
        let len = u32::try_from(self.counters.len()).map_err(io::Error::other)?;
        let mut made = 0;
        // SAFETY: both are `len` bytes long and are not the same place. Whole blocks need nothing
        // at the end, and this mode has no beginning of its own.
        done(unsafe {
            BCryptEncrypt(
                self.key,
                self.counters.as_ptr(),
                len,
                null(),
                null_mut(),
                0,
                self.stream.as_mut_ptr(),
                len,
                &mut made,
                0,
            )
        })?;
        bytes.iter_mut().zip(&self.stream[skip..]).for_each(|(byte, with)| *byte ^= with);
        Ok(())
    }
}

impl Drop for Cipher {
    fn drop(&mut self) {
        // SAFETY: it was made by `cipher` and is not used after this.
        unsafe { BCryptDestroyKey(self.key) };
        wipe(&mut self.stream);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex;

    /// The examples of RFC 6070.
    #[test]
    fn a_key_is_made_as_the_standard_says() {
        for (rounds, wanted) in [
            (1, "0c60c80f961f0e71f3a9b524af6012062fe037a6"),
            (2, "ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957"),
            (4096, "4b007901b765489abead49d926f721d065a429c1"),
        ] {
            let mut key = [0; 20];
            derive(b"password", b"salt", rounds, &mut key).unwrap();
            assert_eq!(hex(&key), wanted, "{rounds}");
        }
    }

    /// The key of the form, with the real number of rounds.
    #[test]
    fn a_password_with_one_other_letter_has_nothing_in_common_with_it() {
        let salt = random().unwrap();
        let key = |text: &str| Key::of(&Password::new(text.into()), &salt).unwrap();
        let sign = |text: &str| u128::from_le_bytes(key(text).sign(&[b"x"]).unwrap());
        assert_eq!(sign("Made-up.Pass 12"), sign("Made-up.Pass 12"));
        for other in ["Made-up.Pass 13", "made-up.Pass 12", "Made-up.Pass 1"] {
            let differ = (sign("Made-up.Pass 12") ^ sign(other)).count_ones();
            assert!((35..=93).contains(&differ), "{other}: {differ} of 128 bits");
        }
    }

    #[test]
    fn it_opens_from_any_place_what_was_locked_in_one_piece() {
        let key = Key::of(&Password::new("x".into()), &random().unwrap()).unwrap();
        let open: Vec<u8> = (0..1000_u32).map(|n| (n * 31 % 251) as u8).collect();
        let mut locked = open.clone();
        key.cipher().unwrap().turn(0, &mut locked).unwrap();
        assert!(locked != open);
        let mut cipher = key.cipher().unwrap();
        for (at, len) in [(0, 1000), (1, 15), (15, 2), (16, 16), (500, 333), (999, 1), (7, 0)] {
            let mut some = locked[at..at + len].to_vec();
            cipher.turn(at as u64, &mut some).unwrap();
            assert_eq!(some, open[at..at + len], "{at} {len}");
        }
    }

    #[test]
    fn it_is_not_printed_and_wiping_leaves_zeros() {
        let password = Password::new("Made-up.Pass 12".into());
        assert_eq!(format!("{password:?}"), "Password(…)");
        let key = Key::of(&password, &[0; SALT]).unwrap();
        assert_eq!(format!("{key:?}"), "Key(…)");
        let mut bytes = *b"example";
        wipe(&mut bytes);
        assert_eq!(bytes, [0; 7]);
    }
}
