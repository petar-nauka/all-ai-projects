//! An MCP server between a client and the window: who gets it, what the session sees of its key, and that nothing
//! of it is left.
mod common;

use common::*;
use desk_secret_use::{
    Allowed, Answer, ForCodex, How, KeySaid, McpKey, McpPlaces, McpServer, McpWay, News, REFUSED,
    StartMark, Starting, What, words_of,
};
use desk_secrets::{Change as NewSecret, Cost, Hidden};
use serde_json::{Value, json};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const NUMBER: i64 = 3;

/// `file=` in the words is a file in the folder of the project.
fn server(desk: &Desk, words: &str, secret: Option<i64>) -> McpServer {
    let words = match words.split_once("file=") {
        None => words.into(),
        Some((before, after)) => {
            let (name, rest) = after.split_once(' ').unwrap_or((after, ""));
            format!("{before}\"file={}\\{name}\" {rest}", desk.project(1).folder)
        }
    };
    McpServer {
        name: "Склад".into(),
        short: "sklad".into(),
        way: McpWay::Program(words_of(&format!("{COMMAND} serves {words}")).unwrap()),
        projects: Some(vec![desk.project(1)]),
        claude: true,
        codex: false,
        key: secret.map(|secret| McpKey { secret, into: "SHOP_KEY".into(), bearer: false }),
        in_project: false,
    }
}

/// His "yes" for it as it is now, and in the list.
fn keep(desk: &Desk, number: i64, server: McpServer) {
    let programs = Path::new(STAND_IN).parent().unwrap();
    let path = std::env::join_paths([&*desk.root.join("tools"), programs]).unwrap();
    let path = path.to_str().unwrap();
    let places = McpPlaces { path, endings: ".COM;.EXE;.BAT;.CMD", projects: &[] };
    let look = server.look(number, &[PathBuf::from(desk.project(1).folder)], places).unwrap();
    let kept = (look.server().clone(), look.mark().unwrap());
    desk.servers.lock().unwrap().insert(number, kept);
}

fn with(words: &str, secret: Option<&str>) -> Desk {
    let desk = desk();
    let secret = secret.map(|name| desk.secret(name, KEY, 1));
    keep(&desk, NUMBER, server(&desk, words, secret));
    desk
}

fn answer(talk: &Talk, to: u64, text: &str) -> String {
    talk.say(to, Some(text));
    talk.line(to)
}

#[test]
fn a_client_speaks_with_it_and_never_sees_the_key() {
    // A name that would end the text of a message, if it were put in as it is.
    let desk = with("--one \"2 3\"", Some("Ключ \"А\" \\ склад"));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, "hello"), "hello");
    let said: Value = serde_json::from_str(&answer(&talk, run, "key")).unwrap();
    assert_eq!(said, json!({ "key": "[Ключ \"А\" \\ склад]", "after": "}" }));
    assert_eq!(answer(&talk, run, "arguments"), r#"["--one","2 3"]"#);
    let folder: PathBuf = serde_json::from_str(&answer(&talk, run, "folder")).unwrap();
    assert_eq!(folder.parent().unwrap(), desk.data.join("mcp-room"), "not where a session writes");
    let names: Vec<String> = serde_json::from_str(&answer(&talk, run, "variables")).unwrap();
    for own in ["SHOP_KEY", "NoDefaultCurrentDirectoryInExePath"] {
        assert!(names.iter().any(|name| name.eq_ignore_ascii_case(own)), "{own}");
    }
    for foreign in ["PROJECT_DESK_SESSION", "NODE_OPTIONS", "CLAUDE_CONFIG_DIR"] {
        assert!(!names.iter().any(|name| name.eq_ignore_ascii_case(foreign)), "{foreign}");
    }
    let now = desk.uses().servers();
    assert_eq!((now.len(), now[0].server, now[0].session.as_str()), (1, NUMBER, "А"));

    talk.say(run, None);
    let done = talk.result(run);
    assert_eq!(done.code, 0, "{}", done.errors);
    assert!(done.errors.contains("the server begins with [Ключ"), "{}", done.errors);
    assert!(!done.errors.contains(KEY));
    assert!(desk.uses().servers().is_empty());
    let written: Vec<What> = desk.written().into_iter().map(|line| line.what).collect();
    assert_eq!(written[0], What::Started(Allowed::Server));
    assert!(matches!(written[1], What::Ended { how: How::Exit(0), .. }), "{written:?}");
    assert!(desk.person.questions().is_empty(), "he said yes before");
}

