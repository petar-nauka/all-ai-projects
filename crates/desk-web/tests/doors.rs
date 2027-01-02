//! Who may ask a written address: the MCP servers, and the list of models of a platform that the user typed. Everybody
//! else keeps the name in the source, and all names stand here.
use std::fs;
use std::path::{Path, PathBuf};

fn sources(folder: &Path, all: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for one in entries.map(Result::unwrap) {
        let (path, name) = (one.path(), one.file_name());
        let kind = one.file_type().unwrap();
        // Neither what was built, nor a link into another copy, nor an example, which is no part of the program.
        if kind.is_dir()
            && !["target", "node_modules", "out", "examples"].iter().any(|own| name == *own)
        {
            sources(&path, all);
        } else if kind.is_file() && path.extension().is_some_and(|ending| ending == "rs") {
            all.push(path);
        }
    }
}

#[test]
fn who_asks_a_written_address_and_which_names_are_in_the_source() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = vec![];
    for part in ["crates", "panels", "app/src-tauri"] {
        sources(&root.join(part), &mut all);
    }
    let has = |path: &Path, word: &str| fs::read_to_string(path).unwrap().contains(word);
    let name =
        |path: &PathBuf| path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
    let own = |path: &&PathBuf| !name(path).starts_with("crates/desk-web/");
    let mut uses: Vec<_> =
        all.iter().filter(own).filter(|path| has(path, "ask_address")).map(name).collect();
    uses.sort();
    assert_eq!(
        uses,
        [
            "crates/desk-models/src/asked.rs",
            "crates/desk-relay/src/relay.rs",
            "crates/desk-secret-use/src/uses/address.rs"
        ]
    );
    // The names on the web, where the program asks by itself: `Server::Web`, and `To::Web` of the relay.
    let mut names: Vec<_> = all
        .iter()
        .filter(own)
        .flat_map(|path| {
            let text = fs::read_to_string(path).unwrap();
            let code = text.lines().filter(|line| !line.trim_start().starts_with("//"));
            code.flat_map(|line| line.split("::Web(\"").skip(1))
                .map(|rest| (name(path), rest.split('"').next().unwrap().to_owned()))
                .collect::<Vec<_>>()
        })
        .collect();
    names.sort();
    let expected = [
        ("crates/desk-helper/src/send.rs", "ollama.com"),
        ("crates/desk-models/src/place.rs", "ollama.com"),
        ("crates/desk-models/src/platform.rs", "api.deepinfra.com"),
        ("crates/desk-models/src/platform.rs", "api.fireworks.ai"),
        ("crates/desk-models/src/platform.rs", "api.together.ai"),
        ("crates/desk-models/src/platform.rs", "huggingface.co"),
        ("crates/desk-models/src/platform.rs", "openrouter.ai"),
        ("crates/desk-models/src/platform.rs", "router.huggingface.co"),
        ("crates/desk-newer/src/ask.rs", "api.github.com"),
        ("crates/desk-newer/src/ask.rs", "registry.npmjs.org"),
        ("crates/desk-opencode/src/own.rs", "registry.npmjs.org"),
    ];
    assert_eq!(names, expected.map(|(file, name)| (file.to_owned(), name.to_owned())));

    // And a name or a port that does not stand there in full: the ports of the trials, and nothing on the web.
    let mut open = vec![];
    for path in all.iter().filter(own) {
        let file = name(path);
        if !file.contains("/src/") || file.contains("/trial/") {
            continue;
        }
        let text = fs::read_to_string(path).unwrap();
        let program = text.split("#[cfg(test)]").next().unwrap();
        // Forms that the search below would not see.
        let after = text.split("#[cfg(test)]").nth(1).unwrap_or_default();
        let last = after.trim_start().starts_with("mod ") || !after.contains("::Web(");
        assert!(last, "{file}: the program goes on after its tests");
        for form in ["Server::*", "Server::{", "desk_web::*", ".leak()", "Box::leak"] {
            assert!(!program.contains(form), "{file}: {form}");
        }
        for line in program.lines().filter(|line| !line.trim_start().starts_with("//")) {
            let bare = ["Server::Web", "Server::Here", "To::Web", "To::Here"].iter().any(|door| {
                let more = |rest: &str| rest.starts_with(|c: char| c == '(' || c.is_alphanumeric());
                line.split(door).skip(1).any(|rest| !more(rest))
            });
            assert!(!bare, "{file}: {line}");
            for door in ["::Web(", "::Here("] {
                for rest in line.split(door).skip(1) {
                    let full = if door == "::Web(" {
                        rest.starts_with('"')
                    } else {
                        rest.split(')').next().unwrap().parse::<u16>().is_ok()
                    };
                    if !full {
                        open.push(format!("{file} {door}"));
                    }
                }
            }
        }
    }
    open.sort();
    open.dedup();
    let expected = [
        "app/src-tauri/src/newer.rs ::Here(",
        "app/src-tauri/src/own_opencode.rs ::Here(",
        "app/src-tauri/src/secret_use.rs ::Here(",
        "crates/desk-models/src/place.rs ::Here(",
        "crates/desk-newer/src/ask.rs ::Here(",
    ];
    assert_eq!(open, expected);
    // Ollama on this computer has the only port that is written in full, but for the one where nobody listens.
    let place = fs::read_to_string(root.join("crates/desk-models/src/place.rs")).unwrap();
    assert!(place.contains("Server::Here(11434)") && place.contains("Server::Here(1)"));
}
