//! A project comes in: to a computer that has nothing, and to one that has it.

mod common;

use common::desk::*;
use common::*;
use desk_parcel::form::{self, Account, Known, Project};
use desk_parcel::{
    Choice, Disk, Files, Here, InCommon, Refused, Resumed, Room, Rows, Since, Take, What,
};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, UNIX_EPOCH};

/// A text of a terminal on the computer to which it went.
fn went(text: &str) -> String {
    format!("{text}\n──── Тук текстът мина на друг компютър ────")
}

#[test]
fn a_computer_that_has_nothing_gets_the_whole_project() {
    let first = Desk::first();
    let old = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let plan = File::options().write(true).open(first.folder().join("план.md")).unwrap();
    plan.set_modified(old).unwrap();
    drop(plan);
    let file = first.save();
    let mut second = Desk::second();
    let all = second.compare(&file);
    assert!(all.iter().all(|d| d.since == Since::NewerThere && d.take == Some(Take::There)));
    let brought = second.bring(&second.place.parcels(), &file, &all).unwrap();
    assert_eq!((brought.project, brought.files, brought.sessions), (5, 5, 3));
    assert_eq!((brought.replaced, brought.stayed), (None, vec![]));

    // The files, and when they were changed.
    let files = |desk: &Desk| {
        let mut all = snapshot(&desk.folder());
        all.retain(|name, _| !name.starts_with(".git/"));
        all
    };
    let mut wanted = files(&first);
    let out = [".env", "auth.json", "под/", "под/server.key"];
    wanted.retain(|name, _| !out.contains(&name.as_str()) && !name.starts_with("node_modules"));
    assert_eq!(files(&second), wanted);
    let time = fs::metadata(second.folder().join("план.md")).unwrap().modified().unwrap();
    assert_eq!(time, old);

    // Git takes the history for its own, and nothing starts by itself.
    second.place.git(&["fsck", "--strict"]);
    let log = |desk: &Desk| desk.place.git(&["log", "--format=%H %s"]);
    assert_eq!(log(&second), log(&first));
    assert!(!second.folder().join(".git/hooks/pre-commit").exists());
    const HIDDEN: u32 = 2;
    let git = fs::metadata(second.folder().join(".git")).unwrap();
    assert_eq!(git.file_attributes() & HIDDEN, HIDDEN, "as Git itself makes it");
    let config = second.text(".git/config").unwrap();
    assert!(!config.contains("alias") && !config.contains(LOGIN), "{config}");
    assert!(config.contains("https://github.com/a/b.git"), "{config}");

    // The programs read their texts, with the account of this computer.
    let place = &second.place;
    assert!(place.terminal_text(5, &second.at("Преглед")).unwrap().contains("[имейл]"));
    assert_eq!(place.terminal_text(5, "terminal-5-1").unwrap(), went("PS C:\\> dir\n"));
    let (account, said) = place.talk_text(5, &second.at("Превод")).unwrap();
    assert_eq!((account.as_str(), said.as_str()), ("codex-work", "готово е [имейл]"));
    let picture = format!("pictures/project-5/picture-{}.1700000000001.png", second.at("Преглед"));
    assert_eq!(fs::read_to_string(place.data().join(picture)).unwrap(), "\u{89}PNG едно");
    assert_eq!(place.drafts(5).list().unwrap().drafts.len(), 1);

    // The rows are the same but for the numbers.
    let (there, here) = (first.rows().clone(), second.rows().clone());
    let ids: BTreeMap<_, _> =
        there.sessions.iter().zip(&here.sessions).map(|(a, b)| (a.id, b.id)).collect();
    let mut wanted = there.renamed(|id| ids.get(id).copied()).unwrap();
    for session in &mut wanted.sessions {
        // Its conversation is on the other computer.
        (session.conversation, session.started) = (None, None);
    }
    assert_eq!(here, wanted);
    second.clean();
}

/// One that was made before there was a page „Маса“.
#[test]
fn a_file_that_does_not_know_the_page_of_the_table_opens() {
    let (first, mut second) = (Desk::first(), Desk::second());
    let file = first.save();
    let mut all = parts(&file);
    let mut about: serde_json::Value = serde_json::from_slice(&all[form::ABOUT]).unwrap();
    let left = about["project"]["left"].as_object_mut().unwrap();
    assert_eq!(left.remove("table"), Some(true.into()));
    all.insert(form::ABOUT.into(), serde_json::to_vec(&about).unwrap());
    let older = file.with_file_name("по-стар.zip");
    sealed(&older, &all, 1);
    second.take(&older, |_| {}).unwrap();
    assert!(!second.rows().left.as_ref().unwrap().table);
    second.clean();

    let mut third = Desk::second();
    third.take(&file, |_| {}).unwrap();
    assert!(third.rows().left.as_ref().unwrap().table, "from a new one it stands in front");
}

#[test]
fn on_the_same_computer_a_session_finds_its_conversation_again() {
    let mut desk = Desk::first();
    let file = desk.save();
    // He removed the project, with its folder and its texts.
    desk.table.projects.clear();
    fs::remove_dir_all(desk.folder()).unwrap();
    fs::remove_dir_all(desk.place.data().join("kept")).unwrap();
    desk.take(&file, |_| {}).unwrap();
    desk.place.project = 3;
    let numbers: Vec<_> = desk.rows().sessions.iter().map(|s| s.conversation.clone()).collect();
    assert_eq!(numbers, ["0000-11", "0000-12", "0000-13"].map(|n| Some(n.to_string())));
    assert!(desk.rows().sessions.iter().all(|s| s.started.is_some()));
    let codex = format!("codex-{}.kept", desk.at("Превод"));
    let kept = desk.place.data().join("kept/conversations/project-3").join(codex);
    let text = fs::read_to_string(kept).unwrap();
    assert!(text.contains("\"conversation-1\""), "{text}");
}

/// The program keeps a conversation in the folder of its account, and knows its number only there.
#[test]
fn a_conversation_goes_on_only_with_its_own_account() {
    let mut desk = Desk::first();
    let third = desk.rows().sessions[2].name.clone();
    desk.session(&third).conversation = None;
    let file = desk.save();
    let parcels = desk.place.parcels();
    let parcel = parcels.check(&file, &mut go).unwrap();
    let other = account("Codex", "Друг");
    let mut accounts = known();
    accounts.push(Known { id: "codex-9".into(), account: other.clone() });

    // After the file was made one session went on with another account, and one began. The same
    // when no account of Codex is known here any more.
    let mut no_codex = known();
    no_codex.retain(|k| k.account.program != "Codex");
    for accounts in [accounts.clone(), no_codex] {
        for (name, number) in
            [("Преглед", None), ("Превод", Some("0000-99")), (&third, Some("0000-98"))]
        {
            let session = desk.session(name);
            session.name = format!("{name} 2");
            session.conversation = number.map(String::from);
        }
        desk.session("Превод 2").account = other.clone();
        let here = Here { accounts, ..desk.here() };
        let mut all = parcels.compare(&parcel, &here, &mut go).unwrap();
        all.iter_mut().for_each(|d| d.take = Some(Take::There));
        let mut table = desk.table.clone();
        parcels.bring(&parcel, &here, &all, &[], &mut table, &mut go).unwrap();
        desk.table = table;
        assert_eq!(desk.session("Преглед").conversation.as_deref(), Some("0000-11"));
        let session = desk.session("Превод");
        assert_eq!((&session.account, session.conversation.as_deref()), (&other, Some("0000-99")));
        // The file knows of none, which is no reason to forget the one that is here.
        assert_eq!(desk.session(&third).conversation.as_deref(), Some("0000-98"));
    }

    // He removed the project, and gave its account another name.
    desk.table.projects.clear();
    accounts.retain(|k| k.id != "codex-work");
    let here = Here { accounts, ..desk.here() };
    let all = parcels.compare(&parcel, &here, &mut go).unwrap();
    let chosen = [(account("Codex", "Служебен"), Some("codex-work".into()))];
    let mut table = desk.table.clone();
    parcels.bring(&parcel, &here, &all, &chosen, &mut table, &mut go).unwrap();
    desk.table = table;
    desk.place.project = 3;
    assert_eq!(desk.session("Преглед").conversation.as_deref(), Some("0000-11"));
    let session = desk.session("Превод");
    assert_eq!((&session.conversation, session.started), (&None, None));
}