#[test]
fn without_a_key_it_is_in_no_list_of_uses() {
    let desk = with("", None);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, "hello"), "hello");
    talk.say(run, Some("end"));
    assert_eq!(talk.result(run).code, 5, "it ends as the server does");
    assert!(desk.written().is_empty());
}

#[test]
fn much_goes_both_ways_at_once_and_whole() {
    let desk = with("", Some("К"));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    let line = |n: usize| format!("{n} {}", "абв{}\"".repeat(40_000));
    for n in 0..12 {
        talk.say(run, Some(&line(n)));
    }
    for n in 0..12 {
        assert!(talk.line(run) == line(n), "message {n}");
    }
}

#[test]
fn a_half_message_holds_nobody_up() {
    let desk = with("", None);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    talk.say(run, Some("half"));
    talk.say(run, Some("silence"));
    assert_eq!(answer(&talk, run, "-and more"), "half-and more");
}

fn refused(talk: &Talk, run: u64, why: &str) {
    let done = talk.result(run);
    assert_eq!(done.code, i64::from(REFUSED));
    assert!(done.errors.starts_with("desk-mcp: ") && done.errors.contains(why), "{}", done.errors);
}

#[test]
fn only_a_session_that_was_started_with_it_gets_it() {
    let desk = with("file=begun", None);
    for (id, project, servers, asks) in
        [("А", 1, vec![], NUMBER), ("Б", 1, vec![4], 4), ("В", 2, vec![NUMBER], NUMBER)]
    {
        let talk = desk.session_with(id, project, servers);
        refused(&talk, talk.serve(asks), "no such MCP server for this session");
        assert!(!Path::new(&desk.project(project).folder).join("begun").exists(), "{id}");
    }
    // After the end of the session its word opens nothing.
    let talk = desk.session_with("Г", 1, vec![NUMBER]);
    desk.uses().end("Г");
    refused(&talk, talk.serve(NUMBER), "this is not a running session");
}

#[test]
fn a_command_of_the_session_does_not_speak_with_it() {
    let desk = with("file=begun", None);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.order(json!({
        "program": "cmd.exe",
        "arguments": ["/d", "/c", DESK_MCP, NUMBER.to_string()],
    }));
    refused(&talk, run, "only the client starts an MCP server");
    desk.person.until_news(
        |n| matches!(n, News::Refused { words, .. } if words.contains("направо с MCP сървър")),
    );
    assert!(!Path::new(&desk.project(1).folder).join("begun").exists());
}

/// For „Процеси“: what each of them takes is of the session that has it.
#[test]
fn a_server_and_a_command_of_one_session_are_counted_apart_with_it() {
    let desk = with("", Some("Склад"));
    desk.secret("К", KEY, 1);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let serves = talk.serve(NUMBER);
    assert_eq!(answer(&talk, serves, "hello"), "hello");
    let number = desk.uses().servers()[0].number;
    let of = |groups: &[desk_secret_use::Running]| -> Vec<_> {
        groups.iter().map(|one| (one.number, one.session.clone())).collect()
    };
    assert_eq!(of(&desk.uses().groups()), [(number, "А".into())]);

    desk.person.will_say(&[Answer::Once]);
    let file = desk.root.join("beats");
    let run = talk.begin_with("К", &["beats", file.to_str().unwrap()]);
    until("it runs", || !desk.uses().running().is_empty() && desk.uses().groups().len() == 2);
    let command = desk.uses().running()[0].number;
    let groups = desk.uses().groups();
    assert_eq!(of(&groups), [(number, "А".into()), (command, "А".into())]);
    for (one, other) in [(0, 1), (1, 0)] {
        let members = &groups[one].members;
        assert!(!members.is_empty() && !members.contains(&std::process::id()));
        assert!(members.iter().all(|id| !groups[other].members.contains(id)), "counted twice");
    }

    assert!(desk.uses().stop(command));
    talk.result(run);
    assert_eq!(of(&desk.uses().groups()), [(number, "А".into())]);
    talk.say(serves, None);
    talk.result(serves);
    assert!(desk.uses().groups().is_empty());
}

