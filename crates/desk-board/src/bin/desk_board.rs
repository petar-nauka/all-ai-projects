//! For a session: the rules of the board, and whether `tablo.json` in this folder is as it has to be.
//! 0: all is well. 1: something has to be changed. 2: it was not looked at.

use desk_board::{Fault, HELP, Time, check_here};
use desk_files::Root;
use std::process::exit;

const USE: &str = "desk-board help | desk-board check, in the folder of the project";

fn main() {
    let words: Vec<_> = std::env::args().skip(1).collect();
    match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] | ["help" | "--help" | "-h"] => print!("{HELP}"),
        ["check"] => exit(look()),
        _ => {
            eprintln!("{USE}");
            exit(2);
        }
    }
}

fn look() -> i32 {
    let here = std::env::current_dir().map_err(|e| e.to_string());
    let root = match here.and_then(|here| Root::open(&here).map_err(|e| e.to_string())) {
        Ok(root) => root,
        Err(e) => {
            eprintln!("This folder does not open: {e}");
            return 2;
        }
    };
    let why = match check_here(&root, Time::now()) {
        Ok(Some(report)) => {
            for one in &report.warns {
                println!("NOTE {one}");
            }
            if report.errors.is_empty() {
                println!("All is well: the user sees it now.");
                return 0;
            }
            println!("To change: {}", report.errors.len());
            for one in &report.errors {
                println!("- {one}");
            }
            return 1;
        }
        Ok(None) => "There is no tablo.json in this folder. Its form: desk-board help".into(),
        Err(Fault::Broken { line }) => {
            println!("tablo.json is not JSON, line {line}");
            return 1;
        }
        Err(Fault::NotBoard | Fault::NotText) => {
            println!("tablo.json is no board. Its form: desk-board help");
            return 1;
        }
        Err(Fault::TooLarge) => "tablo.json is over 1 MB".into(),
        Err(Fault::Own) => {
            "This project has a skill „tablo“ with rules of its own. Use that one.".into()
        }
        Err(Fault::Gone | Fault::Busy) => String::from("tablo.json cannot be read now"),
    };
    eprintln!("{why}");
    2
}