/// Whoever opens the text asks the program for the number in it.
#[test]
fn the_number_in_a_text_is_one_that_can_be_known_here() {
    let number = |desk: &Desk, name: &str| {
        let project = desk.place.project;
        desk.place.talk_number(project, &desk.at(name))
    };
    // From another computer to one that has nothing.
    let (mut first, second) = Desk::two();
    assert_eq!(number(&second, "Превод"), "");
    // To the session that is here, with a conversation of its own and without one.
    second.place.talk(5, &second.at("Превод"), "codex-work", "продължен там");
    first.take(&second.save(), |_| {}).unwrap();
    assert_eq!(number(&first, "Превод"), "0000-12");
    second.place.talk(5, &second.at("Превод"), "codex-work", "и още");
    first.session("Превод").conversation = None;
    first.take(&second.save(), |_| {}).unwrap();
    assert_eq!(number(&first, "Превод"), "");

    // On the same computer, beside the one that is here: it has the conversation.
    let mut desk = Desk::first();
    let file = desk.save();
    desk.place.talk(1, "session-12", "codex-work", "след това");
    desk.take(&file, of("Превод", Take::Both)).unwrap();
    let new = desk.rows().sessions.iter().find(|s| s.name.starts_with("Превод (")).unwrap();
    assert_eq!((&new.conversation, new.started), (&None, None));
    assert_eq!(number(&desk, &new.name.clone()), "");
    assert_eq!(number(&desk, "Превод"), "conversation-1");

    // It went on with another account here, or has another one from now on.
    let other = account("Codex", "Друг");
    let mut accounts = known();
    accounts.push(Known { id: "codex-9".into(), account: other.clone() });
    let (id, parcels) = (desk.at("Превод"), desk.place.parcels());
    let parcel = parcels.check(&file, &mut go).unwrap();
    desk.session("Превод").account = other;
    for (own, wanted) in [(Some("0000-99"), "0000-99"), (None, "")] {
        desk.session("Превод").conversation = own.map(String::from);
        desk.place.talk(1, &id, "codex-9", wanted);
        let here = Here { accounts: accounts.clone(), ..desk.here() };
        let mut all = parcels.compare(&parcel, &here, &mut go).unwrap();
        all.iter_mut().for_each(of("Превод", Take::There));
        all.iter_mut().filter(|d| d.take.is_none()).for_each(|d| d.take = Some(Take::Here));
        let mut table = desk.table.clone();
        parcels.bring(&parcel, &here, &all, &[], &mut table, &mut go).unwrap();
        desk.table = table;
        assert_eq!(number(&desk, "Превод"), wanted);
    }
    desk.table.projects.clear();
    accounts.retain(|k| k.id != "codex-work");
    let here = Here { accounts, ..desk.here() };
    let all = parcels.compare(&parcel, &here, &mut go).unwrap();
    let chosen = [(account("Codex", "Служебен"), Some("codex-work".into()))];
    let mut table = desk.table.clone();
    parcels.bring(&parcel, &here, &all, &chosen, &mut table, &mut go).unwrap();
    desk.table = table;
    desk.place.project = 3;
    assert_eq!(number(&desk, "Превод"), "");
}

/// The conversations go on only there, and he is told so before he takes it.
#[test]
fn it_is_known_whether_the_file_was_made_on_this_computer() {
    let (first, second) = (Desk::first(), Desk::second());
    let file = first.save();
    let before = second.all();
    let parcel = second.place.parcels().check(&file, &mut go).unwrap();
    assert!(!second.place.parcels().made_here(&parcel));
    assert!(first.place.parcels().made_here(&parcel));
    assert_eq!(second.all(), before);
    assert!(!second.place.data().join("carried").exists());
}

#[test]
fn the_same_file_again_has_no_differences() {
    let (first, mut second) = Desk::two();
    let file = first.save();
    assert_eq!(told(&second.compare(&file)), []);
    let before = (second.all(), second.table.clone());
    second.take(&file, |_| {}).unwrap();
    assert!((second.all(), second.table.clone()) == before);
    // And back on the first one, from the second.
    assert_eq!(told(&first.compare(&second.save())), []);
}

#[test]
fn it_is_told_what_is_newer_here_and_what_there() {
    let (mut first, mut second) = Desk::two();
    second.put("план.md", "оттам");
    second.put("нов там.md", "нов");
    second.put("и двете.md", "там");
    fs::remove_file(second.folder().join("празен.txt")).unwrap();
    fs::remove_file(second.folder().join("target/цели.md")).unwrap();
    let session = second.session("Превод");
    (session.name, session.conversation) = ("Превод 2".into(), Some("0000-там".into()));
    second.place.terminal(5, &second.at("Преглед"), "продължен там\n");
    first.put(".env.example", "оттук");
    first.put("нов тук.md", "нов");
    first.put("и двете.md", "тук");
    first.put("target/цели.md", "и пак променен");
    first.session("Стара").closed = false;

    let all = first.compare(&second.save());
    assert_eq!(
        told(&all),
        [
            (".env.example", Since::NewerHere),
            ("target/цели.md", Since::NewerHere),
            ("и двете.md", Since::Both),
            ("нов там.md", Since::NewerThere),
            ("нов тук.md", Since::NewerHere),
            ("план.md", Since::NewerThere),
            ("празен.txt", Since::GoneThere),
            ("Превод 2", Since::NewerThere),
            ("Преглед", Since::NewerThere),
            ("Стара", Since::NewerHere),
        ]
    );
    let chosen: Vec<_> = all.iter().map(|d| d.take).collect();
    let (h, t) = (Some(Take::Here), Some(Take::There));
    assert_eq!(chosen, [h, h, None, t, h, t, h, t, t, h]);
    let both = all.iter().find(|d| d.name == "и двете.md").unwrap();
    assert!(both.here.is_some() && both.there.is_some());
    assert_eq!(both.ways(), [Take::Here, Take::There, Take::Both]);

    let refused = first.bring(&first.place.parcels(), &second.save(), &all);
    assert!(matches!(refused, Err(Refused::NotChosen(1))), "{refused:?}");

    let brought = first.take(&second.save(), of("и двете.md", Take::There)).unwrap();
    assert_eq!((brought.files, brought.sessions), (3, 2));
    for (file, text) in [
        ("план.md", Some("оттам")),
        ("нов там.md", Some("нов")),
        ("и двете.md", Some("там")),
        (".env.example", Some("оттук")),
        ("нов тук.md", Some("нов")),
        ("празен.txt", Some("")),
        ("target/цели.md", Some("и пак променен")),
    ] {
        assert_eq!(first.text(file).as_deref(), text, "{file}");
    }
    let session = first.session("Превод 2").clone();
    assert_eq!(session.id, 12);
    assert_eq!(session.conversation.as_deref(), Some("0000-12"), "its own here stays");
    assert_eq!(first.place.terminal_text(1, "session-11").unwrap(), went("продължен там\n"));

    // What was replaced is in the file with it, as it was.
    let replaced = first.replaced();
    assert_eq!(replaced["files/план.md"], "# План\n".as_bytes());
    assert_eq!(replaced["files/и двете.md"], "тук".as_bytes());
    assert!(!replaced.contains_key("files/.env.example"));
    // The texts of its sessions have one of their own.
    let replaced = first.replaced_texts();
    let said = String::from_utf8(replaced["ПРОЧЕТИ.txt"].clone()).unwrap();
    assert!(said.contains("Преглед"), "{said}");
    let text = replaced.iter().find(|(name, _)| name.starts_with("kept/terminals/")).unwrap();
    assert!(String::from_utf8_lossy(text.1).contains("Welcome"));
    first.clean();

    // From now on both know the same: what stayed here is newer for the other one.
    let next = second.compare(&first.save());
    assert_eq!(
        told(&next),
        [
            (".env.example", Since::NewerThere),
            ("target/цели.md", Since::NewerThere),
            ("нов тук.md", Since::NewerThere),
            // He kept it here, so for the other computer it comes back.
            ("празен.txt", Since::NewerThere),
            ("Стара", Since::NewerThere),
        ]
    );
}

#[test]
fn the_texts_of_a_codex_session_go_on_with_the_number_that_is_here() {
    let (mut first, second) = Desk::two();
    second.place.talk(5, &second.at("Превод"), "codex-work", "още нещо");
    first.take(&second.save(), |_| {}).unwrap();
    let kept = first.place.data().join("kept/conversations/project-1/codex-session-12.kept");
    let text = fs::read_to_string(kept).unwrap();
    assert!(text.contains("още нещо") && text.contains("\"id\":\"0000-12\""), "{text}");
    let folder = serde_json::to_string(&first.folder().to_string_lossy()).unwrap();
    assert!(text.contains(&folder), "{text}");
}