#[test]
fn what_he_has_not_seen_does_not_start() {
    let desk = desk();
    let script = PathBuf::from(desk.project(1).folder).join("server.mjs");
    fs::write(&script, "one").unwrap();
    keep(&desk, NUMBER, server(&desk, "server.mjs file=begun", None));
    let own = desk.servers.lock().unwrap()[&NUMBER].0.clone();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let changed = "changed since the user saw it";
    let begun = script.with_file_name("begun");

    fs::write(&script, "two").unwrap();
    refused(&talk, talk.serve(NUMBER), changed);
    desk.person.until_news(
        |n| matches!(n, News::Refused { words, .. } if words.contains("„Склад“ е променен")),
    );
    fs::write(&script, "one").unwrap();
    // The list itself, with the mark of before.
    let other = server(&desk, "server.mjs file=begun --all", None);
    let mark = desk.servers.lock().unwrap()[&NUMBER].1.clone();
    desk.servers.lock().unwrap().insert(NUMBER, (other, mark.clone()));
    refused(&talk, talk.serve(NUMBER), changed);
    desk.servers.lock().unwrap().insert(NUMBER, (own.clone(), vec![1, 2, 3]));
    refused(&talk, talk.serve(NUMBER), changed);
    assert!(!begun.exists());

    desk.servers.lock().unwrap().insert(NUMBER, (own, mark));
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, "hello"), "hello");
    // Once it speaks he may work on its file.
    until("the file can be written", || fs::write(&script, "three").is_ok());
}

#[test]
fn it_ends_with_the_client_the_session_and_the_window() {
    type Way = fn(&mut Desk, &Talk, u64);
    let ways: [(&str, Way); 4] = [
        ("the client stops it", |_, talk, run| talk.stop(run)),
        ("the session ends", |desk, _, _| desk.uses().end("А")),
        ("he stops it", |desk, _, _| {
            let number = desk.uses().servers()[0].number;
            assert!(desk.uses().stop(number));
        }),
        ("the window closes", |desk, _, _| drop(desk.uses.take())),
    ];
    for (name, way) in ways {
        let mut desk = with("stays file=begun", Some("К"));
        let talk = desk.session_with("А", 1, vec![NUMBER]);
        let run = talk.serve(NUMBER);
        assert_eq!(answer(&talk, run, "hello"), "hello");
        way(&mut desk, &talk, run);
        let begun = PathBuf::from(desk.project(1).folder).join("begun");
        assert!(is_gone(&begun), "{name}");
    }
}

#[test]
fn one_that_does_not_end_with_its_input_is_ended() {
    let desk = with("stays file=begun", None);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, "hello"), "hello");
    let before = Instant::now();
    talk.say(run, None);
    assert_eq!(talk.result(run).code, i64::from(REFUSED));
    assert!(before.elapsed() >= Duration::from_secs(2), "it had time to end by itself");
    assert!(is_gone(&PathBuf::from(desk.project(1).folder).join("begun")));
}

