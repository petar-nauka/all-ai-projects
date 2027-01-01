//! Times on this machine, on files made in a temporary folder:
//! `cargo run --release --example measure`
use desk_files::*;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

fn show(what: &str, mut ms: Vec<f64>) {
    let first = ms[0];
    ms.sort_by(f64::total_cmp);
    let median = ms[ms.len() / 2];
    println!(
        "{what:<44} first {first:>7.2}  median {median:>7.2}  peak {:>7.2}  runs {}",
        ms[ms.len() - 1],
        ms.len()
    );
}

fn times(n: usize, mut f: impl FnMut() -> f64) -> Vec<f64> {
    (0..n).map(|_| f()).collect()
}

fn main() {
    let temp = tempfile::tempdir().unwrap();
    for i in 0..10_000 {
        // The order in which they are made is not the order of the names.
        let name = format!("Статия за водорода {:05}.md", (i * 7919) % 10_000);
        fs::write(temp.path().join(name), "# Заглавие\r\n\r\nТекст на статията.\r\n").unwrap();
    }
    let root = Root::open(temp.path()).unwrap();
    let here = Path::new("");
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;

    println!("milliseconds; one folder with 10,000 files");
    show(
        "list, to the first portion of 100",
        times(21, || {
            let t = Instant::now();
            black_box(root.list(here).unwrap().portion(0, 100));
            ms(t)
        }),
    );
    show(
        "list, to the last portion of 100",
        times(21, || {
            let t = Instant::now();
            let level = root.list(here).unwrap();
            for i in 0..100 {
                assert_eq!(black_box(level.portion(i * 100, 100)).len(), 100);
            }
            ms(t)
        }),
    );
    let search = |to_end: bool| {
        let t = Instant::now();
        let (cancel, mut first) = (AtomicBool::new(false), None);
        let what = Search { words: "водорода", skip: DEFAULT_SKIP, portion: 100 };
        root.search(&what, &cancel, |_| {
            first.get_or_insert(ms(t));
        })
        .unwrap();
        if to_end { ms(t) } else { first.unwrap() }
    };
    show("search by name, to the first 100 results", times(21, || search(false)));
    show("search by name, to the end", times(21, || search(true)));

    let file = Path::new("Статия за водорода 00042.md");
    let mut n = 0;
    show(
        "save of a small file, with flush to disk",
        times(21, || {
            let Opened::Text(read) = root.read(file, 1 << 20).unwrap() else { panic!() };
            n += 1;
            let t = Instant::now();
            root.save(file, &read.version, &format!("{}{n}\n", read.text)).unwrap();
            ms(t)
        }),
    );
}
