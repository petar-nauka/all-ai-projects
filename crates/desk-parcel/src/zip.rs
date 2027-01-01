//! The frame of the file: an ordinary ZIP, so that it opens by a double click also when there is
//! no Project Desk. Only what this library needs of the form is here. The writer has one way to
//! write each thing, and the reader takes nothing that is written in another: so no byte of the
//! frame can be damaged unseen.

use flate2::Compression;
use flate2::Crc;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::Storage::FileSystem::FileTimeToLocalFileTime;

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
const WIDE_END: u32 = 0x0606_4b50;
const WIDE_PLACE: u32 = 0x0706_4b50;
/// Names are in UTF-8.
const FLAGS: u16 = 0x0800;
const DEFLATED: u16 = 8;
/// The mark, the method and the words for a part that is locked with AES-256, by the description of
/// WinZip (AE-2): the method in them says that what was locked is not packed.
const LOCKED: u16 = 1;
const BY_AES: u16 = 99;
const AES_WORDS: [u8; 11] = [0x01, 0x99, 7, 0, 2, 0, b'A', b'E', 3, 0, 0];
/// Of the form of ZIP: with deflate and folders, and with ZIP64.
const USUAL: u16 = 20;
const WIDE: u16 = 45;
const FULL: u32 = u32::MAX;
const FOLDER: u32 = 0x10;
const CENTRAL_LEN: usize = 46;
const END_LEN: usize = 22;
const PIECE: usize = 64 * 1024;
/// Up to here a file is read into memory and written in one piece, when the writing cannot go
/// back. A longer one is read twice.
pub const SMALL: u64 = 8 * 1024 * 1024;

/// From where the wide form of ZIP is needed, ZIP64. The tests set less.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub bytes: u64,
    pub parts: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self { bytes: u32::MAX.into(), parts: u16::MAX.into() }
    }
}

/// One part of the file: a file, or a folder when the name ends with `/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub len: u64,
    /// As ZIP has it: local time, to two seconds.
    dos: u32,
    stored: bool,
    locked: bool,
    crc: u32,
    packed: u64,
    at: u64,
    /// Its lengths, and its place, are in the wide form.
    wide: bool,
    far: bool,
}

impl Entry {
    fn head(&self) -> Vec<u8> {
        let needed = if self.wide || self.far { WIDE } else { USUAL };
        let mut bytes = vec![];
        bytes.extend(needed.to_le_bytes());
        bytes.extend(if self.locked { FLAGS | LOCKED } else { FLAGS }.to_le_bytes());
        let how = if self.stored { 0 } else { DEFLATED };
        bytes.extend(if self.locked { BY_AES } else { how }.to_le_bytes());
        bytes.extend(self.dos.to_le_bytes());
        bytes.extend(self.crc.to_le_bytes());
        for len in [self.packed, self.len] {
            bytes.extend(if self.wide { FULL } else { len as u32 }.to_le_bytes());
        }
        bytes.extend((self.name.len() as u16).to_le_bytes());
        bytes
    }

    /// The wide form of the lengths, and of the place when `far` says so. After it, that it is
    /// locked.
    fn extra(&self, far: bool) -> Vec<u8> {
        let mut bytes = self.long(far);
        bytes.extend(self.locked.then_some(AES_WORDS).into_iter().flatten());
        bytes
    }

    fn long(&self, far: bool) -> Vec<u8> {
        let mut long = vec![];
        if self.wide {
            long.extend(self.len.to_le_bytes());
            long.extend(self.packed.to_le_bytes());
        }
        if far {
            long.extend(self.at.to_le_bytes());
        }
        if long.is_empty() {
            return long;
        }
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend((long.len() as u16).to_le_bytes());
        bytes.extend(long);
        bytes
    }

    /// What stands before the bytes of the part.
    fn local(&self) -> Vec<u8> {
        let extra = self.extra(false);
        let mut bytes = LOCAL.to_le_bytes().to_vec();
        bytes.extend(self.head());
        bytes.extend((extra.len() as u16).to_le_bytes());
        bytes.extend(self.name.as_bytes());
        bytes.extend(extra);
        bytes
    }