#[test]
fn a_client_cannot_pile_them_up() {
    let desk = with("", None);
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let all: Vec<u64> = (0..3).map(|_| talk.serve(NUMBER)).collect();
    for run in &all {
        assert_eq!(answer(&talk, *run, "hello"), "hello");
    }
    refused(&talk, talk.serve(NUMBER), "too many MCP servers");
    talk.say(all[0], None);
    talk.result(all[0]);
    let run = talk.serve(NUMBER);
    assert_eq!(answer(&talk, run, "hello"), "hello");
}

#[test]
fn a_key_for_which_he_is_always_asked_is_asked_for_once_in_a_session() {
    let desk = desk();
    let everybody = desk_secrets::For::All;
    let secret = desk.store.add("К", &Hidden::new(KEY.into()), everybody, true).unwrap();
    // Data by its name: another file that the command names and that comes later is a change.
    keep(&desk, NUMBER, server(&desk, "file=begun.log", Some(secret)));
    let begun = PathBuf::from(desk.project(1).folder).join("begun.log");
    let talk = desk.session_with("А", 1, vec![NUMBER]);

    let run = talk.serve(NUMBER);
    // The client does not wait to speak until the server is there.
    talk.say(run, Some("key"));
    let asked = desk.person.question(0);
    assert_eq!(asked.title, "Сесия „Сесия А“ пуска MCP сървъра „Склад“ с „К“");
    assert!(!asked.until_the_end && !begun.exists());
    assert!(asked.warnings.iter().any(|line| line.contains("В нова сесия ще те питат пак")));
    assert!(desk.uses().answer(asked.number, Answer::Once));
    assert!(talk.line(run).contains("[К]"));
    assert_eq!(desk.written()[0].what, What::Started(Allowed::Once));
    talk.say(run, None);
    talk.result(run);

    let run = talk.serve(NUMBER);
    assert!(answer(&talk, run, "key").contains("[К]"));
    assert_eq!(desk.person.questions().len(), 1, "once for a session");
    talk.stop(run);
    assert!(is_gone(&begun));
    fs::remove_file(&begun).unwrap();

    // Another session is asked for by itself, and a "no" holds for it.
    let other = desk.session_with("Б", 1, vec![NUMBER]);
    let run = other.serve(NUMBER);
    assert!(desk.uses().answer(desk.person.question(1).number, Answer::No));
    refused(&other, run, "said no");
    refused(&other, other.serve(NUMBER), "said no");
    assert_eq!(desk.person.questions().len(), 2);
    assert!(!begun.exists());
    assert_eq!(desk.written().pop().unwrap().what, What::SaidNo);
}

/// He presses „Пусни“ for this session. The answers come aside, as in the window.
fn presses(desk: &Desk, id: &str) -> std::thread::JoinHandle<Option<Vec<KeySaid>>> {
    let start = Starting {
        id: id.into(),
        name: format!("Сесия {id}"),
        project: desk.project(1),
        project_name: "Проект 1".into(),
        codex: false,
    };
    let before = desk.uses().before_start(start, vec![NUMBER]).unwrap();
    std::thread::spawn(move || before.answers())
}

