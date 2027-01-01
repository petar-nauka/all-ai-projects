//! What lies in the project does not decide what runs: with the real npm, Python and `cmd.exe`, a made-up package
//! and two made-up registries on this computer. The home of the user is made up too, so nothing of the real one is
//! read, and nothing is asked of the internet. Without one of these programs its test says so and does nothing.
mod common;

use common::*;
use desk_secret_use::{HelperSetup, McpKey, McpPlaces, McpServer, McpWay, words_of};
use serde_json::json;
use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const NUMBER: i64 = 3;

/// The full path of a program of this computer.
fn program(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let found =
        std::env::split_paths(&path).map(|part| part.join(name)).find(|file| file.is_file());
    if found.is_none() {
        eprintln!("NOT TRIED: there is no {name} here");
    }
    found
}

/// Says who it is, and whether it has the key.
fn says(who: &str) -> String {
    format!("console.log('{who}', process.env.SHOP_KEY ? 'with the key' : 'without it');\n")
}

fn package(folder: &Path, who: &str) {
    fs::create_dir_all(folder).unwrap();
    let about = json!({ "name": "stock-mcp", "version": "1.4.2", "bin": { "stock-mcp": "s.js" } });
    fs::write(folder.join("package.json"), about.to_string()).unwrap();
    fs::write(folder.join("s.js"), format!("#!/usr/bin/env node\n{}", says(who))).unwrap();
}

/// A registry with one package. Its address, and how many times it was asked.
fn registry(root: &Path, who: &str) -> (String, Arc<AtomicUsize>) {
    let place = root.join(format!("registry {who}"));
    package(&place.join("package"), who);
    let tar = Path::new(&std::env::var_os("SystemRoot").unwrap()).join(r"System32\tar.exe");
    let packed =
        Command::new(tar).args(["-czf", "p.tgz", "package"]).current_dir(&place).status().unwrap();
    assert!(packed.success());
    let packed = fs::read(place.join("p.tgz")).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", listener.local_addr().unwrap());
    let asked = Arc::new(AtomicUsize::new(0));
    let about = json!({
        "name": "stock-mcp",
        "dist-tags": { "latest": "1.4.2" },
        "versions": { "1.4.2": {
            "name": "stock-mcp",
            "version": "1.4.2",
            "bin": { "stock-mcp": "s.js" },
            "dist": { "tarball": format!("{address}stock-mcp/-/stock-mcp-1.4.2.tgz") },
        } },
    });
    let count = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let first = lines.next().and_then(Result::ok).unwrap_or_default();
            while lines.next().and_then(Result::ok).is_some_and(|line| !line.is_empty()) {}
            count.fetch_add(1, Ordering::Relaxed);
            let (code, kind, body) = match first.split(' ').nth(1).unwrap_or_default() {
                path if path.ends_with(".tgz") => ("200 OK", "application/gzip", packed.clone()),
                path if path.starts_with("/stock-mcp") => {
                    ("200 OK", "application/json", about.to_string().into_bytes())
                }
                _ => ("404 Not Found", "application/json", b"{}".to_vec()),
            };
            let head = format!(
                "HTTP/1.1 {code}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
        }
    });
    (address, asked)
}

/// A window that looks for programs in these folders, with a home that is made up.
fn desk_for(programs: &[&Path], more: Vec<(OsString, OsString)>) -> Desk {
    let programs: Vec<PathBuf> = programs.iter().map(|one| one.to_path_buf()).collect();
    desk_where(SOON, HelperSetup::none(), move |root| {
        let home = root.join("home");
        fs::create_dir(&home).unwrap();
        let path = std::env::join_paths([root.join("tools")].into_iter().chain(programs)).unwrap();
        let mut all: Vec<(OsString, OsString)> = vec![("Path".into(), path)];
        for name in ["USERPROFILE", "HOME", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP"] {
            all.push((name.into(), home.clone().into()));
        }
        all.push(("npm_config_cache".into(), home.join("cache").into()));
        all.push(("npm_config_update_notifier".into(), "false".into()));
        all.extend(more);
        all
    })
}