    /// What stands in the list at the end of the file.
    fn central(&self) -> Vec<u8> {
        let extra = self.extra(self.far);
        let mut bytes = CENTRAL.to_le_bytes().to_vec();
        bytes.extend(WIDE.to_le_bytes());
        bytes.extend(self.head());
        bytes.extend((extra.len() as u16).to_le_bytes());
        // No words of its own, the first disk, no marks.
        bytes.extend([0; 6]);
        bytes.extend(if self.name.ends_with('/') { FOLDER } else { 0 }.to_le_bytes());
        bytes.extend(if self.far { FULL } else { self.at as u32 }.to_le_bytes());
        bytes.extend(self.name.as_bytes());
        bytes.extend(extra);
        bytes
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Reads one from the beginning of the list, and says how long it is there.
    fn read(list: &[u8]) -> Option<(Self, usize)> {
        let short = |at: usize| Some(u16::from_le_bytes(list.get(at..at + 2)?.try_into().ok()?));
        let long = |at: usize| Some(u32::from_le_bytes(list.get(at..at + 4)?.try_into().ok()?));
        let (name_len, extra_len) = (usize::from(short(28)?), usize::from(short(30)?));
        let name = list.get(CENTRAL_LEN..CENTRAL_LEN + name_len)?;
        let extra = list.get(CENTRAL_LEN + name_len..CENTRAL_LEN + name_len + extra_len)?;
        let mut wide =
            extra.get(4..).unwrap_or_default().as_chunks::<8>().0.iter().map(|b| Some(*b));
        let mut next = || wide.next().flatten().map(u64::from_le_bytes);
        let is_wide = long(20)? == FULL && long(24)? == FULL;
        let (len, packed) = match is_wide {
            true => (next()?, next()?),
            false => (long(24)?.into(), long(20)?.into()),
        };
        let far = long(42)? == FULL;
        let entry = Self {
            name: String::from_utf8(name.into()).ok()?,
            len,
            dos: long(12)?,
            stored: matches!(short(10)?, 0 | BY_AES),
            locked: short(10)? == BY_AES,
            crc: long(16)?,
            packed,
            at: if far { next()? } else { long(42)?.into() },
            wide: is_wide,
            far,
        };
        let bytes = entry.central();
        // Written in our one way, or not taken.
        list.starts_with(&bytes).then_some((entry, bytes.len()))
    }
}

/// The parts as they stand in the list at the end of a file.
pub fn list(parts: &[Entry]) -> Vec<u8> {
    parts.iter().flat_map(Entry::central).collect()
}

/// The local time of ZIP. Before 1980 it knows none.
fn dos(ms: u64) -> u32 {
    let [year, month, day, hour, minute, second] = local_time(ms);
    if !(1980..2108).contains(&year) {
        return (1 << 21) | (1 << 16);
    }
    let date = ((year - 1980) << 9) | (month << 5) | day;
    (date << 16) | (hour << 11) | (minute << 5) | (second / 2)
}

/// Year, month, day, hour, minute and second on this computer.
pub fn local_time(ms: u64) -> [u32; 6] {
    const TO_1970: u64 = 116_444_736_000_000_000;
    let utc = ms.saturating_mul(10_000).saturating_add(TO_1970);
    let utc = FILETIME { dwLowDateTime: utc as u32, dwHighDateTime: (utc >> 32) as u32 };
    let mut local = utc;
    // SAFETY: both live through the call. When it fails, the time stays as it is.
    unsafe { FileTimeToLocalFileTime(&utc, &mut local) };
    let local = (u64::from(local.dwHighDateTime) << 32) | u64::from(local.dwLowDateTime);
    let seconds = local.saturating_sub(TO_1970) / 10_000_000;
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Days to a date, counted from the 1st of March of the year 0.
    let z = days + 719_468;
    let of_era = z % 146_097;
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + z / 146_097 * 400 + u64::from(month <= 2);
    [year, month, day, rest / 3600, rest / 60 % 60, rest % 60].map(|n| n as u32)
}

/// Why a part did not get in, or did not come out. After the first three the file is as before it.
#[derive(Debug)]
pub enum Failed {
    /// The one that gives the bytes.
    Source(io::Error),
    /// It had more or fewer bytes than was said, or other ones.
    Changed,
    Stopped,
    /// It changed after its beginning was written, where the writing cannot go back: the whole file
    /// has to be begun anew.
    Torn,
    /// The one that takes the bytes.
    Target(io::Error),
}

/// Told how many bytes went by. `false` stops the work.
pub type Tell<'a> = &'a mut dyn FnMut(u64) -> bool;

pub type Sum = [u8; 32];

pub struct Writer<W> {
    out: W,
    at: u64,
    parts: Vec<Entry>,
    limits: Limits,
    only_on: bool,
}

impl<W: Write + Seek> Writer<W> {
    pub fn new(out: W, limits: Limits) -> Self {
        Self { out, at: 0, parts: vec![], limits, only_on: false }
    }

