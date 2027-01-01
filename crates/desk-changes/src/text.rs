//! What a file holds, and whether two texts differ in their lines.

use crate::{Ends, Same, Side, place};
use std::fs;
use std::io::Read;
use std::path::Path;

/// The same as the limit of the comparison in the files panel.
pub const TEXT_LIMIT: u64 = 5 * 1024 * 1024;

const BOM: &str = "\u{feff}";

pub fn on_disk(project: &Path, path: &str) -> Side {
    let real = match place::real(project, path) {
        Ok(real) => real,
        Err(side) => return side,
    };
    let Ok(about) = real.metadata() else { return Side::Closed };
    if !about.is_file() {
        return Side::Folder;
    }
    if about.len() > TEXT_LIMIT {
        return Side::TooLarge { size: about.len() };
    }
    let mut bytes = vec![];
    // One more than the limit: the file can grow while it is read.
    match fs::File::open(real).and_then(|f| f.take(TEXT_LIMIT + 1).read_to_end(&mut bytes)) {
        Ok(size) if size as u64 > TEXT_LIMIT => Side::TooLarge { size: size as u64 },
        Ok(_) => side(&bytes),
        Err(_) => Side::Closed,
    }
}

pub fn side(bytes: &[u8]) -> Side {
    let wide = bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]);
    if !wide && bytes.contains(&0) {
        return Side::NotText;
    }
    let Ok(all) = std::str::from_utf8(bytes) else { return Side::Encoding };
    let text = all.strip_prefix(BOM).unwrap_or(all);
    Side::Text { text: text.into(), bom: text.len() != all.len(), ends: ends(text) }
}

fn ends(text: &str) -> Ends {
    let pairs = text.matches("\r\n").count();
    let lf = text.matches('\n').count() - pairs;
    let cr = text.matches('\r').count() - pairs;
    match (lf, pairs, cr) {
        (0, 0, 0) => Ends::None,
        (_, 0, 0) => Ends::Lf,
        (0, _, 0) => Ends::CrLf,
        (0, 0, _) => Ends::Cr,
        _ => Ends::Mixed,
    }
}

pub fn same(old: &Side, new: &Side) -> Option<Same> {
    let (Side::Text { text: a, bom: a_bom, .. }, Side::Text { text: b, bom: b_bom, .. }) =
        (old, new)
    else {
        return None;
    };
    if a == b {
        return Some(if a_bom == b_bom { Same::Whole } else { Same::Bom });
    }
    let lines = |text: &str| text.replace("\r\n", "\n").replace('\r', "\n");
    (lines(a) == lines(b)).then_some(Same::Ends)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ends_are_counted_and_not_changed() {
        for (text, kind) in [
            ("а", Ends::None),
            ("а\nб\n", Ends::Lf),
            ("а\r\nб", Ends::CrLf),
            ("а\rб\r", Ends::Cr),
            ("а\r\nб\n", Ends::Mixed),
            ("а\r\r\nб", Ends::Mixed),
        ] {
            let Side::Text { text: kept, ends, .. } = side(text.as_bytes()) else { panic!() };
            assert_eq!((kept.as_str(), ends), (text, kind), "{text:?}");
        }
    }

    #[test]
    fn an_empty_file_is_a_text() {
        assert_eq!(side(b""), Side::Text { text: "".into(), bom: false, ends: Ends::None });
    }
}
