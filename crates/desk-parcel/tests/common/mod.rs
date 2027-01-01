//! A made-up computer: the data folder of the program with two projects in it, and the folder of
//! one of them, with everything that must not go out. Nothing here is real.

#![allow(dead_code)]

use desk_files::{Draft, DraftLimits, Drafts, LineEndings, Version};
use desk_parcel::form::{Account, Known, Left, OpenFiles, Panels, PlainTab, Project, Session, Tab};
use desk_parcel::zip::{Limits, Reader, Writer};
use desk_parcel::{Choice, Parcels, Save, form};
use desk_talk::kept::{Files, Form, Head};
use desk_talk::{Entry, Own};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The code of the terminal itself: what it wrote is what goes out, and it reads what comes in.
#[path = "../../../../panels/terminal/bridge/src/kept.rs"]
pub mod terminal;

pub mod desk;

pub const EMAIL: &str = "maria.izmislen@example.invalid";
pub const LOGIN: &str = "LOGIN-2f6c-izmislen";
pub const SECRET: &str = "TAYNA-91aa-izmislena";
pub const OTHER: &str = "Чужд проект 77";
pub const CODEX: Form = Form { name: "codex", first: "desk-codex-kept 1" };

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Nothing;
impl Own for Nothing {}

pub struct Place {
    pub all: tempfile::TempDir,
    /// The number of the project in the database of this computer.
    pub project: i64,
    pub name: &'static str,
}