    /// For something that cannot go back. The file is the same.
    pub fn only_on(out: W, limits: Limits) -> Self {
        Self { only_on: true, ..Self::new(out, limits) }
    }

    pub fn goes_back(&self) -> bool {
        !self.only_on
    }

    pub fn parts(&self) -> &[Entry] {
        &self.parts
    }

    fn entry(&self, name: &str, time: u64, len: u64, stored: bool) -> Result<Entry, Failed> {
        if name.len() > u16::MAX.into() {
            return Err(Failed::Target(ErrorKind::InvalidFilename.into()));
        }
        Ok(Entry {
            name: name.into(),
            len,
            dos: dos(time),
            stored,
            locked: false,
            crc: 0,
            packed: 0,
            at: self.at,
            // What does not pack becomes a little longer.
            wide: len + len / 1000 + 1024 >= self.limits.bytes,
            far: self.at >= self.limits.bytes,
        })
    }

    /// Writes one part whole: exactly `len` bytes. `time` is in milliseconds since 1970, and
    /// `stored` is for what is packed already.
    pub fn part(
        &mut self,
        name: &str,
        time: u64,
        len: u64,
        stored: bool,
        from: &mut dyn Read,
        tell: Tell,
    ) -> Result<Sum, Failed> {
        let mut entry = self.entry(name, time, len, stored)?;
        if self.only_on {
            let mut bytes = vec![];
            let sum = packed(&mut entry, from, &mut bytes, tell)?;
            self.out.write_all(&entry.local()).map_err(Failed::Target)?;
            self.out.write_all(&bytes).map_err(Failed::Target)?;
            self.push(entry);
            return Ok(sum);
        }
        // The bytes of a part that failed are written over.
        self.out.seek(SeekFrom::Start(self.at)).map_err(Failed::Target)?;
        self.out.write_all(&entry.local()).map_err(Failed::Target)?;
        let sum = packed(&mut entry, from, &mut self.out, tell)?;
        self.out.seek(SeekFrom::Start(self.at)).map_err(Failed::Target)?;
        self.out.write_all(&entry.local()).map_err(Failed::Target)?;
        self.push(entry);
        Ok(sum)
    }

    /// The same without going back and without the whole of it in memory: it is read once for its
    /// sum and its length, and once more to be written.
    pub fn part_twice<R: Read + Seek>(
        &mut self,
        name: &str,
        time: u64,
        len: u64,
        stored: bool,
        from: &mut R,
        tell: Tell,
    ) -> Result<Sum, Failed> {
        let mut entry = self.entry(name, time, len, stored)?;
        // Only the second reading counts, and both can be stopped.
        let sum = packed(&mut entry, from, &mut io::sink(), &mut |_| tell(0))?;
        from.seek(SeekFrom::Start(0)).map_err(Failed::Source)?;
        self.out.write_all(&entry.local()).map_err(Failed::Target)?;
        let mut again = entry.clone();
        let same = match packed(&mut again, from, &mut self.out, tell) {
            Err(Failed::Changed | Failed::Source(_)) => return Err(Failed::Torn),
            done => done? == sum && again == entry,
        };
        if !same {
            return Err(Failed::Torn);
        }
        self.push(entry);
        Ok(sum)
    }

    fn push(&mut self, entry: Entry) {
        self.at += entry.local().len() as u64 + entry.packed;
        self.parts.push(entry);
    }

