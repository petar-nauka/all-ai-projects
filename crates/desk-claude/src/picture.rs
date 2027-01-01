//! A picture for a message, looked at before it is sent.
//!
//! DOCUMENTED, read on 2026-12-29: `agent-sdk/streaming-vs-single-mode`, "Send a follow-up with
//! an image", for the block; `errors`, "Unable to resize image", for the four kinds, and "Image
//! was too large", for the longest side. That page names 3000 pixels when more than 20 pictures
//! are in the conversation: the library does not count those.

use crate::error::Error;
use serde_json::{Value, json};
use std::fmt;

/// The longest side, in pixels.
const LONGEST: u32 = 8000;
/// A whole request to the model may have 32 MB, says `errors`, "Request too large". The
/// conversation goes with it, so that a message below this can still be too large.
pub(crate) const REQUEST: usize = 32 * 1024 * 1024;

/// A PNG, JPEG, GIF or WebP that can be sent. `Debug` shows nothing of it.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    kind: &'static str,
    base64: String,
    size: (u32, u32),
}

impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Picture { .. }")
    }
}

impl Picture {
    /// `kind` is the name that the caller has for it, such as `image/png`, and has to be what the
    /// bytes say too.
    pub fn new(kind: &str, base64: &str) -> Result<Self, Error> {
        let bytes = decode(base64).ok_or(Error::PictureBroken)?;
        let is = what(&bytes).filter(|is| *is == kind).ok_or(Error::PictureKind)?;
        let (wide, high) = size(is, &bytes).ok_or(Error::PictureBroken)?;
        if wide == 0 || high == 0 {
            return Err(Error::PictureBroken);
        }
        if wide.max(high) > LONGEST {
            return Err(Error::PictureTooLong);
        }
        Ok(Self { kind: is, base64: base64.into(), size: (wide, high) })
    }

    pub fn kind(&self) -> &'static str {
        self.kind
    }

    /// How wide and how high it is, in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub(crate) fn block(&self) -> Value {
        json!({ "type": "image", "source":
            { "type": "base64", "media_type": self.kind, "data": self.base64 } })
    }

    pub(crate) fn length(&self) -> usize {
        self.base64.len()
    }
}

fn decode(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let value = |b: u8| {
        Some(match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    };
    let letters = text.trim_end_matches('=');
    if text.len() - letters.len() > 2 {
        return None;
    }
    let mut all = Vec::with_capacity(text.len() / 4 * 3);
    for four in letters.as_bytes().chunks(4) {
        let mut n = 0;
        for at in 0..4 {
            n = n << 6 | u32::from(four.get(at).map_or(Some(0), |b| value(*b))?);
        }
        all.extend(&n.to_be_bytes()[1..four.len()]);
    }
    Some(all)
}

fn what(bytes: &[u8]) -> Option<&'static str> {
    Some(match bytes {
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => "image/png",
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => "image/gif",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ => return None,
    })
}

/// How wide and how high, as the head of the file says.
fn size(kind: &str, bytes: &[u8]) -> Option<(u32, u32)> {
    let small = |at: usize| Some(u32::from(u16::from_le_bytes(*bytes.get(at..)?.first_chunk()?)));
    match kind {
        "image/png" => {
            let number = |at: usize| Some(u32::from_be_bytes(*bytes.get(at..)?.first_chunk()?));
            Some((number(16)?, number(20)?))
        }
        "image/gif" => Some((small(6)?, small(8)?)),
        "image/webp" => match bytes.get(12..16)? {
            b"VP8X" => {
                let three =
                    |at: usize| Some(small(at)? + (u32::from(*bytes.get(at + 2)?) << 16) + 1);
                Some((three(24)?, three(27)?))
            }
            b"VP8L" => {
                let n = u32::from_le_bytes(*bytes.get(21..)?.first_chunk()?);
                Some(((n & 0x3fff) + 1, (n >> 14 & 0x3fff) + 1))
            }
            b"VP8 " => Some((small(26)? & 0x3fff, small(28)? & 0x3fff)),
            _ => None,
        },
        _ => jpeg(bytes),
    }
}

/// Goes from part to part up to the one that holds the size.
fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    let number =
        |at: usize| Some(usize::from(u16::from_be_bytes(*bytes.get(at..)?.first_chunk()?)));
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        match *bytes.get(at + 1)? {
            0xff => at += 1,
            0x01 | 0xd0..=0xd8 => at += 2,
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => {
                return Some((number(at + 7)? as u32, number(at + 5)? as u32));
            }
            0xd9 | 0xda => return None,
            _ => at += 2 + number(at + 2)?.max(2),
        }
    }
}