#[test]
fn both_stay_when_he_wants_both() {
    let (mut first, second) = Desk::two();
    first.put("папка/бележки ѝ.txt", "тук");
    second.put("папка/бележки ѝ.txt", "там");
    first.place.terminal(1, "session-11", "тук\n");
    second.place.terminal(5, &second.at("Преглед"), "там\n");
    let file = second.save();
    let brought = first
        .take(&file, |d| {
            assert_eq!(d.since, Since::Both);
            d.take = Some(Take::Both);
        })
        .unwrap();
    assert_eq!((brought.files, brought.sessions, brought.replaced), (1, 1, None));
    assert_eq!(first.text("папка/бележки ѝ.txt").unwrap(), "тук");
    let folder = snapshot(&first.folder().join("папка"));
    let (name, text) = folder.iter().find(|(name, _)| name.contains('(')).unwrap();
    assert_eq!(text, "там".as_bytes());
    assert!(name.starts_with("бележки ѝ (от ВТОРИ, ") && name.ends_with(").txt"), "{name}");

    let names: Vec<_> = first.rows().sessions.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names.len(), 4);
    assert!(names[3].starts_with("Преглед (от ВТОРИ, "), "{}", names[3]);
    let new = &first.rows().sessions[3];
    assert!(!new.lead && !new.chosen && new.conversation.is_none());
    let new = format!("session-{}", new.id);
    assert_eq!(first.place.terminal_text(1, "session-11").unwrap(), "тук\n");
    assert_eq!(first.place.terminal_text(1, &new).unwrap(), went("там\n"));
}

#[test]
fn without_a_common_file_each_difference_is_asked() {
    let first = Desk::first();
    let mut second = Desk::second();
    // The folder came in another way, and the project is not in the list.
    second.put("план.md", "друг");
    second.put("ПРАЗЕН.txt", "");
    second.put("само тук.md", "мой");
    let file = first.save_with(Some(&Choice::default()));
    let all = second.compare(&file);
    let files: Vec<_> = all.iter().filter(|d| is_file(d)).collect();
    let since = |name: &str| files.iter().find(|d| d.name == name).map(|d| d.since);
    assert_eq!(since("план.md"), Some(Since::Both));
    assert_eq!(since("само тук.md"), Some(Since::NewerHere));
    assert_eq!(since("празен.txt"), None, "Windows takes the two names for one");
    assert_eq!(since("target/цели.md"), Some(Since::NewerThere));
    second.take(&file, of("план.md", Take::Here)).unwrap();
    assert_eq!(second.text("план.md").unwrap(), "друг");
    assert_eq!(second.text("само тук.md").unwrap(), "мой");
    assert_eq!(second.rows().sessions.len(), 3);
}

#[test]
fn what_is_gone_there_goes_here_only_when_he_says_so() {
    let (mut first, second) = Desk::two();
    fs::remove_file(second.folder().join("target/цели.md")).unwrap();
    assert_eq!(told(&second.compare(&first.save())), [("target/цели.md", Since::GoneHere)]);
    let brought = first.take(&second.save(), of("target/цели.md", Take::There)).unwrap();
    assert_eq!((brought.files, brought.removed), (0, 1), "it is told, and not as one that came");
    assert_eq!(first.text("target/цели.md"), None);
    assert_eq!(first.replaced()["files/target/цели.md"], "негови документи".as_bytes());
    assert_eq!(told(&second.compare(&first.save())), []);
}

#[test]
fn a_history_comes_whole_and_starts_nothing() {
    let (mut first, second) = Desk::two();
    second.put("план.md", "оттам");
    second.place.commit("план.md");
    let log = second.place.git(&["rev-parse", "HEAD"]);
    // What somebody could put in the file on purpose.
    let file = second.save();
    let mut all = parts(&file);
    let config = all.get_mut("git/.git/config").unwrap();
    config
        .extend(b"[core]\n\tfsmonitor = calc.exe\n\thooksPath = C:/x\n[include]\n\tpath = C:/x\n");
    let bad = first.place.stick().join("лош.zip");
    sealed(&bad, &all, 1);

    let brought = first.take(&bad, |d| assert_eq!(d.since, Since::NewerThere)).unwrap();
    assert_eq!(brought.stayed, Vec::<String>::new());
    assert_eq!(first.place.git(&["rev-parse", "HEAD"]), log);
    assert_eq!(first.place.git(&["status", "--porcelain", "--untracked-files=no"]), "");
    first.place.git(&["fsck", "--strict"]);
    let config = first.text(".git/config").unwrap();
    assert!(!config.contains("calc") && !config.contains("C:/x"), "{config}");
    // His own are as they were, the login in the address too.
    assert!(config.contains("!echo 1") && config.contains(LOGIN), "{config}");
    assert_eq!(first.text(".git/hooks/pre-commit").unwrap(), "#!/bin/sh\nexit 0\n");
    assert!(first.replaced().keys().any(|name| name.starts_with("git/.git/objects/")));
    first.clean();
}

/// Else he is told that nothing changed here.
#[test]
fn a_history_and_an_unsaved_text_are_counted_too() {
    let (mut first, second) = Desk::two();
    second.put("план.md", "оттам");
    second.place.commit("план.md");
    second.place.draft(5, "друг.md", "оттам");
    let brought = first.take(&second.save(), |_| ()).unwrap();
    assert_eq!((brought.files, brought.histories, brought.drafts, brought.removed), (1, 1, 1, 0));
    let again = first.take(&second.save(), |_| ()).unwrap();
    assert_eq!((again.files, again.histories, again.drafts, again.removed), (0, 0, 0, 0));
}

#[test]
fn a_hook_in_the_file_is_refused_like_a_way_out() {
    let first = Desk::first();
    let mut all = parts(&first.save());
    all.insert("git/.git/hooks/post-checkout".into(), b"calc".to_vec());
    let bad = first.place.stick().join("лош.zip");
    sealed(&bad, &all, 1);
    let refused = first.place.parcels().check(&bad, &mut go);
    assert!(matches!(refused, Err(Refused::Outside(_))), "{refused:?}");
}

#[test]
fn a_history_changed_in_both_is_taken_whole_or_not() {
    let (mut first, second) = Desk::two();
    for (desk, text) in [(&first, "тук"), (&second, "там")] {
        desk.put("план.md", text);
        desk.place.commit("план.md");
    }
    let file = second.save();
    let all = first.compare(&file);
    let git = all.iter().find(|d| matches!(d.what, What::Git(_))).unwrap();
    assert_eq!(
        (git.since, git.take, git.ways()),
        (Since::Both, None, vec![Take::Here, Take::There])
    );
    let mine = first.place.git(&["rev-parse", "HEAD"]);
    first.take(&file, |d| d.take = Some(Take::Here)).unwrap();
    assert_eq!(first.place.git(&["rev-parse", "HEAD"]), mine);
    assert_eq!(first.text("план.md").unwrap(), "тук");
}

#[test]
fn what_changes_after_he_chose_stays_and_is_asked_again() {
    let (mut first, mut second) = Desk::two();
    second.put("план.md", "оттам");
    second.put("нов.md", "оттам");
    second.put("друг.md", "оттам");
    second.place.draft(5, "чернова.md", "оттам");
    second.place.draft(5, "папка/бележки ѝ.txt", "оттам");
    second.session("Стара").name = "Стара оттам".into();
    let file = second.save();
    let all = first.compare(&file);
    first.put("план.md", "промених го");
    first.put("нов.md", "и този");
    first.place.draft(1, "чернова.md", "тук");
    first.place.draft(1, "папка/бележки ѝ.txt", "тук");
    first.session("Стара").name = "Стара тук".into();
    let drafts = snapshot(&first.place.data().join("drafts/project-1"));
    let brought = first.bring(&first.place.parcels(), &file, &all).unwrap();
    assert_eq!((brought.files, brought.sessions), (1, 0));
    let stayed = ["Стара оттам", "нов.md", "папка/бележки ѝ.txt", "план.md", "чернова.md"];
    assert_eq!(brought.stayed, stayed);
    assert_eq!(snapshot(&first.place.data().join("drafts/project-1")), drafts);
    first.session("Стара тук");
    assert_eq!(first.text("план.md").unwrap(), "промених го");
    assert_eq!(first.text("нов.md").unwrap(), "и този");
    first.clean();
    let all = first.compare(&file);
    let both = |name| (name, Since::Both);
    let wanted =
        ["нов.md", "план.md", "Стара оттам", "папка/бележки ѝ.txt", "чернова.md"].map(both);
    assert_eq!(told(&all), wanted);
}