/// The arguments of one start of Codex with this server, and the word for `desk-mcp` in them.
fn start_of_codex(server: &McpServer) -> (Vec<OsString>, String) {
    let mark = StartMark::new().unwrap();
    let all = ForCodex::settings(Path::new("x"), &[(NUMBER, server)], &mark);
    let (name, words) = all.iter().find_map(|one| one.split_once(".args=")).unwrap();
    let [_, word]: [String; 2] = serde_json::from_str(words).unwrap();
    assert!(name.ends_with(&word[..8]) && word.len() == 40, "{name} {word}");
    // An entry of his own beside ours, which looks nearly the same, gives nothing.
    let own = [
        r#"mcp_servers.own.args=["3","own"]"#.to_owned(),
        format!(r#"mcp_servers.own.args=["3","{word}"]"#),
    ];
    let arguments: Vec<OsString> =
        own.into_iter().chain(all).flat_map(|one| ["-c".into(), one.into()]).collect();
    assert_eq!(ForCodex::marks(&arguments), std::slice::from_ref(&word));
    (arguments, word)
}

#[test]
fn a_session_of_codex_gets_only_what_is_ticked_for_it() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let mut one = server(&desk, "", Some(secret));
    keep(&desk, NUMBER, one.clone());
    let number = NUMBER.to_string();
    let ((arguments, mark), (_, of_another)) = (start_of_codex(&one), start_of_codex(&one));
    let codex = desk.session_of("А", 1, Some(&arguments), vec![NUMBER], vec![]);
    refused(&codex, codex.serve_as(&[&number, &mark]), "no such MCP server for this session");
    (one.claude, one.codex) = (false, true);
    keep(&desk, NUMBER, one);
    let run = codex.serve_as(&[&number, &mark]);
    assert!(answer(&codex, run, "key").contains("[К]"));
    // What a file of the project could say: nothing, a guess, what its name shows, the mark of another start.
    let guess = format!("{}{}", &mark[..8], "0".repeat(32));
    for wrong in [
        &[&*number][..],
        &[&number, ""],
        &[&number, "…"],
        &[&number, &mark[..8]],
        &[&number, &guess],
        &[&number, &of_another],
    ] {
        refused(&codex, codex.serve_as(wrong), "no such MCP server for this session");
    }
    let claude = desk.session_with("В", 1, vec![NUMBER]);
    refused(&claude, claude.serve(NUMBER), "no such MCP server for this session");
}

#[test]
fn what_a_session_of_codex_has_seen_of_itself_is_worth_nothing_in_its_next_start() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let mut one = server(&desk, "", Some(secret));
    (one.claude, one.codex) = (false, true);
    keep(&desk, NUMBER, one.clone());
    let number = NUMBER.to_string();
    let begins =
        |arguments: &[OsString]| desk.session_of("А", 1, Some(arguments), vec![NUMBER], vec![]);
    let starts = || {
        let (arguments, mark) = start_of_codex(&one);
        (begins(&arguments), mark)
    };
    let (first, old) = starts();
    let run = first.serve_as(&[&number, &old]);
    assert!(answer(&first, run, "key").contains("[К]"));
    // The earlier run may still be ending, and keeps what is its own.
    let (second, new) = starts();
    refused(&second, second.serve_as(&[&number, &old]), "no such MCP server for this session");
    refused(&first, first.serve_as(&[&number, &new]), "no such MCP server for this session");
    let run = second.serve_as(&[&number, &new]);
    assert!(answer(&second, run, "key").contains("[К]"));
    // A start without a word of its own has nothing.
    let third = begins(&[]);
    for old in [&old, &new] {
        refused(&third, third.serve_as(&[&number, old]), "no such MCP server for this session");
    }
}

/// He closes a conversation while its Codex still starts, and opens it again: the first begins last.
#[test]
fn a_start_that_begins_late_takes_no_word_from_the_one_after_it() {
    let desk = desk();
    let secret = desk.secret("К", KEY, 1);
    let mut one = server(&desk, "", Some(secret));
    (one.claude, one.codex) = (false, true);
    keep(&desk, NUMBER, one.clone());
    let number = NUMBER.to_string();
    let ((of_first, old), (of_second, new)) = (start_of_codex(&one), start_of_codex(&one));
    let begins =
        |arguments: &[OsString]| desk.session_of("А", 1, Some(arguments), vec![NUMBER], vec![]);
    let first = begins(&of_first);
    let second = begins(&of_second);
    refused(&second, second.serve_as(&[&number, &old]), "no such MCP server for this session");
    let run = second.serve_as(&[&number, &new]);
    assert!(answer(&second, run, "key").contains("[К]"));
    drop(first);
}