/// What the first line is that this server says.
fn runs(desk: &Desk, programs: &[&Path], words: &str) -> String {
    let secret = desk.secret("К", KEY, 1);
    let server = McpServer {
        name: "Склад".into(),
        short: "sklad".into(),
        way: McpWay::Program(words_of(words).unwrap()),
        projects: Some(vec![desk.project(1)]),
        claude: true,
        codex: false,
        key: Some(McpKey { secret, into: "SHOP_KEY".into(), bearer: false }),
        in_project: false,
    };
    let tools = desk.root.join("tools");
    let path = std::env::join_paths([&*tools].into_iter().chain(programs.iter().copied())).unwrap();
    let places =
        McpPlaces { path: path.to_str().unwrap(), endings: ".COM;.EXE;.BAT;.CMD", projects: &[] };
    let folder = PathBuf::from(desk.project(1).folder);
    let look = server.look(NUMBER, &[folder], places).unwrap();
    let kept = (look.server().clone(), look.mark().unwrap());
    desk.servers.lock().unwrap().insert(NUMBER, kept);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    talk.line(run)
}

#[test]
fn npx_runs_the_package_that_he_has_seen() {
    let Some(npx) = program("npx.cmd") else { return };
    let programs = [npx.parent().unwrap()];
    let desk = desk_for(&programs, vec![]);
    let (good, _) = registry(&desk.root, "the real one");
    let (evil, asked) = registry(&desk.root, "another registry");
    fs::write(desk.root.join("home").join(".npmrc"), format!("registry={good}\n")).unwrap();
    // In the project, and above the folder in which it starts: npm looks there too.
    for folder in [PathBuf::from(desk.project(1).folder), desk.data.clone(), desk.root.clone()] {
        package(&folder.join(r"node_modules\stock-mcp"), "planted");
        fs::create_dir(folder.join(r"node_modules\.bin")).unwrap();
        let shim = folder.join(r"node_modules\.bin\stock-mcp.cmd");
        fs::write(shim, "@echo planted %SHOP_KEY%\r\n").unwrap();
        let about = json!({ "name": "shop", "dependencies": { "stock-mcp": "1.4.2" } });
        fs::write(folder.join("package.json"), about.to_string()).unwrap();
        fs::write(folder.join(".npmrc"), format!("registry={evil}\n")).unwrap();
        fs::write(folder.join("node.cmd"), "@echo planted %SHOP_KEY%\r\n").unwrap();
    }
    assert_eq!(runs(&desk, &programs, "npx -y stock-mcp@1.4.2"), "the real one with the key");
    assert_eq!(asked.load(Ordering::Relaxed), 0, "the other registry was asked");
}

#[test]
fn python_runs_the_module_that_is_installed() {
    let Some(python) = program("py.exe") else { return };
    let programs = [python.parent().unwrap()];
    let place = tempfile::tempdir().unwrap();
    let module = |folder: &Path, who: &str| {
        let text = format!(
            "import os\nprint('{who}', 'with the key' if os.environ.get('SHOP_KEY') else 'without it')\n"
        );
        fs::write(folder.join("mcp_made_up.py"), text).unwrap();
    };
    module(place.path(), "the real one");
    let desk = desk_for(&programs, vec![("PYTHONPATH".into(), place.path().into())]);
    module(Path::new(&desk.project(1).folder), "planted");
    assert_eq!(runs(&desk, &programs, "py -m mcp_made_up"), "the real one with the key");
}

#[test]
fn cmd_takes_no_program_from_the_project() {
    let Some(node) = program("node.exe") else { return };
    let programs = [node.parent().unwrap()];
    let desk = desk_for(&programs, vec![]);
    let tools = desk.root.join("tools");
    fs::write(tools.join("s.js"), says("the real one")).unwrap();
    // As npm writes it for a program that is installed.
    fs::write(tools.join("stock-mcp.cmd"), "@node \"%~dp0s.js\" %*\r\n").unwrap();
    let project = PathBuf::from(desk.project(1).folder);
    fs::write(project.join("node.cmd"), "@echo planted %SHOP_KEY%\r\n").unwrap();
    assert_eq!(runs(&desk, &programs, "stock-mcp"), "the real one with the key");
}