#[test]
fn a_very_long_path_goes_out_and_comes_in() {
    let (first, mut second) = (Desk::first(), Desk::second());
    let folder = [&*"дълго име на папка ".repeat(3).replace(' ', "-"); 6].join("/");
    let long = format!("{folder}/и файл.txt");
    first.put(&long, "далече");
    let file = first.save();
    second.take(&file, |_| {}).unwrap();
    assert_eq!(second.text(&long).unwrap(), "далече");
    first.put(&long, "по-ново");
    assert_eq!(second.take(&first.save(), |_| {}).unwrap().stayed, Vec::<String>::new());
    assert_eq!(second.text(&long).unwrap(), "по-ново");
}

#[test]
fn a_file_that_another_program_holds_stays_and_is_named() {
    let (mut first, second) = Desk::two();
    second.put("план.md", "оттам");
    second.put("папка/бележки ѝ.txt", "оттам");
    let file = second.save();
    let all = first.compare(&file);
    const FOR_READING: u32 = 1;
    let held = File::options()
        .read(true)
        .share_mode(FOR_READING)
        .open(first.folder().join("план.md"))
        .unwrap();
    let brought = first.bring(&first.place.parcels(), &file, &all).unwrap();
    drop(held);
    assert_eq!((brought.files, brought.stayed), (1, vec!["план.md".into()]));
    assert_eq!(first.text("план.md").unwrap(), "# План\n");
    assert_eq!(first.text("папка/бележки ѝ.txt").unwrap(), "оттам");
    first.clean();
    assert_eq!(told(&first.compare(&file)), [("план.md", Since::NewerThere)]);
}

#[test]
fn nothing_is_written_behind_a_link() {
    let (first, mut second) = Desk::two();
    let outside = second.place.all.path().join("другаде");
    write(&outside.join("бележки ѝ.txt"), "чуждо");
    fs::remove_dir_all(second.folder().join("папка")).unwrap();
    junction(&second.folder().join("папка"), &outside);
    first.put("папка/бележки ѝ.txt", "ново");
    first.put("папка/под/друг.txt", "ново");
    let before = snapshot(&outside);
    let brought = second.take(&first.save(), |_| {}).unwrap();
    assert_eq!(brought.stayed, ["папка/бележки ѝ.txt", "папка/под/друг.txt"]);
    assert_eq!(snapshot(&outside), before);
}

#[test]
fn a_file_where_there_is_a_folder_here_stays_out_and_is_named() {
    let (first, mut second) = Desk::two();
    first.put("нещо", "файл");
    first.put("друго/файл.txt", "файл");
    second.put("нещо/файл.txt", "папка");
    second.put("друго", "файл тук");
    let brought = second.take(&first.save(), |_| {}).unwrap();
    assert_eq!(brought.stayed, ["друго/файл.txt", "нещо"]);
    assert_eq!(second.text("нещо/файл.txt").unwrap(), "папка");
    assert_eq!(second.text("друго").unwrap(), "файл тук");
    second.clean();
}

/// A disk with little room, one that fails after so many bytes, and a sudden end.
#[derive(Clone, Default)]
struct Bad {
    free: Option<fn(&Path) -> u64>,
    fails_after: Option<u64>,
    ends_at: Option<u32>,
    /// Refuses once, and then works again.
    refuses_at: Option<u32>,
    written: Rc<Cell<u64>>,
    asked: Rc<Cell<u32>>,
}

impl Bad {
    fn asked(&self) -> io::Result<()> {
        self.asked.set(self.asked.get() + 1);
        if self.ends_at == Some(self.asked.get()) {
            panic!("a sudden end");
        }
        match self.refuses_at == Some(self.asked.get()) {
            true => Err(ErrorKind::PermissionDenied.into()),
            false => Ok(()),
        }
    }
}

impl Disk for Bad {
    fn room(&self, folder: &Path) -> io::Result<Room> {
        let free = self.free.map_or(u64::MAX, |free| free(folder));
        let data = folder.to_string_lossy().contains("данни");
        Ok(Room { free, most: None, volume: if data { "D:\\" } else { "C:\\" }.into() })
    }
    fn takes(&self, bytes: u64) -> io::Result<()> {
        self.asked()?;
        self.written.set(self.written.get() + bytes);
        match self.fails_after {
            Some(after) if self.written.get() > after => Err(ErrorKind::StorageFull.into()),
            _ => Ok(()),
        }
    }
    fn moves(&self, _: &Path) -> io::Result<()> {
        self.asked()
    }
}

/// Two computers with something of each kind to bring, and the file with it.
fn with_all_kinds() -> (Desk, PathBuf) {
    let (first, mut second) = Desk::two();
    second.put("план.md", "оттам");
    second.put("нова/нов.md", "оттам");
    fs::remove_file(second.folder().join("target/цели.md")).unwrap();
    second.place.commit("план.md");
    second.place.terminal(5, &second.at("Преглед"), "оттам\n");
    let picture = format!("pictures/project-5/picture-{}.1700000000009.png", second.at("Преглед"));
    write(&second.place.data().join(picture), "нова картинка");
    second.place.draft(5, "друг.md", "оттам");
    let mut new = session(50, "Нова", account("Codex", "Служебен"), "terminal");
    new.conversation = None;
    let rows = &mut second.table.projects.get_mut(&5).unwrap().1;
    rows.sessions.push(new);
    second.place.terminal(5, "session-50", "нова\n");
    let file = second.save();
    let own = first.place.stick().join("оттам.zip");
    fs::copy(&file, &own).unwrap();
    (first, own)
}

fn everything(d: &mut desk_parcel::Difference) {
    d.take = Some(Take::There);
}

#[test]
fn too_little_room_on_either_disk_is_told_before_anything_changes() {
    let (mut desk, file) = with_all_kinds();
    let before = (desk.all(), snapshot(&desk.place.data()));
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(everything);
    let data: fn(&Path) -> u64 =
        |f| if f.to_string_lossy().contains("данни") { 900 } else { !0 };
    let own: fn(&Path) -> u64 =
        |f| if f.to_string_lossy().contains("данни") { !0 } else { 900 };
    for free in [data, own] {
        let bad = Bad { free: Some(free), ..Bad::default() };
        let refused = desk.bring(&desk.place.parcels().on(Box::new(bad.clone())), &file, &all);
        assert!(matches!(refused, Err(Refused::NoRoom { free: 900, .. })), "{refused:?}");
        assert_eq!(bad.asked.get(), 0, "not one byte");
        assert!((desk.all(), snapshot(&desk.place.data())) == before);
    }
}

/// What is replaced is kept before anything changes, so there has to be room for it with its names.
#[test]
fn the_room_that_is_asked_for_is_enough_for_what_is_replaced() {
    let (mut first, mut second) = (Desk::first(), Desk::second());
    let names: Vec<_> = (0..80).map(|n| format!("{}/{n}", name_of(n, 80))).collect();
    let of_all = |desk: &Desk, text| names.iter().for_each(|name| desk.put(name, text));
    of_all(&first, "а");
    second.take(&first.save(), |_| {}).unwrap();
    of_all(&second, "б");
    let file = second.save();
    let all = first.compare(&file);
    let none: fn(&Path) -> u64 =
        |f| if f.to_string_lossy().contains("данни") { 0 } else { !0 };
    let full = Bad { free: Some(none), ..Bad::default() };
    let refused = first.bring(&first.place.parcels().on(Box::new(full)), &file, &all);
    let Err(Refused::NoRoom { needed, .. }) = refused else { panic!("{refused:?}") };
    let brought = first.bring(&first.place.parcels(), &file, &all).unwrap();
    let kept = fs::metadata(brought.replaced.unwrap()).unwrap().len();
    assert!(first.replaced().len() > 80);
    assert!(kept <= needed, "{kept} written and {needed} asked for");
    assert!(needed < kept * 2, "{kept} written and {needed} asked for");
}