/// One key for which he is asked each time.
fn with_asked() -> (Desk, i64) {
    let desk = desk();
    let everybody = desk_secrets::For::All;
    let secret = desk.store.add("К", &Hidden::new(KEY.into()), everybody, true).unwrap();
    keep(&desk, NUMBER, server(&desk, "file=begun", Some(secret)));
    (desk, secret)
}

#[test]
fn he_is_asked_before_the_session_starts_and_not_again_when_its_server_does() {
    let (desk, _) = with_asked();
    let begun = PathBuf::from(desk.project(1).folder).join("begun");
    let project = desk.project(1);
    assert!(desk.uses().asks_for_a_server(&project, false, &[NUMBER], &[]));
    let pressed = presses(&desk, "А");
    let asked = desk.person.question(0);
    assert_eq!(asked.title, "Сесия „Сесия А“ пуска MCP сървъра „Склад“ с „К“");
    assert_eq!((asked.session.as_str(), asked.server.as_deref()), ("А", Some("Склад")));
    assert!(!asked.until_the_end && !begun.exists());
    assert!(desk.uses().answer(asked.number, Answer::Once));
    let said = pressed.join().unwrap().unwrap();
    assert!(!desk.uses().asks_for_a_server(&project, false, &[NUMBER], &said));
    let talk = desk.session_after("А", 1, vec![NUMBER], said);
    let run = talk.serve(NUMBER);
    assert!(answer(&talk, run, "key").contains("[К]"));
    assert_eq!(desk.person.questions().len(), 1);
    talk.stop(run);
    assert!(is_gone(&begun));
    fs::remove_file(&begun).unwrap();

    // „Без този сървър“: the session goes, the server does not, and he is not asked again.
    let pressed = presses(&desk, "Б");
    assert!(desk.uses().answer(desk.person.question(1).number, Answer::No));
    let said = pressed.join().unwrap().unwrap();
    assert!(!desk.uses().asks_for_a_server(&project, false, &[NUMBER], &said));
    let other = desk.session_after("Б", 1, vec![NUMBER], said);
    refused(&other, other.serve(NUMBER), "said no");
    assert_eq!(desk.person.questions().len(), 2);
    assert!(!begun.exists());
}

#[test]
fn a_start_that_he_calls_off_asks_no_more_and_one_that_he_left_is_told() {
    let (desk, _) = with_asked();
    for (n, left) in [false, true].into_iter().enumerate() {
        let pressed = presses(&desk, "А");
        let asked = desk.person.question(n);
        assert!(!desk.uses().stop_asking("Б", left), "of another session");
        assert!(desk.uses().stop_asking("А", left));
        assert!(pressed.join().unwrap().is_none(), "the session is not to start");
        assert!(!desk.uses().answer(asked.number, Answer::Once));
        let gone = desk.person.until_news(
            |news| matches!(news, News::QuestionGone { number, .. } if *number == asked.number),
        );
        let News::QuestionGone { words, .. } = gone else { unreachable!() };
        assert_eq!(!words.is_empty(), left, "{words}");
    }
    assert!(!desk.uses().stop_asking("А", false), "nothing waits any more");
}

#[test]
fn the_answer_before_the_start_is_for_the_key_that_he_was_asked_about() {
    let (desk, secret) = with_asked();
    let pressed = presses(&desk, "А");
    let asked = desk.person.question(0);
    let change = NewSecret { value: Some(Hidden::new(OTHER.into())), ..NewSecret::default() };
    desk.store.change(secret, change).unwrap();
    assert!(desk.uses().answer(asked.number, Answer::Once));
    assert!(pressed.join().unwrap().unwrap().is_empty(), "he is asked when the server starts");
}

