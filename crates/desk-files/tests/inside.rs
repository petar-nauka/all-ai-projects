use desk_files::*;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tempfile::TempDir;

struct Place {
    _temp: TempDir,
    dir: PathBuf,
    root: Root,
}

fn place(files: &[(&str, &str)]) -> Place {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("Проект");
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    let root = Root::open(&dir).unwrap();
    Place { _temp: temp, dir, root }
}

fn what(text: &str) -> TextSearch<'_> {
    TextSearch { text, skip: DEFAULT_SKIP, limit: 1000, lines: 5, portion: 10 }
}

fn search(p: &Place, what: &TextSearch) -> (Vec<FoundInside>, TextSearchEnd) {
    let mut found = vec![];
    let end = p
        .root
        .search_inside(what, &AtomicBool::new(false), |part| {
            assert!(!part.is_empty());
            found.extend(part);
        })
        .unwrap();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(end.found, found.iter().map(|f| f.lines.len()).sum::<usize>());
    (found, end)
}

/// The number, the column and the three parts of every line.
fn lines(p: &Place, text: &str) -> Vec<(usize, usize, String)> {
    let (found, _) = search(p, &what(text));
    found
        .into_iter()
        .flat_map(|f| f.lines)
        .map(|l| (l.number, l.column, format!("{}[{}]{}", l.before, l.hit, l.after)))
        .collect()
}

fn expect(items: &[(usize, usize, &str)]) -> Vec<(usize, usize, String)> {
    items.iter().map(|(n, c, s)| (*n, *c, s.to_string())).collect()
}

#[test]
fn capitals_do_not_matter_in_cyrillic_either() {
    let p = place(&[("а.md", "нищо\nЗа ВОДОРОДА тук\nводород\n"), ("Папка/б.txt", "Водород")]);
    assert_eq!(
        lines(&p, "воДОрод"),
        expect(&[(1, 0, "[Водород]"), (2, 3, "За [ВОДОРОД]А тук"), (3, 0, "[водород]")])
    );
    let (found, end) = search(&p, &what("водород"));
    let paths: Vec<_> = found.iter().map(|f| f.path.clone()).collect();
    assert_eq!(paths, [PathBuf::from("Папка/б.txt"), PathBuf::from("а.md")]);
    assert_eq!((end.files, end.found, end.cancelled), (2, 3, false));
}

#[test]
fn lines_are_counted_as_an_editor_counts_them() {
    let p = place(&[("а.md", "\u{feff}х 1\r\n2 х\r3\n\n  😀 х х\r\nкрай")]);
    // The BOM is no part of the text, the pair of UTF-16 counts for two, one place in a line.
    assert_eq!(lines(&p, "х"), expect(&[(1, 0, "[х] 1"), (2, 2, "2 [х]"), (5, 5, "😀 [х] х")]));
}

#[test]
fn the_text_is_no_pattern() {
    let p = place(&[("а.md", "abc\na.c\n(x|y)*\nдве  думи\nдве думи")]);
    assert_eq!(lines(&p, "a.c"), expect(&[(2, 0, "[a.c]")]));
    assert_eq!(lines(&p, "(X|"), expect(&[(3, 0, "[(x|]y)*")]));
    assert_eq!(lines(&p, "две думи"), expect(&[(5, 0, "[две думи]")]));
    for nothing in ["", "  "] {
        assert_eq!(search(&p, &what(nothing)), (vec![], TextSearchEnd::default()));
    }
}

#[test]
fn a_long_line_is_cut_around_the_text() {
    let long = "дума ".repeat(80);
    let p = place(&[("а.md", &format!("{long}ТУК {long}"))]);
    let (found, _) = search(&p, &TextSearch { limit: 10_000, ..what("тук") });
    let line = &found[0].lines[0];
    assert_eq!((line.number, line.column, line.hit.as_str()), (1, 400, "ТУК"));
    assert!(line.before.starts_with('…') && line.before.ends_with("дума "));
    assert!(line.after.starts_with(" дума") && line.after.ends_with('…'));
    assert!(line.before.chars().count() + line.after.chars().count() < 300);
}

#[test]
fn a_file_gives_no_more_lines_than_asked() {
    let p = place(&[("а.md", &"х\n".repeat(6)), ("б.md", &"х\n".repeat(5))]);
    let (found, end) = search(&p, &what("х"));
    assert_eq!(
        found.iter().map(|f| (f.lines.len(), f.more)).collect::<Vec<_>>(),
        [(5, true), (5, false)]
    );
    assert_eq!(end.found, 10);
}

#[test]
fn what_is_not_searched_is_counted() {
    let p = place(&[
        ("а.md", "търсено"),
        ("нула.bin", "търсено\0"),
        ("голям.md", &"търсено ".repeat(200)),
        ("node_modules/а.md", "търсено"),
        (".git/а.md", "търсено"),
    ]);
    fs::write(p.dir.join("стар.txt"), [0xf2, 0xfa, 0xf0]).unwrap();
    let (found, end) = search(&p, &what("търсено"));
    assert_eq!(found.len(), 1);
    assert_eq!((end.files, end.not_text, end.too_large, end.unreadable), (3, 2, 1, 0));
}

#[test]
fn a_junction_is_not_entered() {
    let p = place(&[("а.md", "търсено")]);
    let away = tempfile::tempdir().unwrap();
    fs::write(away.path().join("б.md"), "търсено").unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(p.dir.join("навън"))
        .arg(away.path())
        .output()
        .unwrap();
    assert!(made.status.success());
    assert_eq!(search(&p, &what("търсено")).0.len(), 1);
}

#[test]
fn a_cancelled_search_stops() {
    let names: Vec<_> = (0..600).map(|i| format!("{i}.md")).collect();
    let files: Vec<_> = names.iter().map(|n| (n.as_str(), "търсено")).collect();
    let p = place(&files);
    let cancel = AtomicBool::new(false);
    let mut given = 0;
    let end = p
        .root
        .search_inside(&what("търсено"), &cancel, |part| {
            given += part.len();
            cancel.store(true, Ordering::Relaxed);
        })
        .unwrap();
    assert!(end.cancelled);
    assert_eq!(end.found, given);
    assert!(given < 600, "{given}");
}