    /// Begins a part that is locked by somebody else, through [`Writer::raw`]. `most` is no less
    /// than its length will be.
    pub fn begin_locked(&mut self, name: &str, time: u64, most: u64) -> io::Result<()> {
        let entry = self.entry(name, time, most, true).map_err(|_| ErrorKind::InvalidFilename)?;
        let entry = Entry { locked: true, ..entry };
        self.out.seek(SeekFrom::Start(self.at))?;
        self.out.write_all(&entry.local())?;
        self.parts.push(entry);
        Ok(())
    }

    /// Where the bytes of the file go as they are.
    pub fn raw(&mut self) -> &mut W {
        &mut self.out
    }

    /// Says how long the part has become, before the locking and after it.
    pub fn end_locked(&mut self, len: u64, packed: u64) -> io::Result<()> {
        let mut entry = self.parts.pop().ok_or(ErrorKind::InvalidInput)?;
        (entry.len, entry.packed) = (len, packed);
        self.out.seek(SeekFrom::Start(self.at))?;
        self.out.write_all(&entry.local())?;
        self.push(entry);
        Ok(())
    }

    /// Where the file stands now, for [`Writer::back`].
    pub fn mark(&self) -> (u64, usize) {
        (self.at, self.parts.len())
    }

    /// Forgets the parts after a mark. What is written next takes their place.
    pub fn back(&mut self, (at, parts): (u64, usize)) {
        self.at = at;
        self.parts.truncate(parts);
    }

