use crate::{FileError, Root, Stamp};
use sha2::{Digest, Sha256};
use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};
use windows_sys::Win32::Globalization::MultiByteToWideChar;

pub(crate) const BOM: &str = "\u{feff}";

/// Which contents of a file were read. Two versions are equal when their contents are; the
/// time is there to show, not to compare.
#[derive(Debug, Clone)]
pub struct Version {
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub sha256: [u8; 32],
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.sha256 == other.sha256
    }
}
impl Eq for Version {}

impl Version {
    /// For `watch`.
    pub fn stamp(&self) -> Stamp {
        Stamp { modified: self.modified, size: self.size }
    }

    pub(crate) fn of(bytes: &[u8], modified: Option<SystemTime>) -> Self {
        Self { size: bytes.len() as u64, modified, sha256: Sha256::digest(bytes).into() }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEndings {
    /// One line without an end.
    None,
    Lf,
    CrLf,
    Cr,
    Mixed,
}

#[derive(Debug)]
pub struct TextFile {
    /// Every line ends with `\n` here, whatever the file has. The BOM is left out.
    pub text: String,
    pub bom: bool,
    pub line_endings: LineEndings,
    /// Given back to `save`.
    pub version: Version,
}

#[derive(Debug, PartialEq, Eq)]
pub enum WhyViewOnly {
    NotUtf8,
    TooLarge { size: u64 },
}

#[derive(Debug)]
pub enum Opened {
    Text(TextFile),
    ViewOnly(WhyViewOnly),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// What is not UTF-8 shows as `�`.
    Utf8,
    Windows1251,
}

/// The beginning of a file, to look at. It cannot be saved: it has no version.
#[derive(Debug)]
pub struct View {
    pub text: String,
    pub size: u64,
    pub truncated: bool,
    /// The file just before it was read, for `watch`.
    pub stamp: Stamp,
}

impl Root {
    /// Opens a file for editing. A file over `limit` bytes is not read at all.
    pub fn read(&self, file: &Path, limit: u64) -> Result<Opened, FileError> {
        let (file, size) = self.open_file(file)?;
        if size > limit {
            return Ok(Opened::ViewOnly(WhyViewOnly::TooLarge { size }));
        }
        let modified = file.metadata()?.modified().ok();
        let mut bytes = vec![];
        // One more than the limit: the file can grow while it is read.
        file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Ok(Opened::ViewOnly(WhyViewOnly::TooLarge { size: bytes.len() as u64 }));
        }
        let Ok(all) = std::str::from_utf8(&bytes) else {
            return Ok(Opened::ViewOnly(WhyViewOnly::NotUtf8));
        };
        let text = all.strip_prefix(BOM).unwrap_or(all);
        Ok(Opened::Text(TextFile {
            text: with_lf(text),
            bom: text.len() != all.len(),
            line_endings: endings(&lines(text)),
            version: Version::of(&bytes, modified),
        }))
    }

    /// Reads at most the first `limit` bytes, to look at. Line endings are left as they are.
    pub fn view(&self, file: &Path, encoding: Encoding, limit: u64) -> Result<View, FileError> {
        let (file, size) = self.open_file(file)?;
        let stamp = Stamp::of(&file.metadata()?);
        let mut bytes = vec![];
        file.take(limit).read_to_end(&mut bytes)?;
        let truncated = size > bytes.len() as u64;
        let text = match encoding {
            Encoding::Windows1251 => from_windows_1251(&bytes)?,
            Encoding::Utf8 => {
                // A letter cut in half by the limit is dropped, not shown as damage.
                if let Err(e) = std::str::from_utf8(&bytes)
                    && truncated
                    && e.error_len().is_none()
                {
                    bytes.truncate(e.valid_up_to());
                }
                let text = String::from_utf8_lossy(&bytes);
                text.strip_prefix(BOM).unwrap_or(&text).to_owned()
            }
        };
        Ok(View { text, size, truncated, stamp })
    }

    pub(crate) fn open_file(&self, file: &Path) -> Result<(File, u64), FileError> {
        let real = self.existing(file)?;
        let about = real.metadata()?;
        if !about.is_file() {
            return Err(FileError::NotAFile);
        }
        Ok((File::open(real)?, about.len()))
    }
}

fn from_windows_1251(bytes: &[u8]) -> Result<String, FileError> {
    let mut wide = Vec::with_capacity(bytes.len());
    // The call takes a 32-bit length. One byte is one letter, so any cut is safe.
    for part in bytes.chunks(1 << 20) {
        let mut out = vec![0u16; part.len()];
        // SAFETY: both lengths are those of the buffers, and fit in 32 bits.
        let n = unsafe {
            MultiByteToWideChar(
                1251,
                0,
                part.as_ptr(),
                part.len() as i32,
                out.as_mut_ptr(),
                out.len() as i32,
            )
        };
        if n as usize != part.len() {
            return Err(std::io::Error::last_os_error().into());
        }
        wide.append(&mut out);
    }
    Ok(String::from_utf16_lossy(&wide))
}

/// Each line with its own ending. The last has none; it is empty when the text ends a line.
fn lines(text: &str) -> Vec<(&str, &str)> {
    let mut out = vec![];
    let mut rest = text;
    while let Some(at) = rest.find(['\r', '\n']) {
        let end = if rest[at..].starts_with("\r\n") { at + 2 } else { at + 1 };
        out.push((&rest[..at], &rest[at..end]));
        rest = &rest[end..];
    }
    out.push((rest, ""));
    out
}

fn endings(lines: &[(&str, &str)]) -> LineEndings {
    let ends = &lines[..lines.len() - 1];
    match ends.first() {
        None => LineEndings::None,
        Some((_, first)) if ends.iter().any(|(_, e)| e != first) => LineEndings::Mixed,
        Some((_, "\r\n")) => LineEndings::CrLf,
        Some((_, "\r")) => LineEndings::Cr,
        Some(_) => LineEndings::Lf,
    }
}

fn with_lf(text: &str) -> String {
    if text.contains('\r') { text.replace("\r\n", "\n").replace('\r', "\n") } else { text.into() }
}

/// The contents of a file that did not exist.
pub(crate) fn new_text(text: &str, bom: bool, endings: LineEndings) -> String {
    let text = with_lf(text);
    let text = match endings {
        LineEndings::CrLf => text.replace('\n', "\r\n"),
        LineEndings::Cr => text.replace('\n', "\r"),
        LineEndings::Lf | LineEndings::Mixed | LineEndings::None => text,
    };
    if bom { format!("{BOM}{text}") } else { text }
}

/// The whole new contents of a file: the BOM and the line endings of `old`, the text of `new`.
pub(crate) fn compose(old: &str, new: &str) -> String {
    let old_text = old.strip_prefix(BOM).unwrap_or(old);
    let mut out = String::with_capacity(old.len().max(new.len()) + 3);
    out.push_str(&old[..old.len() - old_text.len()]);
    let new = with_lf(new);
    let old = lines(old_text);
    match endings(&old) {
        LineEndings::None | LineEndings::Lf => out.push_str(&new),
        LineEndings::CrLf => out.push_str(&new.replace('\n', "\r\n")),
        LineEndings::Cr => out.push_str(&new.replace('\n', "\r")),
        LineEndings::Mixed => mixed(&old, &new, &mut out),
    }
    out
}

/// Every line that was not edited keeps its own ending. An edited line keeps the ending of the
/// line it stands for, and an added line takes that of the line above it.
fn mixed(old: &[(&str, &str)], new: &str, out: &mut String) {
    let old_lines: Vec<_> = old.iter().map(|l| l.0).collect();
    let new_lines: Vec<_> = new.split('\n').collect();
    let mut from: Vec<Option<usize>> = vec![None; new_lines.len()];
    // Past the deadline the comparison gets coarser; the text itself is never affected.
    let deadline = Instant::now() + Duration::from_secs(2);
    let changes =
        capture_diff_slices_deadline(Algorithm::Myers, &old_lines, &new_lines, Some(deadline));
    for change in changes {
        let (old_index, new_index, len) = match change {
            DiffOp::Equal { old_index, new_index, len } => (old_index, new_index, len),
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                (old_index, new_index, old_len.min(new_len))
            }
            DiffOp::Delete { .. } | DiffOp::Insert { .. } => continue,
        };
        for i in 0..len {
            from[new_index + i] = Some(old_index + i);
        }
    }
    let mut last = old[0].1;
    for (i, line) in new_lines.iter().enumerate() {
        out.push_str(line);
        if i + 1 < new_lines.len() {
            if let Some(end) = from[i].map(|o| old[o].1).filter(|e| !e.is_empty()) {
                last = end;
            }
            out.push_str(last);
        }
    }
}