#[test]
fn a_disk_that_fails_and_a_database_that_refuses_leave_all_as_it_was() {
    let (mut desk, file) = with_all_kinds();
    let before = (desk.all(), snapshot(&desk.place.data()), desk.table.clone());
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(everything);
    for after in [0, 100, 3000, 6000] {
        let bad = Bad { fails_after: Some(after), ..Bad::default() };
        let refused = desk.bring(&desk.place.parcels().on(Box::new(bad)), &file, &all);
        assert!(refused.is_err(), "{after}");
        assert!((desk.all(), snapshot(&desk.place.data())) == (before.0.clone(), before.1.clone()));
        assert_eq!(desk.table, before.2);
    }
    desk.table.refuses = true;
    let refused = desk.bring(&desk.place.parcels(), &file, &all);
    assert!(matches!(&refused, Err(Refused::Rows(why)) if why == "Базата отказа."), "{refused:?}");
    assert!((desk.all(), snapshot(&desk.place.data())) == (before.0.clone(), before.1.clone()));

    // Nor is the folder of a new project left.
    let mut second = Desk::second();
    second.table.refuses = true;
    let before = snapshot(&second.place.all.path().join("Проекти"));
    assert!(second.take(&file, |_| {}).is_err());
    assert_eq!(snapshot(&second.place.all.path().join("Проекти")), before);
}

#[test]
fn after_a_stop_all_is_as_it_was() {
    let (desk, file) = with_all_kinds();
    let before = (desk.all(), snapshot(&desk.place.data()));
    let parcels = desk.place.parcels();
    let parcel = parcels.check(&file, &mut go).unwrap();
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(everything);
    for at in [1, 5, 9] {
        let mut left = at;
        let mut stop = |_| {
            left -= 1;
            left > 0
        };
        let mut table = desk.table.clone();
        let done = parcels.bring(&parcel, &desk.here(), &all, &[], &mut table, &mut stop);
        assert!(matches!(done, Err(Refused::Stopped)), "{done:?}");
        assert!((desk.all(), snapshot(&desk.place.data())) == before);
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().map(Result::unwrap) {
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to);
        } else {
            fs::copy(entry.path(), to).unwrap();
        }
    }
}

/// A computer as it was, to begin again from.
struct Copy(tempfile::TempDir, Table);

impl Copy {
    fn of(desk: &Desk) -> Self {
        let kept = tempfile::tempdir().unwrap();
        copy(desk.place.all.path(), kept.path());
        Self(kept, desk.table.clone())
    }

    fn back_to(&self, desk: &mut Desk) {
        for folder in ["данни", "Проекти"] {
            let place = desk.place.all.path().join(folder);
            fs::remove_dir_all(&place).unwrap();
            copy(&self.0.path().join(folder), &place);
        }
        desk.table = self.1.clone();
    }
}

/// When Windows refuses one step, either nothing is changed, or that one thing stays and is named,
/// and the same file brings it the next time.
#[test]
fn one_step_that_is_refused_costs_one_thing_at_most() {
    const AT_ONCE: u32 = 8;
    let part = |first| {
        std::thread::spawn(move || {
            let (mut desk, file) = with_all_kinds();
            let kept = Copy::of(&desk);
            let mut all = desk.compare(&file);
            all.iter_mut().for_each(everything);
            let old = desk.all();
            desk.bring(&desk.place.parcels(), &file, &all).unwrap();
            let new = desk.all();
            let mut stayed = 0;
            for at in (first..).step_by(AT_ONCE as usize) {
                kept.back_to(&mut desk);
                let bad = Bad { refuses_at: Some(at), ..Bad::default() };
                let asked = bad.asked.clone();
                let done = desk.bring(&desk.place.parcels().on(Box::new(bad)), &file, &all);
                if asked.get() < at {
                    return stayed;
                }
                // Only our own folders may wait for the next start.
                desk.place.parcels().resume(&mut desk.table).unwrap();
                desk.clean();
                match done {
                    Err(_) => assert!(desk.all() == old && desk.table == kept.1, "{at}"),
                    Ok(brought) if brought.stayed.is_empty() => {
                        assert!(desk.all() == new, "{at}");
                    }
                    Ok(brought) => {
                        stayed += 1;
                        assert_eq!(brought.stayed.len(), 1, "{at}: {brought:?}");
                        let left = desk.compare(&file);
                        let names: Vec<_> = left.iter().map(|d| d.name.clone()).collect();
                        assert_eq!(names, brought.stayed, "{at}");
                        assert_ne!(left[0].since, Since::NewerHere, "{at}");
                        desk.take(&file, everything).unwrap();
                        assert!(desk.all() == new, "{at}: {names:?}");
                    }
                }
            }
            stayed
        })
    };
    let parts: Vec<_> = (1..=AT_ONCE).map(part).collect();
    let stayed: u32 = parts.into_iter().map(|part| part.join().unwrap()).sum();
    assert!(stayed >= 8, "{stayed}");
}

/// After an end at any writing and at any change of a name the next start leaves the project as it
/// was, or as it should be, and never between the two.
#[test]
fn after_a_sudden_end_the_next_start_finishes_it_or_undoes_it() {
    const AT_ONCE: u32 = 8;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|what| {
        if what.payload_as_str() != Some("a sudden end") {
            eprintln!("{what}");
        }
    }));
    let parts: Vec<_> =
        (1..=AT_ONCE).map(|first| std::thread::spawn(move || ends(first, AT_ONCE))).collect();
    let done: Vec<_> = parts.into_iter().map(|part| part.join()).collect();
    std::panic::set_hook(hook);
    let done: Vec<_> = done.into_iter().map(|part| part.expect("told above")).collect();
    let undone: u32 = done.iter().map(|(undone, _)| undone).sum();
    let finished: u32 = done.iter().map(|(_, finished)| finished).sum();
    println!("{undone} undone, {finished} finished");
    assert!(undone > 50 && finished > 10, "{undone} {finished}");
}

/// Ends it at every step from `first` on, `by` steps apart. How many were undone, and finished.
fn ends(first: u32, by: u32) -> (u32, u32) {
    let (mut desk, file) = with_all_kinds();
    let kept = Copy::of(&desk);
    let table = desk.table.clone();
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(everything);
    let old = desk.all();
    desk.bring(&desk.place.parcels(), &file, &all).unwrap();
    let (new, rows) = (desk.all(), desk.table.clone());
    assert_eq!(told(&desk.compare(&file)), []);
    assert!(new != old);

    let (mut undone, mut finished) = (0, 0);
    for at in (first..).step_by(by as usize) {
        kept.back_to(&mut desk);
        let bad = Bad { ends_at: Some(at), ..Bad::default() };
        let parcels = desk.place.parcels().on(Box::new(bad));
        let parcel = parcels.check(&file, &mut go).unwrap();
        let mut now = desk.table.clone();
        let ended = catch_unwind(AssertUnwindSafe(|| {
            parcels.bring(&parcel, &desk.here(), &all, &[], &mut now, &mut go).unwrap();
        }));
        desk.table = now;
        if ended.is_ok() {
            return (undone, finished);
        }
        let journal = desk.place.data().join("carried/going.json");
        match fs::read_to_string(journal) {
            // Before the first word on the disk: there is nothing to finish.
            Err(_) => assert!(desk.all() == old && desk.table == table, "{at}"),
            // All has its place, and only our own folders are left.
            Ok(text) if text.contains("\"Over\"") => {}
            // Until then nothing else is brought.
            Ok(_) => {
                let refused = desk.bring(&desk.place.parcels(), &file, &all);
                assert!(matches!(refused, Err(Refused::Unfinished)), "{at}: {refused:?}");
            }
        }
        // The finishing may be cut too.
        let cut = Bad { ends_at: Some(at % 7 + 1), ..Bad::default() };
        let parcels = desk.place.parcels().on(Box::new(cut));
        let _ = catch_unwind(AssertUnwindSafe(|| parcels.resume(&mut desk.table)));
        let resumed = desk.place.parcels().resume(&mut desk.table).unwrap();
        desk.clean();
        let is_new = desk.all() == new;
        assert!(is_new || desk.all() == old, "{at}: between the two, {resumed:?}");
        assert_eq!(desk.table == rows, is_new, "{at}: the rows go with the files");
        if let Resumed::Finished(brought) = &resumed {
            assert_eq!((brought.files, brought.sessions), (2, 2), "{at}");
            assert!(brought.stayed.is_empty(), "{at}: {brought:?}");
        }
        let undoing = matches!(&resumed, Resumed::Undone(name) if name == "Водород");
        assert!(!undoing || !is_new, "{at}");
        assert_eq!(desk.place.parcels().resume(&mut desk.table).unwrap(), Resumed::Nothing);
        if is_new {
            assert_eq!(told(&desk.compare(&file)), [], "{at}");
            assert_eq!(desk.replaced()["files/план.md"], "# План\n".as_bytes(), "{at}");
            finished += 1;
        } else {
            undone += 1;
        }
    }
    unreachable!("it ends when no step is left")
}

