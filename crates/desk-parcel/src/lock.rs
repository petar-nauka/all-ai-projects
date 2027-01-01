//! A file that is locked. Outside it is a ZIP of two parts: open words on what this is, and
//! `project.zip`, which holds the usual file whole, locked with AES-256. So the names of the files
//! and of the sessions, how many they are and how long, are not to be seen; how long all of it is
//! can be. The form is that of WinZip, AE-2: other programs open it with the password.
//! <https://www.winzip.com/en/support/aes-encryption/>, version 1.04, read on 2026-12-29.
//!
//! The words at the end of the file carry three sums. By the first the right password is known for
//! certain, by the second everything outside the locked part, and the third needs no password: it
//! says whether the bytes by which a password is judged are whole. So a wrong password and a
//! damaged file are told apart.

use crate::cipher::{Cipher, Key, Mac, Password, SALT, Salt, random};
use crate::disk::{Guarded, ReadSeek};
use crate::zip::{self, Entry, Limits, Reader, Writer};
use crate::{Go, Refused, Step, hex};
use sha2::{Digest, Sha256};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};

/// Begins the words at the end of the file. After it: the form, and the three sums.
const MARK: &str = "Project Desk locked ";
const FORM: u32 = 1;
pub const INNER: &str = "project.zip";
/// The open words. Its name is in Latin letters, because `tar.exe` of Windows does not read
/// another and then says that something is wrong with the file.
pub const WORDS: &str = "README.txt";
/// What stands before the locked bytes: the salt, and two bytes to tell a wrong password.
const BEFORE: u64 = SALT as u64 + 2;
/// The sum after them, cut as the form says.
const AFTER: usize = 10;
const PIECE: usize = 64 * 1024;
/// The open words are short, and longer ones are not ours.
const LONGEST_WORDS: u64 = 64 * 1024;
/// What the two signatures are about, so that one is never taken for the other.
const OF_KEY: &[u8] = b"desk-parcel key";
const OF_REST: &[u8] = b"desk-parcel rest";

/// The file while it is written, from its beginning to its end and never back: two different
/// bytes at one place, locked with one key, would tell what they were.
pub struct Locker<'a> {
    out: Writer<Guarded<'a>>,
    words: Vec<u8>,
    salt: Salt,
    key: Key,
    cipher: Cipher,
    sum: Mac,
    at: u64,
    piece: Vec<u8>,
}

impl<'a> Locker<'a> {
    /// `most` is no less than what will be locked.
    pub fn begin(
        to: Guarded<'a>,
        password: &Password,
        words: Vec<u8>,
        time: u64,
        most: u64,
        limits: Limits,
    ) -> io::Result<Self> {
        let salt = random()?;
        let key = Key::of(password, &salt)?;
        let mut out = Writer::new(to, limits);
        let len = words.len() as u64;
        out.part(WORDS, time, len, false, &mut &words[..], &mut |_| true)
            .map_err(|_| ErrorKind::WriteZero)?;
        out.begin_locked(INNER, time, most + BEFORE + AFTER as u64)?;
        out.raw().write_all(&salt)?;
        out.raw().write_all(&key.verifier())?;
        let (cipher, sum) = (key.cipher()?, key.sum()?);
        Ok(Self { out, words, salt, key, cipher, sum, at: 0, piece: vec![] })
    }

    /// Writes the end, and gives back the file and its length.
    pub fn end(self) -> io::Result<(Guarded<'a>, u64)> {
        let Self { mut out, words, salt, key, sum, at, .. } = self;
        let sum: [u8; 20] = sum.end()?;
        out.raw().write_all(&sum[..AFTER])?;
        out.end_locked(at, BEFORE + at + AFTER as u64)?;
        let known = hex(&key.sign(&[OF_KEY, &salt])?);
        let rest = hex(&key.sign(&[OF_REST, &zip::list(out.parts()), &words])?);
        let own = own_sum(&salt, &key.verifier(), &known, &rest);
        out.end(&format!("{MARK}{FORM} {known} {rest} {own}"))
    }
}