#[test]
fn what_changes_while_he_reads_the_question_does_not_start() {
    let desk = desk();
    let everybody = || desk_secrets::For::All;
    let secret = desk.store.add("К", &Hidden::new(KEY.into()), everybody(), true).unwrap();
    let script = PathBuf::from(desk.project(1).folder).join("server.mjs");
    let begun = script.with_file_name("begun");
    type Changes = fn(&Desk, &Path, i64);
    let changes: [(&str, Changes); 4] = [
        ("the script", |_, script, _| fs::write(script, "two").unwrap()),
        ("the list", |desk, _, _| drop(desk.servers.lock().unwrap().remove(&NUMBER))),
        // He has seen that one too, and it is not the one of the question.
        ("the words", |desk, _, secret| {
            keep(desk, NUMBER, server(desk, "server.mjs file=begun --all", Some(secret)));
        }),
        ("the key", |desk, _, secret| {
            let change =
                NewSecret { value: Some(Hidden::new(OTHER.into())), ..NewSecret::default() };
            desk.store.change(secret, change).unwrap();
        }),
    ];
    for (n, (what, change)) in changes.into_iter().enumerate() {
        fs::write(&script, "one").unwrap();
        keep(&desk, NUMBER, server(&desk, "server.mjs file=begun", Some(secret)));
        let talk = desk.session_with(&format!("А{n}"), 1, vec![NUMBER]);
        let run = talk.serve(NUMBER);
        let asked = desk.person.question(n);
        change(&desk, &script, secret);
        assert!(desk.uses().answer(asked.number, Answer::Once));
        refused(&talk, run, "changed since the user saw it");
        assert!(!begun.exists(), "{what}");
    }
}

#[test]
fn its_key_stays_for_the_session_after_the_lock_and_an_old_one_does_not() {
    let desk = with("", Some("К"));
    let secret = desk.store.list().unwrap()[0].number;
    let password = Hidden::new("четири къси думи тук".into());
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let cheap = desk.store.clone().with_cost(Cost { memory: 64, rounds: 1, lanes: 1 });
    cheap.set_password(&password, &password).unwrap();
    assert_eq!(desk.uses().staying(), [secret].into(), "the page of the lock can say it");
    let run = talk.serve(NUMBER);
    assert!(answer(&talk, run, "key").contains("[К]"));
    assert!(desk.person.questions().is_empty());

    // For one that begins while they are locked he is asked, and opens them with his answer.
    let late = desk.session_with("Б", 1, vec![NUMBER]);
    let run = late.serve(NUMBER);
    let asked = desk.person.question(0);
    desk.store.unlock(&password).unwrap();
    assert!(desk.uses().answer(asked.number, Answer::Once));
    assert!(answer(&late, run, "key").contains("[К]"));

    let change = NewSecret { value: Some(Hidden::new(OTHER.into())), ..NewSecret::default() };
    desk.store.change(secret, change).unwrap();
    desk.store.lock_now();
    // Nobody has told of the change: the old value goes to no server all the same.
    let run = talk.serve(NUMBER);
    // He says yes and does not open them.
    assert!(desk.uses().answer(desk.person.question(1).number, Answer::Once));
    refused(&talk, run, "the secrets are locked");
    assert!(!desk.uses().staying().is_empty());
    desk.uses().store_changed();
    assert!(desk.uses().staying().is_empty(), "and is not kept");
}

#[test]
fn he_is_not_asked_for_the_key_of_one_that_would_not_start() {
    let (desk, secret) = with_asked();
    let script = PathBuf::from(desk.project(1).folder).join("server.mjs");
    fs::write(&script, "one").unwrap();
    keep(&desk, NUMBER, server(&desk, "server.mjs", Some(secret)));
    fs::write(&script, "two").unwrap();
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    refused(&talk, talk.serve(NUMBER), "changed since the user saw it");
    assert!(desk.person.questions().is_empty());
}

#[test]
fn it_starts_in_the_project_only_when_he_has_said_so() {
    let desk = desk();
    keep(&desk, NUMBER, McpServer { in_project: true, ..server(&desk, "", None) });
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    let run = talk.serve(NUMBER);
    let folder: PathBuf = serde_json::from_str(&answer(&talk, run, "folder")).unwrap();
    assert_eq!(folder, PathBuf::from(desk.project(1).folder));
}