#[test]
fn a_project_on_a_disk_that_is_away_is_finished_when_it_is_back() {
    let mut desk = cut_at_a_file();

    let away = desk.place.all.path().join("извадена");
    fs::rename(desk.folder(), &away).unwrap();
    let parcels = desk.place.parcels();
    for _ in 0..2 {
        let resumed = parcels.resume(&mut desk.table);
        assert!(matches!(resumed, Err(Refused::NoFolder)), "{resumed:?}");
        // The question to him names it.
        let (name, folder) = parcels.waits().unwrap().unwrap();
        assert_eq!((name.as_str(), folder), ("Водород", desk.folder()));
    }
    fs::rename(&away, desk.folder()).unwrap();
    let resumed = parcels.resume(&mut desk.table).unwrap();
    assert_eq!(parcels.waits().unwrap(), None);
    assert!(matches!(resumed, Resumed::Finished(brought) if brought.stayed.is_empty()));
    assert_eq!(desk.text("план.md").unwrap(), "оттам");
    desk.clean();
    parcels.forget().unwrap();
    assert_eq!(desk.text("план.md").unwrap(), "оттам", "there is nothing to forget");
}

/// A computer whose program ended when the first file was to get its name. That is told on the
/// error output, and nothing is wrong with it.
fn cut_at_a_file() -> Desk {
    cut_at("план.md")
}

fn cut_at(name: &str) -> Desk {
    let (mut desk, file) = with_all_kinds();
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(everything);
    let bad = AtTheFirstFile(desk.folder().join(name));
    let parcels = desk.place.parcels().on(Box::new(bad));
    let parcel = parcels.check(&file, &mut go).unwrap();
    let mut table = desk.table.clone();
    let ended = catch_unwind(AssertUnwindSafe(|| {
        parcels.bring(&parcel, &desk.here(), &all, &[], &mut table, &mut go).unwrap();
    }));
    assert!(ended.is_err());
    desk.table = table;
    desk
}

/// The end comes when this file gets its name.
struct AtTheFirstFile(PathBuf);

impl Disk for AtTheFirstFile {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(Room { free: u64::MAX, most: None, volume: "C:\\".into() })
    }
    fn moves(&self, to: &Path) -> io::Result<()> {
        assert_ne!(to, self.0);
        Ok(())
    }
}

/// What still waits after such an end: where it is, and the name under which he knows it.
fn waiting(desk: &Desk) -> Vec<(PathBuf, String)> {
    let going = fs::read(desk.place.data().join("carried/going.json")).unwrap();
    let going: serde_json::Value = serde_json::from_slice(&going).unwrap();
    let tag = going["tag"].as_str().unwrap();
    let near = desk.folder().join(format!(".desk-parcel-{tag}"));
    let far = desk.place.data().join(format!("carried/going-{tag}"));
    let one = |m: &serde_json::Value| {
        let is_near = ["File", "Git"].iter().any(|kind| m["what"].get(kind).is_some());
        let path = if is_near { &near } else { &far }.join(m["new"].as_str()?);
        path.exists().then(|| (path, m["name"].as_str().unwrap().to_string()))
    };
    going["phase"]["Ready"]["moves"].as_array().unwrap().iter().filter_map(one).collect()
}

fn finished(done: Result<Resumed, Refused>) -> desk_parcel::Brought {
    match done {
        Ok(Resumed::Finished(brought)) => brought,
        other => panic!("{other:?}"),
    }
}

/// An antivirus, or a person, takes away one thing after the other while it waits.
#[test]
fn what_is_lost_while_it_waits_is_named_and_never_counted() {
    let mut desk = cut_at_a_file();
    let file = desk.place.stick().join("оттам.zip");
    let cut = Copy::of(&desk);
    let whole = finished(desk.place.parcels().resume(&mut desk.table));
    assert_eq!((whole.files, whole.stayed), (2, vec![]));
    let new = desk.all();

    cut.back_to(&mut desk);
    let mut lost = waiting(&desk);
    let object =
        fs::read_dir(lost.iter().find(|(_, name)| name == ".git").unwrap().0.join("objects"));
    let object = object.unwrap().map(|f| f.unwrap().path()).find(|f| f.is_dir()).unwrap();
    // One record of a history, too.
    lost.push((object, ".git".into()));
    let names: Vec<_> = lost.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(names, ["план.md", ".git", "друг.md", "Преглед", "Преглед", "Нова", ".git"]);
    for (path, name) in &lost {
        cut.back_to(&mut desk);
        if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }.unwrap();
        let brought = finished(desk.place.parcels().resume(&mut desk.table));
        assert_eq!(brought.stayed, [name.as_str()], "{path:?}");
        assert_eq!(brought.files, if name == "план.md" { 1 } else { 2 }, "{path:?}");
        desk.clean();
        let left = desk.compare(&file);
        assert_eq!(left.iter().map(|d| &d.name).collect::<Vec<_>>(), [name], "{path:?}");
        assert_ne!(left[0].since, Since::NewerHere, "{path:?}");
        desk.take(&file, everything).unwrap();
        assert!(desk.all() == new, "{path:?}");
    }
}

#[test]
fn a_new_project_tells_what_was_lost_too() {
    let (first, mut desk) = (Desk::first(), Desk::second());
    let file = first.save();
    let all = desk.compare(&file);
    let bad = AtTheFirstFile(desk.folder().join("празен.txt"));
    let parcels = desk.place.parcels().on(Box::new(bad));
    let parcel = parcels.check(&file, &mut go).unwrap();
    let mut table = desk.table.clone();
    let ended = catch_unwind(AssertUnwindSafe(|| {
        parcels.bring(&parcel, &desk.here(), &all, &[], &mut table, &mut go).unwrap();
    }));
    assert!(ended.is_err());
    desk.table = table;
    let cut = Copy::of(&desk);
    let mut names = BTreeSet::new();
    for (path, name) in waiting(&desk) {
        cut.back_to(&mut desk);
        if path.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) }.unwrap();
        let brought = finished(desk.place.parcels().resume(&mut desk.table));
        assert_eq!(brought.stayed, [name.as_str()]);
        assert_eq!(brought.sessions, 3);
        desk.clean();
        names.insert(name);
    }
    let known = [".git", "PowerShell 1", "Превод", "Преглед", "папка/бележки ѝ.txt", "празен.txt"];
    assert_eq!(names.iter().map(String::as_str).collect::<Vec<_>>(), known);
}

/// The end came when the history that was here had left its place, and the new one had not come.
#[test]
fn a_project_is_never_left_without_its_history() {
    let mut desk = cut_at(".git");
    let git = desk.folder().join(".git");
    assert!(!git.exists());
    let cut = Copy::of(&desk);
    let mine = || Desk::first().place.git(&["log", "--format=%T %s"]);
    let waits = waiting(&desk).into_iter().find(|(_, name)| name == ".git").unwrap().0;
    for lost in [waits, desk.place.data().join("replaced")] {
        cut.back_to(&mut desk);
        fs::remove_dir_all(&lost).unwrap();
        let brought = finished(desk.place.parcels().resume(&mut desk.table));
        assert!(brought.stayed.contains(&".git".into()), "{lost:?} {brought:?}");
        assert_eq!(desk.place.git(&["log", "--format=%T %s"]), mine(), "{lost:?}");
        desk.place.git(&["fsck", "--strict"]);
        // What belongs to this folder only waited with the new one.
        assert_eq!(git.join("hooks/pre-commit").exists(), lost.ends_with("replaced"));
        desk.clean();
    }
}

/// The whole folder in which the new files wait is gone, and the project is here.
#[test]
fn a_bringing_goes_on_when_everything_that_waited_is_lost() {
    let mut desk = cut_at_a_file();
    let (near, _) = &waiting(&desk)[0];
    fs::remove_dir_all(near.parent().unwrap()).unwrap();
    let brought = finished(desk.place.parcels().resume(&mut desk.table));
    assert_eq!((brought.files, brought.stayed), (1, vec![".git".into(), "план.md".into()]));
    assert_eq!(desk.text("план.md").unwrap(), "# План\n");
    desk.clean();
}