impl Write for Locker<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let n = bytes.len().min(PIECE);
        self.piece.clear();
        self.piece.extend(&bytes[..n]);
        self.cipher.turn(self.at, &mut self.piece)?;
        self.sum.add(&self.piece)?;
        self.out.raw().write_all(&self.piece)?;
        self.at += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out.raw().flush()
    }
}

impl Seek for Locker<'_> {
    /// Only to where it is.
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        match to {
            SeekFrom::Start(at) if at == self.at => Ok(at),
            _ => Err(ErrorKind::Unsupported.into()),
        }
    }
}

/// The first half of a sum that needs no key, over what a password is judged by.
fn own_sum(salt: &Salt, verifier: &[u8], known: &str, rest: &str) -> String {
    let all = [&salt[..], verifier, known.as_bytes(), rest.as_bytes()].concat();
    hex(&Sha256::digest(all)[..16])
}

pub fn is_locked(words: &str) -> bool {
    words.starts_with(MARK)
}

/// A locked file that was looked at, and not opened yet.
pub struct Locked {
    from: Reader<Box<dyn ReadSeek>>,
    words: Vec<u8>,
    salt: Salt,
    known: String,
    rest: String,
    /// Where the locked bytes begin, and how many they are.
    begin: u64,
    len: u64,
}

fn damaged() -> Refused {
    Refused::Damaged(INNER.into())
}

impl Locked {
    /// `end` are the words at the end of the file.
    pub fn look(from: Box<dyn ReadSeek>, end: &str) -> Result<Self, Refused> {
        let mut said = end.strip_prefix(MARK).ok_or(Refused::Foreign)?.split(' ');
        match said.next().and_then(|form| form.parse::<u32>().ok()) {
            Some(FORM) => {}
            Some(form) if form > FORM => return Err(Refused::Newer),
            _ => return Err(damaged()),
        }
        let sums = [said.next(), said.next(), said.next(), said.next()];
        let [Some(known), Some(rest), Some(own), None] = sums else { return Err(damaged()) };

        let mut from = Reader::open(from).map_err(|e| match e {
            zip::Broken::Disk(e) => Refused::Disk(e),
            _ => damaged(),
        })?;
        let [open, inner] = <[Entry; 2]>::try_from(from.parts.clone()).map_err(|_| damaged())?;
        let is_ours = open.name == WORDS && !open.is_locked() && open.len <= LONGEST_WORDS;
        if !is_ours || inner.name != INNER || !inner.is_locked() {
            return Err(damaged());
        }
        let mut words = vec![];
        from.part(&open, &mut words, &mut |_| true).map_err(|e| crate::check::damaged(e, WORDS))?;
        let (at, len) = from.place(&inner).map_err(|e| crate::check::damaged(e, INNER))?;
        // The two lengths that the list has for it are one.
        if len != inner.len + BEFORE + AFTER as u64 {
            return Err(damaged());
        }
        let mut before = [0; BEFORE as usize];
        from.raw().seek(SeekFrom::Start(at))?;
        from.raw().read_exact(&mut before)?;
        let salt = std::array::from_fn(|at| before[at]);
        if own_sum(&salt, &before[SALT..], known, rest) != own {
            return Err(damaged());
        }
        let (known, rest) = (known.into(), rest.into());
        Ok(Self { from, words, salt, known, rest, begin: at + BEFORE, len: inner.len })
    }

    /// The key of this file, or that the password is not the one.
    pub fn key(&self, password: &Password) -> Result<Key, Refused> {
        let key = Key::of(password, &self.salt)?;
        if !self.is_of(&key)? {
            return Err(Refused::WrongPassword);
        }
        self.fits(&key)?;
        Ok(key)
    }

    /// Whether this is the file of the key, and all that is not locked in it is as it was written.
    pub fn fits(&self, key: &Key) -> Result<(), Refused> {
        if !self.is_of(key)? {
            return Err(damaged());
        }
        let list = zip::list(&self.from.parts);
        match hex(&key.sign(&[OF_REST, &list, &self.words])?) == self.rest {
            true => Ok(()),
            false => Err(Refused::Damaged(WORDS.into())),
        }
    }

