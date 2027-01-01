//! What became different in a table since it was last known. The old text is not kept anywhere:
//! only a number for each line of it, from which the line cannot be read back.
use sha2::{Digest, Sha256};
use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};
use std::ops::Range;
use std::time::{Duration, Instant};

pub(crate) fn hash(line: &str) -> u64 {
    let all: [u8; 32] = Sha256::digest(line.as_bytes()).into();
    u64::from_le_bytes([all[0], all[1], all[2], all[3], all[4], all[5], all[6], all[7]])
}

/// One for each line, without the empty lines at the end.
pub fn hashes(lines: &[&str]) -> Vec<u64> {
    lines[..trimmed(lines)].iter().map(|line| hash(line)).collect()
}

pub(crate) fn trimmed(lines: &[&str]) -> usize {
    lines.iter().rposition(|line| !line.trim().is_empty()).map_or(0, |n| n + 1)
}

/// A place that changed: the lines that are new there, and how many are gone from there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outside {
    pub lines: Range<usize>,
    pub gone: usize,
}

/// `turn`: the last known line is the heading under which a seat writes now. Gives the lines of
/// its part and everything else that changed. The part is `None` when the heading itself is no
/// longer there as it was; without a turn it is always `None`, and every change is another one.
pub fn compare(known: &[u64], lines: &[&str], turn: bool) -> (Option<Range<usize>>, Vec<Outside>) {
    let now = hashes(lines);
    if turn && now.starts_with(known) {
        return (Some(known.len()..now.len()), vec![]);
    }
    if now == known {
        return (None, vec![]);
    }
    // Past the deadline the comparison gets coarser: more is told as changed, never less.
    let deadline = Some(Instant::now() + Duration::from_secs(2));
    let changes = capture_diff_slices_deadline(Algorithm::Myers, known, &now, deadline);
    let heading = known.len().wrapping_sub(1);
    let place = changes.iter().find_map(|change| match *change {
        DiffOp::Equal { old_index, new_index, len } if turn => {
            (old_index..old_index + len).contains(&heading).then(|| new_index + heading - old_index)
        }
        _ => None,
    });
    let outside = changes.iter().filter_map(|change| {
        let (at, new, gone) = match *change {
            DiffOp::Equal { .. } => return None,
            DiffOp::Delete { old_len, new_index, .. } => (new_index, 0, old_len),
            DiffOp::Insert { new_index, new_len, .. } => (new_index, new_len, 0),
            DiffOp::Replace { old_len, new_index, new_len, .. } => (new_index, new_len, old_len),
        };
        (place.is_none_or(|place| at <= place)).then_some(Outside { lines: at..at + new, gone })
    });
    let outside = outside.collect();
    (place.map(|place| place + 1..now.len()), outside)
}
