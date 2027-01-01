//! Who may ask a written address: the MCP servers alone. What asks for the newest version and what asks the helpers
//! keep the names in their source.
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
fn a_written_address_is_asked_for_the_mcp_servers_alone() {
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
    assert_eq!(uses, ["crates/desk-secret-use/src/uses/address.rs"]);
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
        ("app/src-tauri/src/talks_of_opencode.rs", "ollama.com"),
        ("crates/desk-helper/src/send.rs", "ollama.com"),
        ("crates/desk-newer/src/ask.rs", "api.github.com"),
    ];
    assert_eq!(names, expected.map(|(file, name)| (file.to_owned(), name.to_owned())));
}