    fn is_of(&self, key: &Key) -> io::Result<bool> {
        Ok(hex(&key.sign(&[OF_KEY, &self.salt])?) == self.known)
    }

    /// Reads all of the locked part and compares its sum. Before that nothing in it is believed.
    pub fn whole(&mut self, key: &Key, go: Go) -> Result<(), Refused> {
        let from = self.from.raw();
        from.seek(SeekFrom::Start(self.begin))?;
        let (mut sum, mut done, mut piece) = (key.sum()?, 0, vec![0; PIECE]);
        while done < self.len {
            let n = (self.len - done).min(PIECE as u64) as usize;
            from.read_exact(&mut piece[..n])?;
            sum.add(&piece[..n])?;
            done += n as u64;
            if !go(Step { done, all: self.len }) {
                return Err(Refused::Stopped);
            }
        }
        let mut told = [0; AFTER];
        from.read_exact(&mut told)?;
        let sum: [u8; 20] = sum.end()?;
        (sum[..AFTER] == told).then_some(()).ok_or_else(damaged)
    }

    /// The usual file that is in it. The key is that of an earlier look at the same file.
    pub fn inner(self, key: &Key) -> Result<Box<dyn ReadSeek>, Refused> {
        self.fits(key)?;
        let cipher = key.cipher()?;
        Ok(Box::new(Unlocked {
            from: self.from.into_raw(),
            cipher,
            begin: self.begin,
            len: self.len,
            at: 0,
        }))
    }
}

/// The locked bytes, read as they were before.
struct Unlocked {
    from: Box<dyn ReadSeek>,
    cipher: Cipher,
    begin: u64,
    len: u64,
    at: u64,
}

impl Read for Unlocked {
    fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
        let most = to.len().min(PIECE).min(self.len.saturating_sub(self.at).min(1 << 30) as usize);
        if most == 0 {
            return Ok(0);
        }
        self.from.seek(SeekFrom::Start(self.begin + self.at))?;
        let n = self.from.read(&mut to[..most])?;
        self.cipher.turn(self.at, &mut to[..n])?;
        self.at += n as u64;
        Ok(n)
    }
}

