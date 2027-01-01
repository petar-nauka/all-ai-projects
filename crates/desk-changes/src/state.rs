//! The answer of `git status --porcelain=v2 --branch -z`, read while it comes.

use crate::{Changes, File, Kind, LIST_LIMIT, Taken, place};
use std::collections::{BTreeMap, HashSet};
use std::io::BufRead;
use std::path::Path;

/// `prefix`: the way from the top of the repository to the project, empty or with `/` at its
/// end. The number of the commit is whole here.
pub fn read(mut from: impl BufRead, prefix: &str) -> std::io::Result<Changes> {
    let mut seen = Changes {
        branch: None,
        commit: None,
        above: !prefix.is_empty(),
        files: vec![],
        counts: BTreeMap::new(),
        more: 0,
    };
    // Conflicts come after the changed ones and must not fall out of a long list.
    let mut conflicts = vec![];
    // Taken out for the next commit. The same file can still be on the disk, and then Git
    // names it once more, as new.
    let mut out = HashSet::new();
    while let Some(line) = item(&mut from)? {
        if let Some(oid) = line.strip_prefix("# branch.oid ") {
            seen.commit = (oid != "(initial)").then(|| oid.into());
        } else if let Some(name) = line.strip_prefix("# branch.head ") {
            seen.branch = (name != "(detached)").then(|| name.into());
        }
        let was = if line.starts_with("2 ") { item(&mut from)? } else { None };
        let Some(mut file) = entry(&line, was, prefix) else { continue };
        if seen.commit.is_none() && file.kind != Kind::Conflict {
            file.kind = Kind::New;
        }
        if line.starts_with("1 D.") {
            out.insert(file.path.clone());
        } else if line.starts_with('?') && out.remove(&file.path) {
            count(&mut seen.counts, Kind::Deleted, false);
            file = File { kind: Kind::Changed, taken: Taken::Part, ..file };
            count(&mut seen.counts, file.kind, true);
            match seen.files.iter().position(|f| f.path == file.path) {
                Some(place) => seen.files[place] = file,
                None => put(&mut seen.files, file),
            }
            continue;
        }
        count(&mut seen.counts, file.kind, true);
        put(if file.kind == Kind::Conflict { &mut conflicts } else { &mut seen.files }, file);
    }
    conflicts.append(&mut seen.files);
    conflicts.truncate(LIST_LIMIT);
    seen.files = conflicts;
    seen.more = seen.counts.values().sum::<usize>() - seen.files.len();
    Ok(seen)
}

fn put(list: &mut Vec<File>, file: File) {
    if list.len() < LIST_LIMIT {
        list.push(file);
    }
}

fn count(counts: &mut BTreeMap<Kind, usize>, kind: Kind, one_more: bool) {
    let n = counts.entry(kind).or_default();
    if one_more {
        *n += 1
    } else {
        *n -= 1
    }
    if *n == 0 {
        counts.remove(&kind);
    }
}

fn item(from: &mut impl BufRead) -> std::io::Result<Option<String>> {
    let mut bytes = vec![];
    if from.read_until(0, &mut bytes)? == 0 {
        return Ok(None);
    }
    if bytes.last() == Some(&0) {
        bytes.pop();
    }
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

fn entry(line: &str, was: Option<String>, prefix: &str) -> Option<File> {
    // The fields before the path; those of a submodule begin with `S`.
    let fields = match line.as_bytes().first()? {
        b'1' => 8,
        b'2' => 9,
        b'u' => 10,
        b'?' => 1,
        _ => return None,
    };
    let mut parts = line.splitn(fields + 1, ' ');
    parts.next();
    let (state, module) = (parts.next()?, parts.next().unwrap_or(""));
    let path = if fields == 1 { line.get(2..)? } else { parts.nth(fields - 3)? };
    let module = fields != 1 && module.starts_with('S');
    let mut state = state.chars();
    let (index, disk) = match fields {
        1 => ('.', '?'),
        _ => (state.next()?, state.next()?),
    };
    let within = |path: &str| path.strip_prefix(prefix).map(str::to_owned);
    let mut path = within(path)?;
    let mut was = was.as_deref().and_then(within);
    let kind = match (fields, index, disk) {
        (10, ..) => Kind::Conflict,
        (1, ..) => Kind::New,
        (_, _, 'D') | (_, 'D', _) => Kind::Deleted,
        (9, ..) => Kind::Renamed,
        (_, 'A', _) | (_, _, 'A') => Kind::Added,
        _ => Kind::Changed,
    };
    let taken = match (kind, index, disk) {
        (Kind::Conflict, ..) | (_, '.', _) => Taken::No,
        (_, _, '.') => Taken::Whole,
        _ => Taken::Part,
    };
    if kind == Kind::Deleted {
        // Renamed and then deleted: what is gone is the old one.
        path = was.take().unwrap_or(path);
    }
    let folder = module || path.ends_with('/');
    let path = path.trim_end_matches('/').to_owned();
    let secret = [Some(&path), was.as_ref()].iter().flatten().any(|p| place::secret(Path::new(p)));
    Some(File { path, was, kind, taken, secret, folder, filtered: false })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(text: &str, prefix: &str) -> Changes {
        read(text.as_bytes(), prefix).unwrap()
    }

    fn brief(seen: &Changes) -> Vec<(Kind, Taken, &str, Option<&str>)> {
        seen.files.iter().map(|f| (f.kind, f.taken, f.path.as_str(), f.was.as_deref())).collect()
    }

    #[test]
    fn odd_names_and_rare_states_are_read() {
        let seen = seen(
            "# branch.oid 1234\0# branch.head проба\0# stash 2\0\
             1 .M N... 100644 100644 100644 1 1 ? не е нов.md\0\
             1 .A N... 000000 000000 100644 0 0 обещан.md\0\
             1 MD N... 100644 100644 000000 1 1 махнат.md\0\
             1 .M S.M. 160000 160000 160000 1 1 подхранилище\0\
             2 RD N... 100644 100644 000000 1 1 R100 ново.md\0? старо.md\0\
             u UU N... 1 1 1 1 1 1 1 спор 1.md\0? нов  файл.md\0? друго/\0",
            "",
        );
        assert_eq!((seen.branch.as_deref(), seen.commit.as_deref()), (Some("проба"), Some("1234")));
        assert_eq!(
            brief(&seen),
            [
                (Kind::Conflict, Taken::No, "спор 1.md", None),
                (Kind::Changed, Taken::No, "? не е нов.md", None),
                (Kind::Added, Taken::No, "обещан.md", None),
                (Kind::Deleted, Taken::Part, "махнат.md", None),
                (Kind::Changed, Taken::No, "подхранилище", None),
                (Kind::Deleted, Taken::Part, "? старо.md", None),
                (Kind::New, Taken::No, "нов  файл.md", None),
                (Kind::New, Taken::No, "друго", None),
            ]
        );
        let folders: Vec<_> = seen.files.iter().filter(|f| f.folder).map(|f| &f.path).collect();
        assert_eq!(folders, ["подхранилище", "друго"]);
    }

    #[test]
    fn a_conflict_does_not_fall_out_of_a_long_list() {
        let mut text = "# branch.oid 1\0".to_owned();
        for n in 0..LIST_LIMIT + 5 {
            text += &format!("1 .M N... 1 1 1 1 1 {n}\0");
        }
        text += "u UU N... 1 1 1 1 1 1 1 спор\0";
        let seen = seen(&text, "");
        assert_eq!((seen.files.len(), seen.more), (LIST_LIMIT, 6));
        assert_eq!(seen.files[0].path, "спор");
    }
}