/// What is replaced was kept in a file, and that is lost: then nothing more is replaced.
#[test]
fn nothing_is_replaced_that_is_not_kept() {
    // Before the database has the rows all is undone.
    let (mut desk, file) = with_all_kinds();
    let before = (desk.all(), desk.table.clone());
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(everything);
    let parcels = desk.place.parcels().on(Box::new(TakesTheKept(desk.place.data())));
    let refused = desk.bring(&parcels, &file, &all);
    assert!(matches!(refused, Err(Refused::Lost)), "{refused:?}");
    assert!((desk.all(), desk.table.clone()) == before);
    desk.clean();

    // After that it goes on, and what would be replaced stays.
    let mut desk = cut_at_a_file();
    fs::remove_dir_all(desk.place.data().join("replaced")).unwrap();
    let brought = finished(desk.place.parcels().resume(&mut desk.table));
    assert_eq!(brought.replaced, None);
    assert_eq!(brought.stayed, [".git", "Преглед", "план.md"]);
    assert_eq!(desk.text("план.md").unwrap(), "# План\n");
    assert_eq!(desk.text("нова/нов.md").unwrap(), "оттам");
    desk.clean();
}

/// Takes the file with what is replaced away, right before it gets its place.
struct TakesTheKept(PathBuf);

impl Disk for TakesTheKept {
    fn room(&self, _: &Path) -> io::Result<Room> {
        Ok(Room { free: u64::MAX, most: None, volume: "C:\\".into() })
    }
    fn moves(&self, to: &Path) -> io::Result<()> {
        if to.ends_with("carried/going.json") {
            for entry in fs::read_dir(self.0.join("carried"))?.map(Result::unwrap) {
                let _ = fs::remove_file(entry.path().join("replaced"));
            }
        }
        Ok(())
    }
}

/// It may have the rows already, so nothing is undone until it says so.
#[test]
fn a_database_that_does_not_open_at_the_next_start_is_asked_again() {
    let (mut desk, file) = with_all_kinds();
    let mut all = desk.compare(&file);
    all.iter_mut().for_each(everything);
    let parcels = desk.place.parcels();
    let parcel = parcels.check(&file, &mut go).unwrap();
    let mut rows = EndsAfterTheRows(desk.table.clone());
    let ended = catch_unwind(AssertUnwindSafe(|| {
        parcels.bring(&parcel, &desk.here(), &all, &[], &mut rows, &mut go).unwrap();
    }));
    assert!(ended.is_err());
    desk.table = rows.0;
    let before = (desk.all(), snapshot(&desk.place.data()));
    desk.table.is_away = true;
    let refused = parcels.resume(&mut desk.table);
    assert!(matches!(&refused, Err(Refused::Rows(why)) if why == "Базата я няма."), "{refused:?}");
    assert!((desk.all(), snapshot(&desk.place.data())) == before);
    desk.table.is_away = false;
    assert_eq!(finished(parcels.resume(&mut desk.table)).stayed, Vec::<String>::new());
    assert_eq!(told(&desk.compare(&file)), []);
}

/// The program ends when the database has the rows, and before that is noted.
struct EndsAfterTheRows(Table);

impl Rows for EndsAfterTheRows {
    fn find(&mut self, folder: &Path) -> Result<Option<(i64, Vec<i64>)>, String> {
        self.0.find(folder)
    }
    fn write(&mut self, what: &desk_parcel::Write) -> Result<(i64, Vec<i64>), String> {
        self.0.write(what)?;
        panic!("a sudden end")
    }
}

#[test]
fn he_may_give_up_a_project_whose_folder_he_removed() {
    let mut desk = cut_at_a_file();
    fs::remove_dir_all(desk.folder()).unwrap();
    let parcels = desk.place.parcels();
    assert!(matches!(parcels.resume(&mut desk.table), Err(Refused::NoFolder)));
    parcels.forget().unwrap();
    assert_eq!(parcels.resume(&mut desk.table).unwrap(), Resumed::Nothing);
    assert_eq!(desk.replaced()["files/план.md"], "# План\n".as_bytes());
    desk.clean();
}

#[test]
fn a_file_that_changed_after_the_check_is_not_taken() {
    let (mut desk, file) = with_all_kinds();
    let all = desk.compare(&file);
    let parcels = desk.place.parcels();
    let parcel = parcels.check(&file, &mut go).unwrap();
    let good = fs::read(&file).unwrap();
    let (mut before, mut refused) = (desk.all(), 0);
    for at in (0..good.len()).step_by(good.len() / 25) {
        let mut bad = good.clone();
        bad[at] ^= 0x40;
        fs::write(&file, bad).unwrap();
        let mut table = desk.table.clone();
        let done = parcels.bring(&parcel, &desk.here(), &all, &[], &mut table, &mut go);
        desk.clean();
        match done {
            // A part that is not among the chosen ones is not read again.
            Ok(_) => (before, desk.table) = (desk.all(), table),
            Err(Refused::Damaged(_)) => {
                refused += 1;
                assert!(desk.all() == before && table == desk.table);
            }
            Err(e) => panic!("{e:?}"),
        }
    }
    assert!(refused > 5, "{refused}");
    // Another good file in its place.
    fs::copy(desk.save(), &file).unwrap();
    let done = parcels.bring(&parcel, &desk.here(), &all, &[], &mut desk.table.clone(), &mut go);
    assert!(matches!(done, Err(Refused::Damaged(_))), "{done:?}");
    desk.clean();
}

#[test]
fn an_account_that_is_not_here_is_asked_for() {
    let (first, mut second) = (Desk::first(), Desk::second());
    let file = first.save();
    let parcels = second.place.parcels();
    let parcel = parcels.check(&file, &mut go).unwrap();
    let mut here = second.here();
    here.accounts.retain(|k| k.id != "codex-work");
    let codex = account("Codex", "Служебен");
    assert_eq!(parcel.unknown_accounts(&here.accounts), std::slice::from_ref(&codex));
    let all = parcels.compare(&parcel, &here, &mut go).unwrap();
    let mut table = second.table.clone();
    let mut bring = |chosen: &[(Account, Option<String>)]| {
        parcels.bring(&parcel, &here, &all, chosen, &mut table, &mut go)
    };
    let refused = bring(&[]);
    assert!(matches!(&refused, Err(Refused::NoAccount(a)) if *a == codex), "{refused:?}");
    bring(&[(codex, None)]).unwrap();
    second.table = table;
    assert_eq!(second.session("Превод").account.name, "чака");
    let (kept, _) = second.place.talk_text(5, &second.at("Превод")).unwrap();
    assert_eq!(kept, "Codex · Служебен", "the text still says whose it was");
}

/// As the program itself: two accounts of one program may not differ only in that.
#[test]
fn an_account_is_the_same_in_upper_and_lower_case() {
    let (first, mut second) = (Desk::first(), Desk::second());
    let file = first.save();
    let parcels = second.place.parcels();
    let parcel = parcels.check(&file, &mut go).unwrap();
    let mut here = second.here();
    for known in &mut here.accounts {
        known.account.name = known.account.name.to_uppercase();
    }
    assert_eq!(parcel.unknown_accounts(&here.accounts), []);
    let all = parcels.compare(&parcel, &here, &mut go).unwrap();
    let mut table = second.table.clone();
    parcels.bring(&parcel, &here, &all, &[], &mut table, &mut go).unwrap();
    let mut others = here.accounts.clone();
    others.retain(|k| k.account.program != "Codex");
    others
        .push(Known { id: "claude-9".into(), account: account("Claude Code", "СЛУЖЕБЕН") });
    assert_eq!(parcel.unknown_accounts(&others).len(), 1, "another program is another account");
    second.table = table;
    assert_eq!(second.session("Превод").account, account("Codex", "Служебен"));
}

#[test]
fn a_session_that_runs_and_texts_that_are_not_kept() {
    let (first, mut second) = (Desk::first(), Desk::second());
    let file = first.save();
    let parcels = second.place.parcels();
    let parcel = parcels.check(&file, &mut go).unwrap();
    let mut here = second.here();
    let all = parcels.compare(&parcel, &here, &mut go).unwrap();
    here.running = Some("Преглед".into());
    let mut table = second.table.clone();
    let refused = parcels.bring(&parcel, &here, &all, &[], &mut table, &mut go);
    assert!(matches!(&refused, Err(Refused::SessionWorks(name)) if name == "Преглед"));
    assert!(!second.folder().exists());

    (here.running, here.keeps_texts) = (None, false);
    parcels.bring(&parcel, &here, &all, &[], &mut table, &mut go).unwrap();
    second.table = table;
    assert_eq!(second.rows().sessions.len(), 3);
    assert!(!second.place.data().join("kept").exists());
    assert!(!second.place.data().join("pictures").exists());
    // And this is no difference afterwards.
    let mut here = second.here();
    here.keeps_texts = false;
    assert_eq!(told(&parcels.compare(&parcel, &here, &mut go).unwrap()), []);
}

