//! How long it takes with many files. Not a check: run it by its name, in release, and read it.

mod common;

use common::desk::*;
use desk_parcel::{Choice, Password, Refused, Save, Step};
use std::fs;
use std::time::Instant;

#[test]
#[ignore = "writes about 2 GB in the folder for temporary files"]
fn many_files() {
    let (first, mut second) = (Desk::first(), Desk::second());
    let mut seed = 7_u32;
    let mut some = |n: usize| -> Vec<u8> {
        let next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            // Half of it packs well, as text does.
            if seed & 1 == 0 { b'a' } else { (seed >> 24) as u8 }
        };
        std::iter::repeat_with(next).take(n).collect()
    };
    for n in 0..14_000 {
        let folder = first.folder().join(format!("много/папка {}", n / 100));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("файл {n}.md")), some(3000 + n % 5000)).unwrap();
    }
    fs::write(first.folder().join("голям.mp4"), some(300_000_000)).unwrap();

    let time =
        |what: &str, begun: Instant| println!("{what}: {:.1} s", begun.elapsed().as_secs_f64());
    let begun = Instant::now();
    let count = first.place.parcels().count(&first.folder(), &mut |_: Step| true).unwrap();
    time("count", begun);
    assert!(count.files.len() > 14_000);
    let begun = Instant::now();
    let file = first.save_with(Some(&Choice::default()));
    time("save, with its check", begun);
    println!("{} MB", fs::metadata(&file).unwrap().len() / 1_000_000);
    let begun = Instant::now();
    let parcel = second.place.parcels().check(&file, &mut go).unwrap();
    time("check", begun);
    let begun = Instant::now();
    let all = second.place.parcels().compare(&parcel, &second.here(), &mut go).unwrap();
    time("compare with nothing", begun);
    let mut table = second.table.clone();
    let begun = Instant::now();
    let parcels = second.place.parcels();
    let brought = parcels.bring(&parcel, &second.here(), &all, &[], &mut table, &mut go).unwrap();
    time("bring into an empty folder", begun);
    second.table = table;
    assert!(brought.stayed.is_empty());

    let (password, choice) = (Password::new("Made-up.Pass 12".into()), Choice::default());
    let rows = first.rows();
    let what = Save { password: Some(&password), ..first.place.what(rows, Some(&choice)) };
    let to = first.place.stick().join("locked.zip");
    let begun = Instant::now();
    let file = first.place.parcels().save(&what, &to, &mut go).unwrap().path;
    time("locked: save, with its check", begun);
    let mut third = Desk::second();
    let parcels = third.place.parcels();
    let begun = Instant::now();
    for _ in 0..50 {
        let refused = parcels.check_with(&file, &Password::new("друга".into()), &mut go);
        assert!(matches!(refused, Err(Refused::WrongPassword)));
    }
    println!("locked: a wrong password: {:.1} ms", begun.elapsed().as_secs_f64() * 1000.0 / 50.0);
    let begun = Instant::now();
    let parcel = parcels.check_with(&file, &password, &mut go).unwrap();
    time("locked: check", begun);
    let all = parcels.compare(&parcel, &third.here(), &mut go).unwrap();
    let mut table = third.table.clone();
    let begun = Instant::now();
    parcels.bring(&parcel, &third.here(), &all, &[], &mut table, &mut go).unwrap();
    time("locked: bring into an empty folder", begun);
    third.table = table;

    for n in (0..14_000).step_by(10) {
        let file = second.folder().join(format!("много/папка {}/файл {n}.md", n / 100));
        fs::write(file, some(4000)).unwrap();
    }
    let file = second.save_with(Some(&Choice::default()));
    let begun = Instant::now();
    let all = first.compare(&file);
    time("check and compare with the same project", begun);
    assert_eq!(all.len(), 1400);
    let mut first = first;
    let begun = Instant::now();
    first.bring(&first.place.parcels(), &file, &all).unwrap();
    time("check and bring 1400 changed files", begun);
}
