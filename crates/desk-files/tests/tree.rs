//! The generated tree of project-desk/bench: 50 folders, 10,000 files, built into a temporary
//! folder with `py`. Nothing outside that folder is read or written.
use desk_files::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

fn all_files(root: &Root, folder: PathBuf, out: &mut Vec<PathBuf>, folders: &mut usize) {
    for e in root.list(&folder).unwrap().portion(0, usize::MAX) {
        let path = folder.join(&e.name);
        match e.kind {
            Kind::Folder => {
                *folders += 1;
                all_files(root, path, out, folders);
            }
            _ => out.push(path),
        }
    }
}

#[derive(Default)]
struct Seen {
    marks: u32,
    crlf: u32,
    lf: u32,
    edited: u32,
    refused: Vec<(String, WhyViewOnly)>,
}

/// Reads every file of `part`. Every 25th of the whole tree is edited: one line is added at the
/// end, and only that may differ.
fn check(root: &Root, dir: &Path, part: &[PathBuf], first: usize) -> Seen {
    let mut seen = Seen::default();
    for (i, file) in part.iter().enumerate() {
        let read = match root.read(file, 1 << 20).unwrap() {
            Opened::Text(read) => read,
            Opened::ViewOnly(why) => {
                seen.refused.push((file.file_name().unwrap().to_str().unwrap().to_owned(), why));
                continue;
            }
        };
        seen.marks += read.bom as u32;
        seen.crlf += (read.line_endings == LineEndings::CrLf) as u32;
        seen.lf += (read.line_endings == LineEndings::Lf) as u32;
        if (first + i) % 25 == 0 {
            let before = fs::read(dir.join(file)).unwrap();
            let line =
                if read.text.ends_with('\n') { "нов ред\n" } else { "\nнов ред" };
            root.save(file, &read.version, &format!("{}{line}", read.text)).unwrap();
            let after = fs::read(dir.join(file)).unwrap();
            assert!(after.starts_with(&before), "{file:?}");
            let added = std::str::from_utf8(&after[before.len()..]).unwrap();
            let end = if read.line_endings == LineEndings::CrLf { "\r\n" } else { "\n" };
            assert_eq!(added, line.replace('\n', end), "{file:?}");
            seen.edited += 1;
        }
    }
    seen
}

#[test]
fn the_generated_tree() {
    let start = Instant::now();
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().canonicalize().unwrap().join("Тестови данни");
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bench/make_tree.py");
    let built = Command::new("py")
        .arg(script)
        .args(["build", "--out"])
        .arg(temp.path().join("Тестови данни"))
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));

    let root = Root::open(&dir).unwrap();
    let (mut files, mut folders) = (vec![], 0);
    all_files(&root, PathBuf::new(), &mut files, &mut folders);
    assert_eq!((files.len(), folders), (10_000, 50));
    assert!(files.iter().any(|f| f.to_str().unwrap().chars().count() > 260));

    eprintln!("built and listed after {:.1} s", start.elapsed().as_secs_f64());

    // Every file is read, in a few threads at a time.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    let share = files.len().div_ceil(threads);
    let seen: Vec<Seen> = std::thread::scope(|s| {
        let work: Vec<_> = files
            .chunks(share)
            .enumerate()
            .map(|(n, part)| {
                s.spawn({
                    let (root, dir) = (&root, &dir);
                    move || check(root, dir, part, n * share)
                })
            })
            .collect();
        work.into_iter().map(|w| w.join().unwrap()).collect()
    });
    let (mut marks, mut crlf, mut lf, mut edited, mut refused) = (0, 0, 0, 0, vec![]);
    for part in seen {
        marks += part.marks;
        crlf += part.crlf;
        lf += part.lf;
        edited += part.edited;
        refused.extend(part.refused);
    }
    eprintln!(
        "read after {:.1} s, {threads} threads, {edited} files edited",
        start.elapsed().as_secs_f64()
    );
    assert!(edited >= 398);
    eprintln!("BOM {marks}, CRLF {crlf}, LF {lf}, view only {refused:?}");
    assert!(marks > 0 && crlf > 0 && lf > 0);
    refused.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(refused.len(), 2);
    assert!(matches!(refused[0].1, WhyViewOnly::TooLarge { .. }));
    assert_eq!(refused[1], ("Стара кодировка windows-1251.txt".into(), WhyViewOnly::NotUtf8));

    let old = Path::new("Особени случаи/Стара кодировка windows-1251.txt");
    let same = root.read(Path::new("Особени случаи/Редове LF.md"), 1 << 20).unwrap();
    let Opened::Text(same) = same else { panic!() };
    let view = root.view(old, Encoding::Windows1251, 1 << 20).unwrap();
    assert!(same.text.starts_with(view.text.as_str()), "the same text in both encodings");

    let what = Search { words: "водород .csv", skip: DEFAULT_SKIP, portion: 50 };
    let mut hits = vec![];
    root.search(&what, &AtomicBool::new(false), |part| hits.extend(part)).unwrap();
    let expected = files.iter().filter(|f| {
        let name = f.file_name().unwrap().to_str().unwrap().to_lowercase();
        name.contains("водород") && name.contains(".csv")
    });
    assert_eq!(hits.len(), expected.count());
    assert!(!hits.is_empty());
}