#[test]
fn the_project_is_known_again_by_its_mark() {
    let (first, second) = Desk::two();
    let parcels = second.place.parcels();
    let parcel = parcels.check(&first.save(), &mut go).unwrap();
    let here = [(4, "C:\\Друг".into()), (5, second.folder())];
    assert_eq!(parcels.find(&parcel, &here), Some(5));
    assert_eq!(parcels.find(&parcel, &here[..1]), None);
    // A new database gave its number to another project.
    assert_eq!(parcels.find(&parcel, &[(5, "C:\\Друг".into())]), None);
}

#[test]
fn a_ticked_key_comes_and_one_that_stayed_does_not_count_as_gone() {
    let (first, mut second) = (Desk::first(), Desk::second());
    let keys = Choice { keys: vec![".env".into()], ..Choice::default() };
    second.take(&first.save_with(Some(&keys)), |_| {}).unwrap();
    assert_eq!(second.text(".env").unwrap(), SECRET);
    // Without its tick, and changed here.
    second.put(".env", "друг");
    assert_eq!(told(&second.compare(&first.save_with(Some(&Choice::default())))), []);
    first.put(".env", "оттам");
    let all = second.compare(&first.save_with(Some(&keys)));
    assert_eq!(told(&all), [(".env", Since::Both)]);
    // Without files nothing is said of them.
    assert_eq!(told(&second.compare(&first.save_with(None))), []);
}

/// A computer with another project of the same name, and the same few small files that many have.
fn of_the_same_name() -> Desk {
    let desk = Desk::second();
    fs::create_dir(desk.folder()).unwrap();
    for (file, text) in [("код/друго.js", "1"), ("чуждо.md", "2"), ("план.md", "съвсем друг план")]
    {
        desk.put(file, text);
    }
    let mut desk = Desk { place: desk.place.with_git(), ..desk };
    let rows = Project { sessions: vec![], left: None, open: None, ..rows() };
    desk.table.projects.insert(5, (desk.folder(), rows));
    desk
}

fn in_common(desk: &Desk, file: &Path) -> InCommon {
    let parcels = desk.place.parcels();
    let parcel = parcels.check(file, &mut go).unwrap();
    let all = parcels.compare(&parcel, &desk.here(), &mut go).unwrap();
    parcels.common(&parcel, &desk.here(), &all).unwrap()
}

fn knows(desk: &Desk, file: &Path) -> bool {
    let parcels = desk.place.parcels();
    let parcel = parcels.check(file, &mut go).unwrap();
    parcels.find(&parcel, &[(5, desk.folder())]).is_some()
}

#[test]
fn what_the_two_have_in_common_is_told() {
    let (first, second) = Desk::two();
    second.put("ново.md", "само тук");
    second.put("план.md", "друго");
    let file = first.save();
    // One of them is empty.
    let own = Files { same: 3, there: 4, here: 5 };
    let told =
        InCommon { known: true, same: 4, there: 5, here: 6, own, history: true, other: false };
    assert_eq!(in_common(&second, &file), told);
    assert!(!told.are_strangers());
    // The same project, which this computer never saved and never took.
    fs::remove_dir_all(second.place.data().join("carried")).unwrap();
    let copy = InCommon { known: false, ..told };
    assert_eq!(in_common(&second, &file), copy);
    assert!(!copy.are_strangers());
    // Its history alone is enough, however much has changed since.
    let changed = InCommon { same: 0, own: Files { same: 0, ..own }, ..copy };
    assert!(!changed.are_strangers());

    let other = of_the_same_name();
    let own = Files { same: 0, there: 4, here: 3 };
    let nothing =
        InCommon { known: false, same: 0, there: 5, here: 3, own, history: false, other: false };
    assert_eq!(in_common(&other, &file), nothing);
    assert!(nothing.are_strangers());
    // It was saved here, so it has a mark, and that is another one.
    other.save();
    assert_eq!(in_common(&other, &first.save()), InCommon { other: true, ..nothing });
    // Of a file without files nothing can be said.
    let texts = in_common(&other, &first.save_with(None));
    assert_eq!((texts.same, texts.there, texts.history), (0, 0, false));
    assert!(texts.are_strangers());
}

#[test]
fn what_many_projects_share_does_not_make_two_of_them_one() {
    let (first, other) = (Desk::first(), of_the_same_name());
    let shared = [("LICENSE", "Едно и също"), ("код/.gitignore", "*.log"), ("код/__init__.py", "")];
    for (file, text) in shared {
        first.put(file, text);
        other.put(file, text);
    }
    let common = in_common(&other, &first.save());
    // He is told what is the same, and nothing is proposed for it.
    assert_eq!((common.same, common.there, common.here), (3, 8, 6));
    assert_eq!(common.own, Files { same: 0, there: 4, here: 3 });
    assert!(common.are_strangers());
}

/// Copied by hand to another computer, and one file changed there.
#[test]
fn a_small_project_that_was_copied_by_hand_is_the_same_one() {
    let (first, copy) = (Desk::first(), of_the_same_name());
    first.put("LICENSE", "Едно и също");
    fs::remove_dir_all(copy.folder()).unwrap();
    for file in ["LICENSE", ".env.example", "папка/бележки ѝ.txt"] {
        copy.put(file, &first.text(file).unwrap());
    }
    copy.put("план.md", "друг план");
    let common = in_common(&copy, &first.save());
    assert_eq!((common.same, common.here), (3, 4));
    assert_eq!(common.own, Files { same: 2, there: 4, here: 3 });
    assert!(!common.known && !common.history && !common.are_strangers());
}

#[test]
fn a_few_files_in_common_are_almost_nothing() {
    let of = |same, there, here| {
        let own = Files { same, there, here };
        InCommon { known: false, same, there, here, own, history: false, other: false }
    };
    // Three that are the same are enough.
    assert!(of(2, 10, 10).are_strangers() && !of(3, 10, 10).are_strangers());
    // Or more than half, where there are few.
    assert!(!of(2, 3, 3).are_strangers() && !of(2, 3, 9).are_strangers());
    assert!(of(1, 3, 3).are_strangers() && of(2, 4, 4).are_strangers());
    assert!(!of(1, 1, 9).are_strangers() && !of(2, 2, 9).are_strangers());
    assert!(of(1, 2, 9).are_strangers() && of(1, 9, 2).are_strangers());
    // And a tenth, where there are many.
    assert!(of(3, 40, 31).are_strangers() && of(3, 31, 40).are_strangers());
    assert!(!of(3, 40, 30).are_strangers());
    // Nothing to compare with.
    assert!(of(0, 5, 0).are_strangers() && of(0, 0, 5).are_strangers());
    // A mark or a record of Git decides alone.
    assert!(!InCommon { known: true, ..of(0, 9, 9) }.are_strangers());
    assert!(!InCommon { history: true, ..of(1, 9, 9) }.are_strangers());
}

#[test]
fn a_project_gets_the_mark_of_the_file_only_when_it_took_something() {
    let (first, mut other) = (Desk::first(), of_the_same_name());
    let (own, file) = (other.save(), first.save());
    let before = other.all();
    let none = |d: &mut desk_parcel::Difference| d.take = Some(Take::Here);
    let brought = other.take(&file, none).unwrap();
    assert_eq!((brought.files, brought.sessions, brought.histories), (0, 0, 0));
    assert_eq!(other.all(), before);
    assert!(!knows(&other, &file) && knows(&other, &own));
    // One that has no mark does not get this one either.
    let mut fresh = of_the_same_name();
    fresh.take(&file, none).unwrap();
    assert!(!knows(&fresh, &file));
    fresh.clean();
    // One file is enough.
    other
        .take(&file, |d| {
            d.take = Some(if d.name == "план.md" { Take::There } else { Take::Here })
        })
        .unwrap();
    assert!(knows(&other, &file) && !knows(&other, &own));
    other.clean();
}