#[test]
fn another_program_does_not_speak_with_it_in_place_of_ours() {
    let desk = with("file=begun", Some("К"));
    let talk = desk.session_with("А", 1, vec![NUMBER]);
    // The client starts it by itself, as it does a server of the project: nobody stands between.
    let run = talk.order(json!({
        "program": STAND_IN, "arguments": ["speaks", NUMBER.to_string()],
    }));
    refused(&talk, run, "only the client starts an MCP server");
    assert!(!PathBuf::from(desk.project(1).folder).join("begun").exists());
    // A copy with our name is not ours either.
    let copy = desk.root.join("desk-mcp.exe");
    fs::copy(STAND_IN, &copy).unwrap();
    let run = talk.order(json!({ "program": copy, "arguments": ["speaks", NUMBER.to_string()] }));
    refused(&talk, run, "only the client starts an MCP server");
    assert!(desk.uses().servers().is_empty());
}

#[test]
fn one_that_is_not_so_any_more_is_ended_at_once() {
    type Changes = fn(&Desk, i64);
    let changes: [(&str, &str, Changes); 5] = [
        ("removed", "махнат от списъка", |desk, _| {
            desk.servers.lock().unwrap().remove(&NUMBER);
            desk.uses().servers_changed();
        }),
        ("changed", "е променен в списъка", |desk, secret| {
            keep(desk, NUMBER, server(desk, "stays --all", Some(secret)));
            desk.uses().servers_changed();
        }),
        ("another key", "Ключът на MCP сървъра", |desk, secret| {
            let change =
                NewSecret { value: Some(Hidden::new(OTHER.into())), ..NewSecret::default() };
            desk.store.change(secret, change).unwrap();
            desk.uses().store_changed();
        }),
        ("no key", "Ключът на MCP сървъра", |desk, secret| {
            desk.store.remove(secret).unwrap();
            desk.uses().store_changed();
        }),
        ("not for this project", "Ключът на MCP сървъра", |desk, secret| {
            let projects = Some(desk_secrets::For::Chosen(vec![desk.project(2)]));
            desk.store.change(secret, NewSecret { projects, ..NewSecret::default() }).unwrap();
            desk.uses().store_changed();
        }),
    ];
    for (what, words, change) in changes {
        let desk = with("stays file=begun", Some("К"));
        let secret = desk.store.list().unwrap()[0].number;
        let talk = desk.session_with("А", 1, vec![NUMBER]);
        let run = talk.serve(NUMBER);
        assert_eq!(answer(&talk, run, "hello"), "hello");
        // Nothing has changed yet, so nothing ends.
        desk.uses().servers_changed();
        desk.uses().store_changed();
        assert_eq!(answer(&talk, run, "still"), "still", "{what}");
        change(&desk, secret);
        // Told once, also when more is changed before it has ended.
        desk.uses().servers_changed();
        desk.uses().store_changed();
        // What the server itself has printed stands before it.
        let end = talk.result(run);
        assert_eq!(end.code, i64::from(REFUSED), "{what}");
        let why = "desk-mcp: the user removed or changed this MCP server or its key";
        assert!(end.errors.contains(why), "{what}: {}", end.errors);
        assert!(is_gone(&PathBuf::from(desk.project(1).folder).join("begun")), "{what}");
        assert!(desk.uses().servers().is_empty());
        desk.person.until_news(|news| {
            matches!(news, News::Refused { session, words: said }
                if session == "А" && said.contains(words) && said.contains("Сесия А"))
        });
        let told = desk.person.news();
        let told = told.iter().filter(|news| matches!(news, News::Refused { .. })).count();
        assert_eq!(told, 1, "{what}");
        let last = desk.written().pop().unwrap().what;
        assert!(matches!(last, What::Ended { how: How::ServerChanged, .. }), "{what}: {last:?}");
    }
}
