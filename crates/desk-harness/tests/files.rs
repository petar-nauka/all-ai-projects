//! The files of a level against those of the starter of the repository. The sums in `starter/` were
//! made by running it (`starter/make.py`).
use desk_harness::{About, Level, files};
use sha2::{Digest, Sha256};

const ABOUT: About = About {
    project: "Магазин & „Лято“", owner: "Собственик", day: "2027-01-02"
};

#[test]
fn each_level_is_byte_for_byte_that_of_the_starter() {
    let starter = [
        include_str!("starter/level-1.txt"),
        include_str!("starter/level-2.txt"),
        include_str!("starter/level-3.txt"),
    ];
    for (level, (starter, count)) in
        Level::ALL.into_iter().zip(starter.into_iter().zip([13, 24, 37]))
    {
        let made: Vec<_> = files(level, &ABOUT)
            .into_iter()
            .map(|made| {
                let sum = Sha256::digest(made.text.as_bytes());
                (sum.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), made.path)
            })
            .collect();
        let wanted: Vec<_> = starter.lines().map(|line| line.split_once("  ").unwrap()).collect();
        assert_eq!(made.len(), count);
        for ((sum, path), wanted) in made.iter().zip(&wanted) {
            assert_eq!((sum.as_str(), *path), *wanted, "{level:?}");
        }
        assert_eq!(made.len(), wanted.len());
    }
}

#[test]
fn eight_places_of_the_entry_wait_for_the_user_and_nothing_else_is_left_open() {
    for level in Level::ALL {
        for made in files(level, &ABOUT) {
            // The marks in a program are what it looks for.
            if made.path.ends_with(".py") {
                continue;
            }
            // `new_task.py` puts the title there, for each new task.
            let text = match made.path {
                "work/_templates/task.md" => made.text.replacen("# {{TITLE}}", "", 1),
                _ => made.text.clone(),
            };
            assert!(!text.contains("{{"), "{}", made.path);
            assert!(
                !made.text.contains("<!-- L") && !made.text.contains("<!-- +"),
                "{}",
                made.path
            );
            if made.path == "AGENTS.md" {
                // His name is often in that path, and the file goes into Git.
                assert!(made.text.contains("The working folder is `{absolute path}`;"));
                assert!(made.text.contains("Owner: Собственик."));
                if level == Level::Small {
                    assert_eq!(made.places, 8);
                }
            }
        }
    }
}