impl Seek for Unlocked {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let to = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.len.checked_add_signed(by),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
        };
        self.at = to.ok_or(ErrorKind::InvalidInput)?;
        Ok(self.at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::Windows;
    use std::fs::{self, File};
    use std::io::Cursor;
    use std::path::Path;
    use std::process::Command;

    const PASSWORD: &str = "Made-up.Pass 12";

    fn made(path: &Path, inner: &[u8], limits: Limits) -> Vec<u8> {
        let to = Guarded { file: File::create(path).unwrap(), disk: &Windows };
        let password = Password::new(PASSWORD.into());
        let words = "Отворени думи.".as_bytes().to_vec();
        let mut locker =
            Locker::begin(to, &password, words, 1_798_570_200_000, inner.len() as u64, limits)
                .unwrap();
        locker.write_all(inner).unwrap();
        let (to, len) = locker.end().unwrap();
        assert_eq!(to.file.metadata().unwrap().len(), len);
        fs::read(path).unwrap()
    }

    fn opened(bytes: &[u8], password: &str) -> Result<Vec<u8>, Refused> {
        let mut from: Box<dyn ReadSeek> = Box::new(Cursor::new(bytes.to_vec()));
        let words = zip::comment(&mut from).map_err(|_| Refused::Foreign)?;
        let mut locked = Locked::look(from, &words)?;
        let key = locked.key(&Password::new(password.into()))?;
        locked.whole(&key, &mut |_| true)?;
        let mut inner = vec![];
        locked.inner(&key)?.read_to_end(&mut inner)?;
        Ok(inner)
    }

    /// The usual form, and that of a file of more than 4 GB, by a limit of this test only.
    fn all_limits() -> [Limits; 3] {
        let usual = Limits::default();
        [usual, Limits { bytes: 0, parts: 0 }, Limits { bytes: 100, ..usual }]
    }

    #[test]
    fn what_is_locked_opens_the_same_also_by_programs_that_are_not_ours() {
        let folder = tempfile::tempdir().unwrap();
        let long: Vec<u8> = (0..300_001_u32).map(|n| (n * 31 % 251) as u8).collect();
        for (n, limits) in all_limits().into_iter().enumerate() {
            for inner in [&b""[..], b"x", b"exactly 16 bytes", &long] {
                let path = folder.path().join(format!("locked{n}.zip"));
                let bytes = made(&path, inner, limits);
                assert!(opened(&bytes, PASSWORD).unwrap() == inner, "{limits:?}");
                let seven = Command::new(r"C:\Program Files\7-Zip\7z.exe")
                    .args(["x", "-so", "-bso0", "-bsp0", &format!("-p{PASSWORD}")])
                    .arg(&path)
                    .arg(INNER)
                    .output()
                    .unwrap();
                assert!(seven.status.success() && seven.stdout == inner, "7-Zip, {limits:?}");
                let tar = Command::new(r"C:\Windows\System32\tar.exe")
                    .current_dir(folder.path())
                    .args(["-xOf", &format!("locked{n}.zip"), "--passphrase", PASSWORD, INNER])
                    .output()
                    .unwrap();
                let said = String::from_utf8_lossy(&tar.stderr);
                assert!(tar.status.success() && tar.stdout == inner, "{limits:?}: {said}");
            }
        }
    }

    /// With the right password none is told as wrong, and none is taken.
    #[test]
    fn no_byte_can_be_changed_unseen() {
        const AT_ONCE: usize = 8;
        let folder = tempfile::tempdir().unwrap();
        for limits in all_limits() {
            let good = made(&folder.path().join("a.zip"), b"what is locked", limits);
            let one = |at: usize| {
                let mut bad = good.clone();
                bad[at] ^= 1 << (at % 8);
                let told = opened(&bad, PASSWORD);
                let is_told =
                    matches!(told, Err(Refused::Damaged(_) | Refused::Foreign | Refused::Newer));
                assert!(is_told, "byte {at} of {}: {told:?}", good.len());
            };
            std::thread::scope(|scope| {
                for first in 0..AT_ONCE {
                    let all = (first..good.len()).step_by(AT_ONCE);
                    scope.spawn(move || all.for_each(one));
                }
            });
            assert!(matches!(opened(&good, "Made-up.Pass 13"), Err(Refused::WrongPassword)));
        }
    }

    /// Somebody without the password writes other open words, or the locked part of another file.
    #[test]
    fn what_is_put_together_from_two_files_is_refused() {
        let folder = tempfile::tempdir().unwrap();
        let [a, b] = [b"one", b"two"]
            .map(|inner| made(&folder.path().join("a.zip"), inner, Limits::default()));
        assert_eq!(a.len(), b.len());
        let end = a.len() - 200;
        let mixed = [&a[..end], &b[end..]].concat();
        assert!(matches!(opened(&mixed, PASSWORD), Err(Refused::Damaged(_))));
        let mixed = [&b[..end], &a[end..]].concat();
        assert!(matches!(opened(&mixed, PASSWORD), Err(Refused::Damaged(_))));
    }

    #[test]
    fn it_is_written_from_its_beginning_to_its_end_only() {
        let folder = tempfile::tempdir().unwrap();
        let to = Guarded { file: File::create(folder.path().join("a")).unwrap(), disk: &Windows };
        let password = Password::new(PASSWORD.into());
        let mut locker = Locker::begin(to, &password, vec![], 0, 100, Limits::default()).unwrap();
        locker.write_all(b"abc").unwrap();
        assert_eq!(locker.seek(SeekFrom::Start(3)).unwrap(), 3);
        assert!(locker.seek(SeekFrom::Start(0)).is_err());
    }
}