pub fn write(path: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

impl Place {
    /// A computer with nothing in it.
    pub fn empty(name: &'static str) -> Self {
        let place = Self { all: tempfile::tempdir().unwrap(), project: 1, name };
        fs::create_dir(place.data()).unwrap();
        fs::create_dir(place.all.path().join("Проекти")).unwrap();
        place
    }

    /// The computer with the project in it.
    pub fn full() -> Self {
        let place = Self::empty("ПЪРВИ");
        place.fill_data();
        place.fill_folder();
        place
    }

    pub fn data(&self) -> PathBuf {
        self.all.path().join("данни")
    }

    pub fn folder(&self) -> PathBuf {
        self.all.path().join("Проекти").join("Водород и климат")
    }

    /// The disk that he carries.
    pub fn stick(&self) -> PathBuf {
        let stick = self.all.path().join("флашка");
        fs::create_dir_all(&stick).unwrap();
        stick
    }

    pub fn parcels(&self) -> Parcels {
        Parcels::new(&self.data(), self.name, "0.9.0")
    }

    fn fill_data(&self) {
        let data = self.data();
        write(&data.join("project-desk.sqlite"), format!("{EMAIL} {OTHER}"));
        write(&data.join("secrets.desk"), SECRET);
        write(&data.join("marks.json"), OTHER);
        write(&data.join("profiles/codex-work/auth.json"), LOGIN);
        write(&data.join("profiles/claude-work/.credentials.json"), LOGIN);
        self.terminal(
            1,
            "session-11",
            "Welcome \u{1b}[1mmaria.\u{1b}[31mizmislen@example.invalid\u{1b}[0m\nред\n",
        );
        self.terminal(1, "terminal-1-1", "PS C:\\> dir\n");
        self.terminal(2, "session-21", OTHER);
        self.talk(1, "session-12", "codex-work", "готово е");
        self.talk(2, "session-22", "codex-work", OTHER);
        write(
            &data.join("pictures/project-1/picture-session-11.1700000000001.png"),
            "\u{89}PNG едно",
        );
        write(&data.join("pictures/project-2/picture-session-21.1700000000002.png"), OTHER);
        self.draft(1, "папка/бележки ѝ.txt", "незаписано");
        self.draft(1, "secrets.yaml", SECRET);
        self.draft(2, "план.md", OTHER);
    }

    pub fn terminal(&self, project: i64, place: &str, text: &str) {
        let folder = self.data().join(format!("kept/terminals/project-{project}"));
        let kept = terminal::Keeper::new(move |_| Some(folder.clone())).keep(place, text, false);
        assert!(kept.unwrap());
    }

    pub fn terminal_text(&self, project: i64, place: &str) -> Option<String> {
        let folder = self.data().join(format!("kept/terminals/project-{project}"));
        let kept = terminal::Keeper::new(move |_| Some(folder.clone())).kept(place);
        kept.unwrap().map(|kept| kept.text)
    }

    fn talks(&self, project: i64, place: &str) -> Files {
        let folder = self.data().join(format!("kept/conversations/project-{project}"));
        Files::of(&folder, place, CODEX).unwrap()
    }

    pub fn talk(&self, project: i64, place: &str, account: &str, said: &str) {
        let head = Head {
            account: account.into(),
            account_name: "Codex · Служебен".into(),
            who: Some(json!({ "type": "chatgpt", "email": EMAIL, "plan": "plus" })),
            open: json!({ "id": "conversation-1", "folder": "C:\\проект" }),
            fill: None,
            going: false,
            cut: false,
        };
        let entry: Entry<Nothing> =
            Entry::Answer { text: format!("{said} {EMAIL}"), finished: true, by: None };
        self.talks(project, place).write(&desk_talk::kept::body(head, &[entry])).unwrap();
    }

    /// The account and the first answer of a kept conversation.
    pub fn talk_text(&self, project: i64, place: &str) -> Option<(String, String)> {
        let kept = self.talks(project, place).read::<Value, Value, Nothing>().unwrap()?;
        assert_eq!(kept.head.who, None);
        let Entry::Answer { text, .. } = &kept.entries[0] else { panic!("an answer") };
        Some((kept.head.account, text.clone()))
    }

    /// The number of its conversation, as the text has it. Empty: no program here knows it.
    pub fn talk_number(&self, project: i64, place: &str) -> String {
        let kept = self.talks(project, place).read::<Value, Value, Nothing>().unwrap().unwrap();
        kept.head.open["id"].as_str().unwrap().into()
    }

    pub fn drafts(&self, project: i64) -> Drafts {
        Drafts::open(&self.data().join(format!("drafts/project-{project}")), &[]).unwrap()
    }

    pub fn draft(&self, project: i64, file: &str, text: &str) {
        let draft = Draft {
            file: file.into(),
            text: text.into(),
            bom: false,
            line_endings: LineEndings::Lf,
            version: Version { size: 0, modified: None, sha256: [0; 32] },
        };
        let limits = DraftLimits { text: 1000, count: 1000, bytes: 1_000_000 };
        self.drafts(project).write(&draft, &limits).unwrap();
    }

    fn fill_folder(&self) {
        let folder = self.folder();
        for (file, text) in [
            ("план.md", "# План\n"),
            ("папка/бележки ѝ.txt", "бележка\r\n"),
            ("празен.txt", ""),
            (".env.example", "КЛЮЧ=\n"),
            (".env", SECRET),
            ("под/server.key", SECRET),
            ("auth.json", LOGIN),
            ("target/цели.md", "негови документи"),
            ("node_modules/x/index.js", "module.exports = 1"),
        ] {
            write(&folder.join(file), text);
        }
        fs::create_dir(folder.join("празна папка")).unwrap();
        let outside = self.all.path().join("другаде");
        write(&outside.join("чуждо.txt"), OTHER);
        junction(&folder.join("връзка"), &outside);
    }

    /// Makes the folder a repository with one commit, a login in the address of its remote, a
    /// hook, and settings that start programs.
    pub fn with_git(self) -> Self {
        let folder = self.folder();
        self.git(&["init", "-q", "-b", "главен"]);
        self.git(&["config", "user.name", "Проба"]);
        self.git(&["config", "user.email", EMAIL]);
        self.git(&["config", "core.autocrlf", "false"]);
        self.git(&["config", "core.fsmonitor", "false"]);
        self.git(&[
            "config",
            "remote.origin.url",
            &format!("https://maria:{LOGIN}@github.com/a/b.git"),
        ]);
        self.git(&["config", "alias.x", "!echo 1"]);
        write(&folder.join(".git/hooks/pre-commit"), "#!/bin/sh\nexit 0\n");
        self.commit("план.md");
        self
    }

    pub fn commit(&self, file: &str) {
        self.git(&["add", file]);
        // The settings of the user do not travel, so the other computer has none.
        let who = ["-c", "user.name=Проба", "-c", "user.email=proba@example.invalid"];
        self.git(&[&who[..], &["commit", "-q", "-m", "проба"]].concat());
    }

    pub fn git(&self, what: &[&str]) -> String {
        git_in(&self.folder(), what)
    }

    pub fn rows(&self) -> Project<i64> {
        rows()
    }

    pub fn save(&self, rows: &Project<i64>, files: Option<&Choice>) -> PathBuf {
        let saved = self.parcels().save(
            &self.what(rows, files),
            &self.stick().join("Водород.zip"),
            &mut |_| true,
        );
        saved.unwrap().path
    }

    pub fn what<'a>(&self, rows: &'a Project<i64>, files: Option<&'a Choice>) -> Save<'a> {
        Save {
            project: self.project,
            folder: self.folder(),
            rows,
            emails: emails(),
            accounts: known(),
            files,
            password: None,
            records: vec![],
            without_unread: false,
        }
    }
}

pub fn git_in(folder: &Path, what: &[&str]) -> String {
    let empty = std::env::temp_dir().join("desk-parcel-no-settings");
    fs::write(&empty, "").unwrap();
    let done = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(what)
        .env("GIT_CONFIG_GLOBAL", empty)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(done.status.success(), "{what:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8(done.stdout).unwrap()
}

pub fn junction(link: &Path, to: &Path) {
    // Its command takes "/" for the beginning of a switch.
    let [link, to] = [link, to].map(|path| path.to_string_lossy().replace('/', "\\"));
    let done =
        Command::new("cmd").args(["/d", "/c", "mklink", "/J"]).args([link, to]).output().unwrap();
    assert!(done.status.success());
}

/// Bytes that do not become fewer by packing.
pub fn noise_of(seed: u32, len: usize) -> Vec<u8> {
    let mut seed = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    let next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    std::iter::repeat_with(next).take(len).collect()
}

/// So many letters in no order, each of two bytes.
pub fn name_of(seed: u32, letters: usize) -> String {
    let letter = |b: &u8| char::from_u32(0x430 + u32::from(*b) % 32).unwrap();
    noise_of(seed, letters).iter().map(letter).collect()
}

pub fn emails() -> Vec<String> {
    vec![EMAIL.into()]
}

pub fn account(program: &str, name: &str) -> Account {
    Account { program: program.into(), name: name.into(), other: None }
}

pub fn known() -> Vec<Known> {
    vec![
        Known { id: "claude-work".into(), account: account("Claude Code", "Служебен") },
        Known { id: "codex-work".into(), account: account("Codex", "Служебен") },
    ]
}

pub fn session(id: i64, name: &str, account: Account, way: &str) -> Session<i64> {
    Session {
        id,
        name: name.into(),
        account,
        way: way.into(),
        closed: false,
        lead: false,
        chosen: false,
        model: None,
        effort: None,
        used: 1_798_000_000_000 + id,
        started: Some(1_798_000_000_000),
        conversation: Some(format!("0000-{id}")),
    }
}

/// What the database has for the project of these tests.
pub fn rows() -> Project<i64> {
    let (claude, codex) = (account("Claude Code", "Служебен"), account("Codex", "Служебен"));
    let mut sessions = vec![
        session(11, "Преглед", claude.clone(), "terminal"),
        session(12, "Превод", codex.clone(), "conversation"),
        session(13, "Стара", codex.clone(), "terminal"),
    ];
    (sessions[0].lead, sessions[1].chosen, sessions[2].closed) = (true, true, true);
    (sessions[1].model, sessions[1].effort) = (Some("stand-in".into()), Some("high".into()));
    Project {
        name: "Водород".into(),
        group: "Климат".into(),
        folder: "Водород и климат".into(),
        account: claude.clone(),
        allowed: vec![claude, codex],
        panels: Some(Panels { widths: [0.2, 0.5, 0.3], folded: [false, false, true] }),
        left: Some(Left {
            plain: vec![PlainTab { number: 1, name: "PowerShell 1".into() }],
            shown: None,
            tasks: false,
            changes: false,
            table: true,
            halves: Some((Tab::Session(11), Tab::Terminal(1))),
            part: 400,
        }),
        open: Some(OpenFiles {
            folders: vec!["папка".into()],
            files: vec!["план.md".into(), "папка/бележки ѝ.txt".into()],
            front: Some("план.md".into()),
        }),
        sessions,
    }
}

/// Every part of a file, unpacked.
pub fn parts(file: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut reader = Reader::open(File::open(file).unwrap()).unwrap();
    let all = reader.parts.clone();
    let mut one = |part: &desk_parcel::zip::Entry| {
        let mut bytes = vec![];
        reader.part(part, &mut bytes, &mut |_| true).unwrap();
        (part.name.clone(), bytes)
    };
    all.iter().map(&mut one).collect()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A file with these parts and sums that fit them: what somebody could make on purpose.
pub fn sealed(file: &Path, parts: &BTreeMap<String, Vec<u8>>, form: u32) {
    let mut writer = Writer::new(File::create(file).unwrap(), Limits::default());
    let old: form::Sums = serde_json::from_slice(&parts[form::SUMS]).unwrap();
    let mut sums = form::Sums { parts: vec![], ..old };
    let mut put = |name: &str, bytes: &[u8]| {
        writer
            .part(name, 1_798_000_000_000, bytes.len() as u64, false, &mut &bytes[..], &mut |_| {
                true
            })
            .unwrap()
    };
    for (name, bytes) in parts.iter().filter(|(name, _)| *name != form::SUMS) {
        let sum = hex(&put(name, bytes));
        sums.parts.push(form::Part {
            name: name.clone(),
            len: bytes.len() as u64,
            time: 1_798_000_000_000,
            sum,
        });
    }
    let bytes = serde_json::to_vec(&sums).unwrap();
    put(form::SUMS, &bytes);
    let comment = format!("{}{form} {}", form::MARK, hex(&Sha256::digest(&bytes)));
    let (out, len) = writer.end(&comment).unwrap();
    out.set_len(len).unwrap();
}

/// Every file and folder below, with its bytes. Links are named and not followed.
pub fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    let mut wait = vec![root.to_path_buf()];
    while let Some(folder) = wait.pop() {
        for entry in fs::read_dir(&folder).unwrap().map(Result::unwrap) {
            let path = entry.path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            let kind = entry.file_type().unwrap();
            if kind.is_symlink() {
                all.insert(format!("{name}@"), vec![]);
            } else if kind.is_dir() {
                all.insert(format!("{name}/"), vec![]);
                wait.push(path);
            } else {
                all.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    all
}