    /// Writes the list of the parts and gives back the length of the whole.
    pub fn end(mut self, comment: &str) -> io::Result<(W, u64)> {
        let list = list(&self.parts);
        let wide = self.parts.len() >= self.limits.parts
            || (list.len() as u64).max(self.at) >= self.limits.bytes;
        let end = end_of(self.parts.len() as u64, list.len() as u64, self.at, wide, comment);
        self.out.seek(SeekFrom::Start(self.at))?;
        self.out.write_all(&list)?;
        self.out.write_all(&end)?;
        self.out.flush()?;
        Ok((self.out, self.at + (list.len() + end.len()) as u64))
    }
}

/// Everything after the list of the parts, which is `len` bytes long and begins at `at`.
fn end_of(parts: u64, len: u64, at: u64, wide: bool, comment: &str) -> Vec<u8> {
    let mut bytes = vec![];
    if wide {
        bytes.extend(WIDE_END.to_le_bytes());
        bytes.extend(44_u64.to_le_bytes());
        bytes.extend([WIDE, WIDE].map(u16::to_le_bytes).concat());
        bytes.extend([0; 8]);
        bytes.extend([parts, parts, len, at].map(u64::to_le_bytes).concat());
        bytes.extend(WIDE_PLACE.to_le_bytes());
        bytes.extend([0; 4]);
        bytes.extend((at + len).to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
    }
    bytes.extend(END.to_le_bytes());
    bytes.extend([0; 4]);
    let parts = if wide { u16::MAX } else { parts as u16 };
    bytes.extend([parts, parts].map(u16::to_le_bytes).concat());
    bytes.extend([len, at].map(|n| if wide { FULL } else { n as u32 }.to_le_bytes()).concat());
    bytes.extend((comment.len() as u16).to_le_bytes());
    bytes.extend(comment.as_bytes());
    bytes
}

/// Packs one part whole, and writes in its entry what becomes of it.
fn packed(
    entry: &mut Entry,
    from: &mut dyn Read,
    to: &mut dyn Write,
    tell: Tell,
) -> Result<Sum, Failed> {
    let sum;
    if entry.stored {
        (entry.crc, sum) = passed(from, entry.len, to, tell)?;
        entry.packed = entry.len;
    } else {
        let mut packer = DeflateEncoder::new(to, Compression::default());
        (entry.crc, sum) = passed(from, entry.len, &mut packer, tell)?;
        packer.try_finish().map_err(Failed::Target)?;
        entry.packed = packer.total_out();
    }
    Ok(sum)
}

/// Moves exactly `len` bytes, and gives their two sums.
fn passed(
    from: &mut dyn Read,
    len: u64,
    to: &mut dyn Write,
    tell: Tell,
) -> Result<(u32, Sum), Failed> {
    let (mut crc, mut sha, mut left) = (Crc::new(), Sha256::new(), len);
    let mut piece = vec![0; PIECE];
    loop {
        let n = match from.read(&mut piece) {
            Ok(0) if left == 0 => return Ok((crc.sum(), sha.finalize().into())),
            Ok(n) if n == 0 || n as u64 > left => return Err(Failed::Changed),
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(Failed::Source(e)),
        };
        let bytes = &piece[..n];
        crc.update(bytes);
        sha.update(bytes);
        to.write_all(bytes).map_err(Failed::Target)?;
        left -= n as u64;
        if !tell(n as u64) {
            return Err(Failed::Stopped);
        }
    }
}

#[derive(Debug)]
pub enum Broken {
    /// It has no end, or the end of something else.
    NoEnd,
    Damaged,
    Disk(io::Error),
}

impl From<io::Error> for Broken {
    fn from(e: io::Error) -> Self {
        if e.kind() == ErrorKind::UnexpectedEof { Self::Damaged } else { Self::Disk(e) }
    }
}

pub struct Reader<R> {
    from: R,
    pub parts: Vec<Entry>,
}

/// The words at the very end, which say what the file is.
pub fn comment<R: Read + Seek>(from: &mut R) -> Result<String, Broken> {
    Ok(last(from)?.1)
}

/// Where the last record begins, and the words in it.
fn last<R: Read + Seek>(from: &mut R) -> Result<(u64, String), Broken> {
    let len = from.seek(SeekFrom::End(0))?;
    let begin = len.saturating_sub((END_LEN + usize::from(u16::MAX)) as u64);
    from.seek(SeekFrom::Start(begin))?;
    let mut bytes = vec![];
    from.take(len - begin).read_to_end(&mut bytes)?;
    let is_end = |at: &usize| {
        let rest = &bytes[*at..];
        let words = usize::from(u16::from_le_bytes([rest[20], rest[21]]));
        rest.starts_with(&END.to_le_bytes()) && rest.len() == END_LEN + words
    };
    let last = (bytes.len() + 1).checked_sub(END_LEN);
    let at = last.and_then(|last| (0..last).rev().find(is_end)).ok_or(Broken::NoEnd)?;
    let words = String::from_utf8(bytes[at + END_LEN..].into()).map_err(|_| Broken::Damaged)?;
    Ok((begin + at as u64, words))
}

impl<R: Read + Seek> Reader<R> {
    pub fn open(mut from: R) -> Result<Self, Broken> {
        let (end_at, words) = last(&mut from)?;
        let mut bytes = |at: u64, len: u64| -> Result<Vec<u8>, Broken> {
            // Never more than there is, whatever a damaged number says.
            let there = at.checked_add(len).is_some_and(|end| end <= end_at + END_LEN as u64);
            let mut bytes = vec![0; there.then_some(len as usize).ok_or(Broken::Damaged)?];
            from.seek(SeekFrom::Start(at))?;
            from.read_exact(&mut bytes)?;
            Ok(bytes)
        };
        let end = bytes(end_at, END_LEN as u64)?;
        let short = |at: usize| {
            u64::from(u32::from_le_bytes([end[at], end[at + 1], end[at + 2], end[at + 3]]))
        };
        let wide = short(12) == u64::from(FULL);
        let (parts, len, at) = if wide {
            const RECORDS: u64 = 56 + 20;
            let begin = end_at.checked_sub(RECORDS).ok_or(Broken::Damaged)?;
            let record = bytes(begin, RECORDS)?;
            let long = |at: usize| u64::from_le_bytes(std::array::from_fn(|i| record[at + i]));
            (long(24), long(40), long(48))
        } else {
            (u16::from_le_bytes([end[8], end[9]]).into(), short(12), short(16))
        };
        let begin = at.checked_add(len).filter(|end| *end <= end_at).ok_or(Broken::Damaged)?;
        let mut written = end_of(parts, len, at, wide, &words);
        written.truncate(written.len() - words.len());
        if bytes(begin, end_at + END_LEN as u64 - begin)? != written {
            return Err(Broken::Damaged);
        }
        let list = bytes(at, len)?;
        let (mut rest, mut all, mut next) = (&list[..], vec![], 0);
        let mut names = HashSet::new();
        while !rest.is_empty() {
            let (entry, len) = Entry::read(rest).ok_or(Broken::Damaged)?;
            // One after another from the first byte: nothing between them and nothing twice.
            if entry.at != next || !names.insert(entry.name.clone()) {
                return Err(Broken::Damaged);
            }
            next = (next + entry.local().len() as u64)
                .checked_add(entry.packed)
                .ok_or(Broken::Damaged)?;
            all.push(entry);
            rest = &rest[len..];
        }
        if next != at || all.len() as u64 != parts {
            return Err(Broken::Damaged);
        }
        Ok(Self { from, parts: all })
    }

    /// Where the bytes of a part begin, and how many they are.
    pub fn place(&mut self, part: &Entry) -> Result<(u64, u64), Failed> {
        let header = part.local();
        let mut there = vec![0; header.len()];
        self.from.seek(SeekFrom::Start(part.at)).map_err(Failed::Source)?;
        self.from.read_exact(&mut there).map_err(unpacked)?;
        let place = (part.at + header.len() as u64, part.packed);
        (there == header).then_some(place).ok_or(Failed::Changed)
    }

    /// The file itself.
    pub fn raw(&mut self) -> &mut R {
        &mut self.from
    }

    pub fn into_raw(self) -> R {
        self.from
    }

    /// Gives all bytes of a part to `to`. More than its length is never given, and of a locked one
    /// nothing.
    pub fn part(&mut self, part: &Entry, to: &mut dyn Write, tell: Tell) -> Result<Sum, Failed> {
        self.place(part)?;
        if part.locked {
            return Err(Failed::Changed);
        }
        let mut packed = (&mut self.from).take(part.packed);
        let ((crc, sum), read) = if part.stored {
            (passed(&mut packed, part.len, to, tell)?, part.len)
        } else {
            let mut from = DeflateDecoder::new(packed);
            let sums = passed(&mut from, part.len, to, tell).map_err(|e| match e {
                Failed::Source(e) => unpacked(e),
                e => e,
            })?;
            (sums, from.total_in())
        };
        (crc == part.crc && read == part.packed).then_some(sum).ok_or(Failed::Changed)
    }
}

/// What the unpacking says of bytes that are not what was packed.
fn unpacked(e: io::Error) -> Failed {
    match e.kind() {
        ErrorKind::InvalidInput | ErrorKind::InvalidData | ErrorKind::UnexpectedEof => {
            Failed::Changed
        }
        _ => Failed::Source(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::fs;
    use std::io::Cursor;
    use std::path::Path;
    use std::process::Command;

    const TIME: u64 = 1_798_570_200_000;

    fn go(_: u64) -> bool {
        true
    }

    /// Names in Cyrillic, an empty file, an empty folder, something that packs well and something
    /// that does not.
    fn some() -> Vec<(&'static str, Vec<u8>, bool)> {
        let noise = (0..70_000_u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        vec![
            ("ПРОЧЕТИ.txt", "Това е проект.\r\n".into(), false),
            ("files/Водород и климат/план ѝ.md", "ред\n".repeat(30_000).into(), false),
            ("files/празен.txt", vec![], false),
            ("files/празна папка/", vec![], true),
            ("files/снимка.png", noise, true),
        ]
    }

    fn written(parts: &[(&str, Vec<u8>, bool)], limits: Limits) -> Vec<u8> {
        let mut writer = Writer::new(Cursor::new(vec![]), limits);
        for (name, bytes, stored) in parts {
            let sum = writer
                .part(name, TIME, bytes.len() as u64, *stored, &mut &bytes[..], &mut go)
                .unwrap();
            assert_eq!(sum[..], Sha256::digest(bytes)[..]);
        }
        let (out, len) = writer.end("Проба 1").unwrap();
        let mut bytes = out.into_inner();
        bytes.truncate(len as usize);
        bytes
    }

    fn read_all(bytes: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
        let mut reader = Reader::open(Cursor::new(bytes)).ok()?;
        let parts = reader.parts.clone();
        let one = |part: &Entry| {
            let mut bytes = vec![];
            let sum = reader.part(part, &mut bytes, &mut go).ok()?;
            assert_eq!(sum[..], Sha256::digest(&bytes)[..]);
            Some((part.name.clone(), bytes))
        };
        parts.iter().map(one).collect()
    }

    fn told(parts: &[(&str, Vec<u8>, bool)]) -> Vec<String> {
        let one = |(name, bytes, _): &(&str, Vec<u8>, bool)| {
            let sum: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
            format!("{name}|{}|{sum}", bytes.len())
        };
        parts.iter().map(one).collect()
    }

    fn lines_of(command: &mut Command) -> Vec<String> {
        let done = command.output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        let text = String::from_utf8(done.stdout).unwrap();
        text.trim_start_matches('\u{feff}').lines().map(String::from).collect()
    }

    /// `zipfile` of Python, which also compares every sum of its own.
    fn as_python_reads(file: &Path) -> Vec<String> {
        let script = "import sys, zipfile, hashlib\n\
            sys.stdout.reconfigure(encoding='utf-8')\n\
            z = zipfile.ZipFile(sys.argv[1])\n\
            assert z.testzip() is None\n\
            for i in z.infolist():\n    b = z.read(i)\n    \
            print(f'{i.filename}|{i.file_size}|{hashlib.sha256(b).hexdigest()}')\n";
        lines_of(Command::new("py").args(["-I", "-c", script]).arg(file))
    }

    /// `System.IO.Compression` of .NET, through the PowerShell of Windows.
    fn as_dotnet_reads(file: &Path) -> Vec<String> {
        let script = file.with_extension("ps1");
        let text = "param($file)\n$ErrorActionPreference = 'Stop'\n\
            [Console]::OutputEncoding = [Text.Encoding]::UTF8\n\
            Add-Type -AssemblyName System.IO.Compression.FileSystem\n\
            $z = [IO.Compression.ZipFile]::OpenRead($file)\n\
            foreach ($e in $z.Entries) {\n  $s = $e.Open()\n  \
            $h = [Security.Cryptography.SHA256]::Create().ComputeHash($s)\n  $s.Dispose()\n  \
            $x = -join ($h | ForEach-Object { $_.ToString('x2') })\n  \
            [Console]::Out.WriteLine(\"$($e.FullName)|$($e.Length)|$x\")\n}\n$z.Dispose()\n";
        fs::write(&script, text).unwrap();
        lines_of(
            Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(&script)
                .arg(file),
        )
    }

    /// Each kind of the wide form on its own, and all of them, with limits that a test can reach.
    fn all_limits() -> [Limits; 4] {
        let usual = Limits::default();
        [
            usual,
            Limits { bytes: 80_000, ..usual },
            Limits { parts: 3, ..usual },
            Limits { bytes: 0, parts: 0 },
        ]
    }

    #[test]
    fn what_is_written_is_read_the_same() {
        for limits in all_limits() {
            let parts = some();
            let bytes = written(&parts, limits);
            let read = read_all(&bytes).unwrap();
            let put: Vec<_> = parts.into_iter().map(|(n, b, _)| (n.to_string(), b)).collect();
            assert!(read == put, "{limits:?}");
            assert_eq!(comment(&mut Cursor::new(&bytes)).unwrap(), "Проба 1");
        }
        assert!(read_all(&written(&[], Limits::default())).unwrap().is_empty());
        let packed = written(&some()[1..2], Limits::default()).len();
        assert!(packed < 5_000, "180 KB of one line pack well: {packed}");
    }

    #[test]
    fn two_readers_that_are_not_ours_open_it_too() {
        let folder = tempfile::tempdir().unwrap();
        for (i, limits) in all_limits().into_iter().enumerate() {
            let file = folder.path().join(format!("проба {i}.zip"));
            fs::write(&file, written(&some(), limits)).unwrap();
            assert_eq!(as_python_reads(&file), told(&some()), "Python, {limits:?}");
            assert_eq!(as_dotnet_reads(&file), told(&some()), ".NET, {limits:?}");
        }
    }

    #[test]
    fn a_part_that_failed_leaves_no_trace() {
        let bytes = vec![7_u8; 200_000];
        let mut writer = Writer::new(Cursor::new(vec![]), Limits::default());
        let mut part = |len: u64, from: &mut dyn Read, tell: Tell| {
            writer.part("a", TIME, len, true, from, tell).map(|_| ())
        };
        part(200_000, &mut &bytes[..], &mut go).unwrap();
        assert!(matches!(part(200_001, &mut &bytes[..], &mut go), Err(Failed::Changed)));
        assert!(matches!(part(199_999, &mut &bytes[..], &mut go), Err(Failed::Changed)));
        assert!(matches!(part(200_000, &mut &bytes[..], &mut |_| false), Err(Failed::Stopped)));
        struct Breaks(u32);
        impl Read for Breaks {
            fn read(&mut self, to: &mut [u8]) -> io::Result<usize> {
                self.0 += 1;
                if self.0 > 2 {
                    Err(io::Error::other("няма го"))
                } else {
                    Ok(to.len().min(10))
                }
            }
        }
        assert!(matches!(part(100, &mut Breaks(0), &mut go), Err(Failed::Source(_))));
        writer.part("b", TIME, 3, false, &mut &b"abc"[..], &mut go).unwrap();
        let (out, len) = writer.end("").unwrap();
        let whole = &out.get_ref()[..len as usize];
        let read = read_all(whole).unwrap();
        assert_eq!(read[0].1.len(), 200_000);
        assert_eq!(read[1], ("b".into(), b"abc".to_vec()));
        assert_eq!(read.len(), 2);
    }

    #[test]
    fn no_byte_can_be_changed_unseen() {
        let parts = [
            ("ПРОЧЕТИ.txt", b"abcabcabcabc".to_vec(), false),
            ("б", vec![], false),
            ("в", b"xyz".to_vec(), true),
        ];
        for limits in [Limits::default(), Limits { bytes: 0, parts: 0 }] {
            let good = written(&parts, limits);
            let read = read_all(&good).unwrap();
            for at in 0..good.len() {
                for bit in [1_u8, 0x80] {
                    let mut bad = good.clone();
                    bad[at] ^= bit;
                    // What the packing itself leaves unused may differ: the bytes are the same.
                    let same = read_all(&bad).is_none_or(|bad| bad == read);
                    assert!(same, "byte {at} of {}", good.len());
                }
            }
        }
    }

    #[test]
    fn a_file_without_its_end_is_told_from_a_damaged_one() {
        let good = written(&some(), Limits::default());
        for len in (0..good.len()).step_by(701).chain(good.len() - 60..good.len()) {
            assert!(matches!(comment(&mut Cursor::new(&good[..len])), Err(Broken::NoEnd)), "{len}");
            assert!(read_all(&good[..len]).is_none(), "{len}");
        }
        assert!(read_all(&[&good[..], b"x"].concat()).is_none());
        assert!(read_all(&[b"x", &good[..]].concat()).is_none());
    }

    #[test]
    fn a_part_that_unpacks_to_more_than_it_says_stops_there() {
        let mut writer = Writer::new(Cursor::new(vec![]), Limits::default());
        let zeros = vec![0_u8; 10_000_000];
        writer.part("a", TIME, 10_000_000, false, &mut &zeros[..], &mut go).unwrap();
        writer.parts[0].len = 1000;
        let header = writer.parts[0].local();
        writer.out.get_mut()[..header.len()].copy_from_slice(&header);
        let (out, _) = writer.end("").unwrap();
        let mut reader = Reader::open(Cursor::new(out.into_inner())).unwrap();
        let (part, mut got) = (reader.parts[0].clone(), vec![]);
        assert!(matches!(reader.part(&part, &mut got, &mut go), Err(Failed::Changed)));
        assert!(got.len() <= 1000, "{}", got.len());
    }

    #[test]
    fn two_parts_with_one_name_are_refused() {
        let one = ("a", b"1".to_vec(), true);
        assert!(read_all(&written(&[one.clone(), one], Limits::default())).is_none());
    }
}
