use crate::root::{kind, plain, usable};
use crate::{FileError, Kind, Root, Stamp};
use std::io::Read;
use std::path::{Path, PathBuf};

/// How a file looks from outside, and whether it begins as a picture that `picture` gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct About {
    pub stamp: Stamp,
    pub picture: bool,
}

impl Root {
    /// The bytes of a picture: PNG, JPEG, GIF, WebP, BMP, ICO or AVIF, by how the file begins and
    /// not by its name. These hold only points of colour. SVG is text that can carry a script, so it
    /// is refused like everything else. A file over `limit` bytes is not read.
    pub fn picture(&self, file: &Path, limit: u64) -> Result<Vec<u8>, FileError> {
        let (mut file, size) = self.open_file(file)?;
        let mut bytes = vec![];
        file.by_ref().take(12).read_to_end(&mut bytes)?;
        if !is_picture(&bytes) {
            return Err(FileError::NotAPicture);
        }
        if size <= limit {
            // One more than the limit: the file can grow while it is read.
            file.take((limit + 1).saturating_sub(bytes.len() as u64)).read_to_end(&mut bytes)?;
        }
        if size > limit || bytes.len() as u64 > limit {
            return Err(FileError::TooLarge);
        }
        Ok(bytes)
    }

    /// Only the beginning of the file is read.
    pub fn about(&self, file: &Path) -> Result<About, FileError> {
        let (file, _) = self.open_file(file)?;
        let stamp = Stamp::of(&file.metadata()?);
        let mut bytes = vec![];
        file.take(12).read_to_end(&mut bytes)?;
        Ok(About { stamp, picture: is_picture(&bytes) })
    }

    /// The real path of a file, after all links, as other programs write it: for a program that
    /// is to open the file itself.
    pub fn real_file(&self, file: &Path) -> Result<PathBuf, FileError> {
        match self.real_path(file)? {
            (path, Kind::File) => Ok(path),
            _ => Err(FileError::NotAFile),
        }
    }

    /// The same of a folder. The empty path is the root.
    pub fn real_folder(&self, folder: &Path) -> Result<PathBuf, FileError> {
        match self.real_path(folder)? {
            (path, Kind::Folder) => Ok(path),
            _ => Err(FileError::NotAFolder),
        }
    }

    /// The same of either, and which of the two it is. A name that other programs would read as
    /// another one is refused: `а.exe ` with a space at its end is `а.exe` to them.
    pub fn real_path(&self, path: &Path) -> Result<(PathBuf, Kind), FileError> {
        let real = self.existing(path)?;
        for name in self.below(&real) {
            usable(name)?;
        }
        let kind = kind(real.metadata()?.file_type());
        Ok((plain(&real)?, kind))
    }
}

fn is_picture(start: &[u8]) -> bool {
    [&b"\x89PNG\r\n\x1a\n"[..], b"\xff\xd8\xff", b"GIF87a", b"GIF89a"]
        .iter()
        .any(|kind| start.starts_with(kind))
        || (start.starts_with(b"RIFF") && start.get(8..12) == Some(b"WEBP"))
        || matches!(start.get(4..12), Some(b"ftypavif" | b"ftypavis"))
        // These two begin with little, so also what must be zero is looked at.
        || (start.starts_with(b"BM") && start.get(6..10) == Some(&[0; 4]))
        || (start.starts_with(b"\0\0\x01\0")
            && start.get(9) == Some(&0)
            && matches!(start.get(10..12), Some([0 | 1, 0])))
}
