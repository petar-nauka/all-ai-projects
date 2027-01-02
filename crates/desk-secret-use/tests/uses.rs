//! The whole way: a session in a job, `desk-secret`, the pipe, the question, the command.
mod common;

use common::{
    COMMAND, DESK_SECRET, Desk, KEY, OTHER, STAND_IN, Talk, beats as beats_in, desk,
    desk_that_waits, is_gone, until,
};
use desk_secret_use::{Allowed, Answer, How, LARGEST_OUTPUT, News, Session, What};
use desk_secrets::{Change, For, Hidden, Project};
use desk_words::name;
use serde_json::{Value, json};
use std::fs;
use std::process::Command;
use std::time::Duration;

/// The words with which a question went away by itself.
fn gone(desk: &Desk, question: u64) -> String {
    let its = |n: &News| matches!(n, News::QuestionGone { number, .. } if *number == question);
    let News::QuestionGone { session, words, .. } = desk.person.until_news(its) else { panic!() };
    assert_eq!(
        Some(session),
        desk.person.questions().iter().find(|q| q.number == question).map(|q| q.session.clone())
    );
    words
}

/// Only for these projects.
fn only(projects: &[Project]) -> Change {
    Change { projects: Some(For::Chosen(projects.to_vec())), ..Change::default() }
}

/// For `stand-in is`: the command had the right value, and nobody prints it.
fn sum(value: &str) -> String {
    value.bytes().map(u64::from).sum::<u64>().to_string()
}

#[test]
fn a_command_gets_the_value_and_the_session_does_not() {
    let desk = desk();
    let number = desk.secret("Ключ за магазина", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once; 4]);

    assert_eq!(talk.with("Ключ за магазина", &["is", "SHOP_KEY", &sum(KEY)]).output, "true\n");

    let said = talk.with(&number.to_string(), &["say", "SHOP_KEY"]);
    let hidden = "[Ключ за магазина]";
    assert_eq!(
        said.output,
        format!(
            "plain {hidden}\njson {{\"key\":\"{hidden}\"}}\ndigits {hidden}\nlines {hidden}\ncolour {hidden}\x1b[0m end\n"
        )
    );
    assert_eq!((said.errors, said.code), (format!("error {hidden}!\n"), 0));

    let slowly = talk.with("Ключ за магазина", &["slowly", "SHOP_KEY"]);
    assert_eq!(slowly.output, format!("<{hidden}>"));
    assert_eq!(talk.with("Ключ за магазина", &["exit", "41"]).code, 41);
}

#[test]
fn he_sees_the_whole_command() {
    let desk = desk();
    let number = desk.secret("Ключ за магазина", KEY, 1);
    let talk = desk.session("А", 1);
    fs::write(talk.folder.join("check.mjs"), "made up").unwrap();
    desk.person.will_say(&[Answer::Once]);
    talk.with("Ключ за магазина", &["arguments", "check.mjs", "a b\nc", "sh\u{43e}p"]);

    let question = desk.person.question(0);
    assert_eq!(question.session, "А");
    assert_eq!(question.title, "Сесия „Сесия А“ иска да ползва „Ключ за магазина“");
    assert_eq!(
        (question.project.as_str(), question.folder.as_str()),
        ("Проект 1", talk.folder.to_str().unwrap())
    );
    let words: Vec<String> =
        question.command.iter().map(|w| w.iter().map(|p| p.text.as_str()).collect()).collect();
    assert!(words[0].eq_ignore_ascii_case(&STAND_IN.replace('/', "\\")), "{}", words[0]);
    assert_eq!(words[1..], ["arguments", "check.mjs", "a b⏎c", "sh\u{43e}p"]);
    assert!(question.command[4][0].mixed && question.code && !question.until_the_end);
    assert_eq!(question.signs, words.join(" ").chars().count());
    // The stand-in itself may stand there too: it was built a moment ago.
    assert_eq!(question.files.last().unwrap(), "check.mjs: променен преди по-малко от минута");
    assert_eq!(question.warnings.len(), 4);
    let may = "Командата получава тайната и може да я прати навън или да я запише във файл. Разреши само ако знаеш какво прави.";
    assert_eq!(question.warnings[1], may);

    let [start, end] = &desk.written()[..] else { panic!("not two lines") };
    assert_eq!((start.number, start.what.clone()), (question.number, What::Started(Allowed::Once)));
    assert_eq!((start.secrets[0].number, start.secrets[0].variable.as_str()), (number, "SHOP_KEY"));
    assert_eq!(start.command[1..], ["arguments", "check.mjs", "a b\nc", "sh\u{43e}p"]);
    assert_eq!((start.session_name.as_str(), start.project), ("Сесия А", 1));
    assert!(matches!(end.what, What::Ended { how: How::Exit(0), .. }) && end.command.is_empty());
    assert_eq!(end.number, question.number);
}

#[test]
fn arguments_folder_and_input_are_as_they_should_be() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once; 9]);
    let list = [
        "arguments",
        "",
        "a b",
        "\"q\" \\\"",
        r"C:\d\",
        r"C:\my d\",
        "ред\nдва",
        "%PATH%",
        "$x `y`",
        "*.md",
    ];
    let done = talk.with("К", &list);
    assert_eq!(serde_json::from_str::<Vec<String>>(&done.output).unwrap(), list[1..]);
    assert_eq!(talk.with("К", &["reads"]).output, "0 bytes\n");

    let inner = talk.folder.join("вътре");
    fs::create_dir(&inner).unwrap();
    let order = json!({ "program": DESK_SECRET, "folder": inner,
        "arguments": ["run", "--as", "A=К", "--", COMMAND, "folder"] });
    let done = talk.result(talk.order(order));
    let folder = talk.folder.display();
    assert_eq!(done.output, format!("{folder}\n"));
    assert_eq!(done.errors, format!("desk-secret: the command runs in {folder}\n"));
}

#[test]
fn a_command_gets_the_variables_of_the_window_and_not_of_the_asker() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    desk.secret("Л", OTHER, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once]);
    let done = talk.run(&["run", "--as", "ONE=К", "--as", "TWO=Л", "--", COMMAND, "variables"]);
    let names: Vec<String> = serde_json::from_str(&done.output).unwrap();
    for name in ["ONE", "TWO", "PATH", "SYSTEMROOT"] {
        assert!(names.iter().any(|n| n == name), "{name}");
    }
    for name in ["PROJECT_DESK_SESSION", "NODE_OPTIONS", "CLAUDE_CONFIG_DIR"] {
        assert!(!names.iter().any(|n| n == name), "{name}");
    }
    assert_eq!(desk.person.question(0).title, "Сесия „Сесия А“ иска да ползва „К“ и „Л“");
}

#[test]
fn a_batch_file_runs_and_takes_no_program_from_the_project() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let tools = desk.root.join("tools");
    // As `npm.cmd` does: by a bare name, and `cmd.exe` would look in the project first.
    fs::write(tools.join("npm.cmd"), "@echo off\r\ntool %*\r\nexit /b %ERRORLEVEL%\r\n").unwrap();
    fs::copy(STAND_IN, tools.join("tool.exe")).unwrap();
    fs::write(talk.folder.join("tool.exe"), "planted").unwrap();
    fs::write(talk.folder.join("npm.cmd"), "@echo planted").unwrap();
    desk.person.will_say(&[Answer::Once; 3]);
    let run = |rest: &[&str]| talk.run(&[&["run", "--as", "K=К", "--", "npm"], rest].concat());
    let list = ["run", "Цена 1", "--a=b;c", r"C:\d d\", ""];
    let done = run(&[&["arguments"], &list[..]].concat());
    assert_eq!(serde_json::from_str::<Vec<String>>(&done.output).unwrap(), list, "{done:?}");
    assert_eq!(run(&["exit", "5"]).code, 5);
    let refused = run(&["arguments", "a&calc"]);
    assert_eq!(
        refused.errors,
        "desk-secret: these signs are not allowed for a .cmd or .bat program: &\n"
    );
}

#[test]
fn the_list_has_only_the_names_of_the_own_project() {
    let desk = desk();
    let one = desk.secret("Ключ за магазина", KEY, 1);
    let two = desk.secret("Парола", OTHER, 1);
    desk.secret("Чужда тайна", OTHER, 2);
    let (address, note) = (Some("https://shop.example.com".into()), Some("за магазина".into()));
    desk.store.change(two, Change { ask: Some(true), address, note, ..Change::default() }).unwrap();
    let done = desk.session("А", 1).run(&["list"]);
    assert_eq!(
        done.output,
        format!(
            "{one}  Ключ за магазина\n{two}  Парола at \"https://shop.example.com\": \"за магазина\"  (the user is asked each time)\n"
        )
    );
    let empty = desk.session("В", 3).run(&["list"]);
    assert_eq!((empty.output.lines().count(), empty.code), (1, 0));
    assert!(desk.person.questions().is_empty());
}

/// Without a full path nobody could say which files are of the project.
#[test]
fn a_session_needs_a_full_path() {
    let desk = desk();
    let talk = desk.session("А", 1);
    let own = talk.folder.to_str().unwrap();
    let long = format!(r"\\?\{own}");
    for (folder, good) in [
        (".", false),
        ("Магазин", false),
        ("C:Магазин", false),
        (long.as_str(), false),
        (own, true),
    ] {
        let session = Session {
            id: "Б".into(),
            name: "Б".into(),
            project: desk.project(1),
            project_name: "Б".into(),
            folder: folder.into(),
            first: talk.number(),
            group: talk.job.clone(),
            helpers: true,
            names: false,
            codex: false,
            servers: vec![],
            marks: vec![],
            keys: vec![],
        };
        let word = desk.uses().word().unwrap();
        assert_eq!(desk.uses().begin(&word, session).is_ok(), good, "{folder}");
    }
}

#[test]
fn a_stranger_with_the_right_word_gets_nothing() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let other = desk.session("Б", 2);
    let (name, word) = (desk_secret_use::VARIABLE, talk.word.as_str());
    let refused = concat!("desk-secret: this is not a running session of \"", name!(), "\"\n");

    // A program outside of every session, with the word of one.
    for arguments in [&["list"][..], &["run", "--as", "A=К", "--", COMMAND, "say", "A"]] {
        let done = Command::new(DESK_SECRET).args(arguments).env(name, word).output().unwrap();
        assert_eq!(
            (done.status.code(), String::from_utf8_lossy(&done.stderr).as_ref()),
            (Some(125), refused)
        );
    }
    // The word of one session in another.
    let order =
        json!({ "program": DESK_SECRET, "arguments": ["list"], "variables": { name: word } });
    assert_eq!(other.result(other.order(order)).errors, refused);
    // A word that nobody has.
    let guess = format!("{} {}", word.split(' ').next().unwrap(), "0".repeat(32));
    let order =
        json!({ "program": DESK_SECRET, "arguments": ["list"], "variables": { name: guess } });
    assert_eq!(talk.result(talk.order(order)).errors, refused);
    // After its end the word is worth nothing, although the programs still run.
    desk.uses().end("А");
    assert_eq!(talk.run(&["list"]).errors, refused);
    assert!(desk.person.questions().is_empty() && desk.written().is_empty());

    let done = Command::new(DESK_SECRET).arg("list").env_remove(name).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&done.stderr),
        concat!(
            "desk-secret: not started from \"",
            name!(),
            "\", or the program that ran this command took PROJECT_DESK_SESSION out of its variables; without it no secret can be asked for\n"
        )
    );
}

#[test]
fn a_session_of_another_project_does_not_learn_that_there_is_a_secret() {
    let desk = desk();
    let number = desk.secret("Ключ за магазина", KEY, 1);
    let other = desk.session("Б", 2);
    let there = other.with("Ключ за магазина", &["say", "SHOP_KEY"]);
    let not_there = other.with("Няма такава", &["say", "SHOP_KEY"]);
    assert_eq!(there.errors.replace("Ключ за магазина", "Няма такава"), not_there.errors);
    assert_eq!((there.code, there.output.as_str()), (125, ""));
    assert!(other.with(&number.to_string(), &["exit", "0"]).errors.contains("no secret"));
    assert!(desk.person.questions().is_empty());
    let News::Refused { words, .. } = desk.person.news().remove(0) else { panic!() };
    assert_eq!(
        words,
        "Сесия „Сесия Б“ поиска „Ключ за магазина“. За този проект няма такава тайна."
    );
}

#[test]
fn a_request_through_a_second_client_or_a_broken_line_is_refused() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    // The same program as the session's own once more between the two, as the service of Claude
    // Code would stand there.
    let order = json!({ "program": STAND_IN, "arguments": ["after", "0", DESK_SECRET, "list"] });
    let done = talk.result(talk.order(order));
    assert!(done.errors.contains("a second Claude Code, Codex or OpenCode"), "{done:?}");
    // The program that started the asker's parent is gone.
    let order = json!({ "program": STAND_IN,
        "arguments": ["starts", STAND_IN, "after", "400", DESK_SECRET, "list"] });
    let done = talk.result(talk.order(order));
    assert!(done.errors.contains("has ended; run it directly"), "{done:?}");
    assert!(matches!(&desk.person.news()[..], [News::Refused { .. }, News::Refused { .. }]));
    assert_eq!(talk.run(&["list"]).code, 0);
}

/// The line of programs as it was seen with the real 2.6.7. The stand-in plays all of them under their names.
#[test]
fn a_command_of_opencode_asks_through_its_server_and_one_of_a_second_opencode_does_not() {
    let mut desk = desk();
    desk.secret("К", KEY, 1);
    let named = |folder: &str, name: &str| {
        let file = desk.root.join(folder).join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::copy(STAND_IN, &file).unwrap();
        file.to_str().unwrap().to_owned()
    };
    let own = named("programs", "opencode.exe");
    let pty = named("programs", "opencode-pty.exe");
    let planted = named("elsewhere", "opencode.exe");
    desk.client = own.clone().into();
    let talk = desk.session("А", 1);
    let through = |programs: &[&str], last: &[&str]| {
        let mut words: Vec<&str> = programs.iter().flat_map(|one| [*one, "after", "0"]).collect();
        words.extend(last);
        talk.result(talk.order(json!({ "program": words[0], "arguments": words[1..] })))
    };
    desk.person.will_say(&[Answer::Once]);
    let run = [DESK_SECRET, "run", "--as", "SHOP_KEY=К", "--", COMMAND, "say", "SHOP_KEY"];
    let done = through(&[&own, &pty], &run);
    assert!(done.code == 0 && done.output.contains("plain [К]"), "{done:?}");
    assert!(!done.output.contains(KEY));
    for line in [&[&*own, &pty, &own][..], &[&own, &own, &pty], &[&planted, &pty], &[&pty, &own]] {
        let done = through(line, &run);
        assert!(
            done.errors.contains("a second Claude Code, Codex or OpenCode"),
            "{line:?} {done:?}"
        );
        assert_eq!((done.code, done.output.as_str()), (125, ""));
    }
    assert_eq!(desk.person.questions().len(), 1);
}

#[test]
fn a_command_to_another_address_than_his_is_said_in_the_question() {
    let desk = desk();
    let talk = desk.session("А", 1);
    let own = ("https://n8n.example.com", "");
    let with = |name: &str, address| {
        let value = Hidden::new(KEY.into());
        desk.store.add_told(name, address, &value, For::All, false).unwrap();
    };
    with("n8n", own);
    with("Без адрес", ("", "за n8n"));
    let asks = |names: &[&str], words: &[&str]| {
        let place = desk.person.questions().len();
        desk.person.will_say(&[Answer::Once]);
        let names: Vec<_> = names.iter().enumerate().map(|(n, k)| format!("K{n}={k}")).collect();
        let mut all = vec!["run"];
        all.extend(names.iter().flat_map(|one| ["--as", one]));
        all.extend(["--", COMMAND, "arguments"]);
        all.extend(words);
        assert_eq!(talk.run(&all).code, 0);
        desk.person.question(place).warnings
    };
    let line = "Командата сочи към other.example, а при тайната е записан адрес n8n.example.com.";
    let other = asks(&["n8n"], &["https://other.example/api"]);
    assert_eq!(other[0], line);
    // His own server is the first one that stands in the field.
    with("С връщане", ("https://n8n.example.com/?next=https://other.example", ""));
    assert_eq!(asks(&["С връщане"], &["https://other.example/api"])[0], line);
    // One of the two goes elsewhere.
    let both = ["https://n8n.example.com/a", "https://other.example/b"];
    assert_eq!(asks(&["n8n"], &both)[0], line);
    // The rest stands as before.
    let plain = asks(&["n8n"], &["https://n8n.example.com/api"]);
    assert_eq!(other[1..], plain[..]);
    assert_eq!(asks(&["n8n"], &["no address"]), plain);
    assert_eq!(asks(&["Без адрес"], &["https://other.example"]), plain);
    let two = asks(&["n8n", "Без адрес"], &["https://other.example"]);
    assert!(!two.iter().any(|one| one.contains("сочи към")), "{two:?}");
}

#[test]
fn what_cannot_be_given_is_refused_without_a_question() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    desk.secret("Къса", "1234567", 1);
    let talk = desk.session("А", 1);
    for (arguments, words) in [
        (&["run", "--as", "PATH=К", "--", COMMAND][..], "a secret cannot be put in PATH"),
        (&["run", "--as", "CLAUDE_X=К", "--", COMMAND], "a secret cannot be put in CLAUDE_X"),
        (&["run", "--as", "A=К", "--as", "a=К", "--", COMMAND], "a secret cannot be put in a"),
        (
            &["run", "--as", "A=Къса", "--", COMMAND],
            "\"Къса\" is too short to be hidden in the output",
        ),
        (&["run", "--as", "A=К", "--", "nothing"], "program not found in PATH: nothing"),
        (
            &["run", "--as", "A=К", "--", COMMAND, "a\u{202e}b"],
            "the command cannot be shown to the user: hidden sign U+202E",
        ),
    ] {
        let done = talk.run(arguments);
        assert_eq!((done.errors, done.code), (format!("desk-secret: {words}\n"), 125));
    }
    assert!(desk.person.questions().is_empty() && desk.written().is_empty());
    let news = format!("{:?}", desk.person.news());
    assert!(news.contains("скрит знак U+202E") && news.contains("„Къса“ е под 8 знака"), "{news}");
}

#[test]
fn after_a_no_the_same_command_is_not_asked_again() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::No, Answer::Once]);
    for _ in 0..2 {
        let done = talk.with("К", &["exit", "0"]);
        assert_eq!(
            done.errors,
            "desk-secret: the user said no; do not ask again, talk to the user\n"
        );
        assert_eq!((done.code, done.output.as_str()), (125, ""));
    }
    assert_eq!(desk.person.questions().len(), 1);
    assert_eq!(talk.with("К", &["exit", "3"]).code, 3);
    let written = desk.written();
    assert_eq!(written.len(), 3);
    assert_eq!(written[0].what, What::SaidNo);
}

#[test]
fn nobody_who_answers_is_a_no_and_the_question_goes_away() {
    let desk = desk_that_waits(Duration::from_millis(300));
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let done = talk.with("К", &["say", "SHOP_KEY"]);
    assert_eq!(
        (done.errors.as_str(), done.code),
        ("desk-secret: nobody answered in time; talk to the user\n", 125)
    );
    let number = desk.person.question(0).number;
    assert_eq!(gone(&desk, number), "Сесия „Сесия А“ поиска тайна и не дочака отговор.");
    assert!(!desk.uses().answer(number, Answer::Once));
    assert_eq!(desk.written()[0].what, What::NobodyAnswered);
    // It was no "no": the same command may ask again.
    talk.with("К", &["say", "SHOP_KEY"]);
    assert_eq!(desk.person.questions().len(), 2);
}

#[test]
fn three_in_a_row_without_a_yes_close_a_session_until_he_opens_it() {
    let desk = desk_that_waits(Duration::from_millis(200));
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    // A "yes" in between begins the count anew.
    desk.person.will_say(&[Answer::No, Answer::No, Answer::Once, Answer::No, Answer::No]);
    for code in ["1", "2", "3", "4", "5"] {
        talk.with("К", &["exit", code]);
    }
    assert!(!desk.person.news().iter().any(|n| matches!(n, News::MayNotAsk { .. })));
    // The third is one that nobody answers.
    talk.with("К", &["exit", "6"]);
    let News::MayNotAsk { words, .. } =
        desk.person.until_news(|n| matches!(n, News::MayNotAsk { .. }))
    else {
        panic!()
    };
    assert_eq!(
        words,
        "Три поредни въпроса на сесия „Сесия А“ останаха без „да“. Тя вече не може да пита за тайни."
    );
    let done = talk.with("К", &["exit", "7"]);
    assert!(done.errors.contains("may not ask until the user allows it"), "{done:?}");
    assert_eq!(desk.person.questions().len(), 6);
    // Another session is not touched by it.
    desk.person.will_say(&[Answer::Once, Answer::Once]);
    assert_eq!(desk.session("Б", 1).with("К", &["exit", "7"]).code, 7);

    desk.uses().let_ask_again("А");
    assert_eq!(talk.with("К", &["exit", "1"]).code, 1);
}

#[test]
fn a_session_that_asks_and_goes_away_again_and_again_is_closed_too() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    for place in 0..3 {
        let run = talk.begin_with("К", &["exit", &place.to_string()]);
        let number = desk.person.question(place).number;
        talk.stop(run);
        assert_eq!(gone(&desk, number), "Сесия „Сесия А“ спря да чака отговора ти.");
    }
    desk.person.until_news(|n| matches!(n, News::MayNotAsk { .. }));
    assert!(talk.with("К", &["exit", "4"]).errors.contains("may not ask"));
}

#[test]
fn until_the_end_of_the_session_each_use_is_told_and_the_yes_can_be_taken_back() {
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    let other = desk.secret("Л", OTHER, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::UntilTheEnd]);
    assert_eq!(talk.with("К", &["exit", "1"]).code, 1);
    assert_eq!(desk.uses().allowed("А"), [number]);
    assert_eq!(talk.with("К", &["exit", "2"]).code, 2);
    assert_eq!(desk.person.questions().len(), 1);

    let told: Vec<_> = desk
        .person
        .news()
        .into_iter()
        .filter_map(|n| match n {
            News::Started(this) => Some(this),
            _ => None,
        })
        .collect();
    assert_eq!((told[0].not_asked, told[1].not_asked), (false, true));
    let words: Vec<_> = told[1].command[1..].iter().map(|w| w[0].text.as_str()).collect();
    assert_eq!((words, told[1].title.as_str()), (vec!["exit", "2"], "Сесия „Сесия А“ ползва „К“"));
    assert_eq!(desk.written()[2].what, What::Started(Allowed::Earlier));

    // Not for another secret, not in another session, and not for code.
    desk.person.will_say(&[Answer::Once; 3]);
    talk.with(&other.to_string(), &["exit", "2"]);
    desk.session("Б", 1).with("К", &["exit", "2"]);
    talk.with("К", &["arguments", "a; b"]);
    assert_eq!(desk.person.questions().len(), 4);
    assert!(!desk.person.question(3).until_the_end);

    assert!(desk.uses().take_back("А", number) && !desk.uses().take_back("А", number));
    desk.person.will_say(&[Answer::No]);
    assert_eq!(talk.with("К", &["exit", "2"]).code, 125);
    assert_eq!(desk.person.questions().len(), 5);
}

#[test]
fn a_secret_for_all_projects_is_asked_for_in_each_of_them() {
    let desk = desk();
    let number = desk.store.add("Общ", &Hidden::new(KEY.into()), For::All, false).unwrap();
    let first = desk.session("А", 1);
    desk.person.will_say(&[Answer::UntilTheEnd]);
    assert_eq!(first.with("Общ", &["exit", "1"]).code, 1);
    assert_eq!(first.with("Общ", &["exit", "2"]).code, 2);
    assert_eq!(desk.person.questions().len(), 1);

    // A project that was not there when he kept the key. The "yes" of the other session is not its.
    let later = desk.session("Б", 7);
    assert_eq!(later.run(&["list"]).output, format!("{number}  Общ\n"));
    desk.person.will_say(&[Answer::No]);
    assert_eq!(later.with("Общ", &["exit", "2"]).code, 125);
    assert_eq!(desk.person.question(1).project, "Проект 7");
    assert_eq!(desk.person.question(1).title, "Сесия „Сесия Б“ иска да ползва „Общ“");
    desk.person.will_say(&[Answer::Once]);
    assert_eq!(later.with("Общ", &["exit", "3"]).code, 3);
    assert_eq!(desk.person.questions().len(), 3);
}

#[test]
fn a_yes_until_the_end_goes_with_the_project() {
    let desk = desk();
    let number = desk.store.add("Общ", &Hidden::new(KEY.into()), For::All, false).unwrap();
    let (stays, goes) = (desk.session("А", 1), desk.session("Б", 2));
    desk.person.will_say(&[Answer::UntilTheEnd; 2]);
    stays.with("Общ", &["exit", "1"]);
    goes.with("Общ", &["exit", "1"]);
    assert_eq!([desk.uses().allowed("А"), desk.uses().allowed("Б")], [[number], [number]]);

    let own = desk.project(1);
    desk.store.change(number, only(std::slice::from_ref(&own))).unwrap();
    desk.uses().store_changed();
    assert_eq!(desk.uses().allowed("А"), [number]);
    assert!(desk.uses().allowed("Б").is_empty());
    assert!(goes.with("Общ", &["exit", "1"]).errors.contains("no secret"));
    assert_eq!(stays.with("Общ", &["exit", "2"]).code, 2);
    assert_eq!(desk.person.questions().len(), 2);

    // For all again: what he said before is not said any more.
    let all = Change { projects: Some(For::All), ..Change::default() };
    desk.store.change(number, all).unwrap();
    desk.uses().store_changed();
    desk.person.will_say(&[Answer::No]);
    assert_eq!(goes.with("Общ", &["exit", "2"]).code, 125);
    assert_eq!(desk.person.questions().len(), 3);

    desk.store.remove(number).unwrap();
    desk.uses().store_changed();
    assert!(desk.uses().allowed("А").is_empty());
}

#[test]
fn a_yes_until_the_end_for_a_secret_that_went_while_he_read_is_none() {
    let desk = desk();
    let number = desk.store.add("Общ", &Hidden::new(KEY.into()), For::All, false).unwrap();
    let talk = desk.session("А", 1);
    let run = talk.begin_with("Общ", &["exit", "1"]);
    let question = desk.person.question(0).number;
    desk.store.change(number, only(&[])).unwrap();
    desk.uses().store_changed();
    desk.uses().answer(question, Answer::UntilTheEnd);
    assert!(talk.result(run).errors.contains("no secret"));
    assert!(desk.uses().allowed("А").is_empty());
}

#[test]
fn a_secret_with_a_question_each_time_has_no_second_answer() {
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    desk.store.change(number, Change { ask: Some(true), ..Change::default() }).unwrap();
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::UntilTheEnd, Answer::Once]);
    assert_eq!(talk.with("К", &["exit", "1"]).code, 1);
    assert!(!desk.person.question(0).until_the_end && desk.uses().allowed("А").is_empty());
    talk.with("К", &["exit", "1"]);
    assert_eq!(desk.person.questions().len(), 2);

    // Also when he turns it on after a "yes" until the end.
    desk.store.change(number, Change { ask: Some(false), ..Change::default() }).unwrap();
    desk.person.will_say(&[Answer::UntilTheEnd, Answer::Once]);
    talk.with("К", &["exit", "1"]);
    desk.store.change(number, Change { ask: Some(true), ..Change::default() }).unwrap();
    talk.with("К", &["exit", "1"]);
    assert_eq!(desk.person.questions().len(), 4);
}

/// What „Тайни“ says beside the tick, held to what happens here.
#[test]
fn the_tick_of_a_secret_does_what_its_form_says() {
    let form = include_str!("../../../panels/secrets/src/words.ts");
    let says = |words: &str| assert!(form.contains(words), "the form no longer says: {words}");
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    let ticked = desk.secret("Л", OTHER, 1);
    desk.store.change(ticked, Change { ask: Some(true), ..Change::default() }).unwrap();
    let talk = desk.session("А", 1);
    let asked = |secret: &str, command: &[&str]| {
        let before = desk.person.questions().len();
        talk.with(secret, command);
        desk.person.questions()[before..].iter().map(|q| q.until_the_end).collect::<Vec<_>>()
    };

    says("С отметка програмата пита за всяка команда.");
    desk.person.will_say(&[Answer::UntilTheEnd; 2]);
    assert_eq!([asked("Л", &["exit", "1"]), asked("Л", &["exit", "1"])], [[false], [false]]);

    says("Без нея също пита, но въпросът има и „До края на сесията“:");
    desk.person.will_say(&[Answer::Once, Answer::UntilTheEnd]);
    assert_eq!([asked("К", &["exit", "1"]), asked("К", &["exit", "1"])], [[true], [true]]);

    says("избереш ли го, тази сесия повече не пита за тайната,");
    assert_eq!(desk.uses().allowed("А"), [number]);
    assert!(asked("К", &["exit", "1"]).is_empty() && asked("К", &["exit", "2"]).is_empty());

    says("освен когато командата е написан код.");
    desk.person.will_say(&[Answer::Once]);
    assert_eq!(asked("К", &["arguments", "a; b"]), [false]);
}

#[test]
fn one_question_at_a_time_and_three_that_wait() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let all: Vec<u64> = (1..=5).map(|n| talk.begin_with("К", &["exit", &n.to_string()])).collect();
    until("one is refused", || all.iter().any(|n| talk.is_done(*n)));
    assert_eq!(desk.person.questions().len(), 1);
    for place in 0..4 {
        let number = desk.person.question(place).number;
        assert!(desk.uses().answer(number, Answer::Once));
    }
    let mut codes: Vec<i64> = all.iter().map(|n| talk.result(*n).code).collect();
    codes.sort();
    assert_eq!((codes.len(), codes[4]), (5, 125));
    assert!(codes[..4].iter().all(|code| (1..=5).contains(code)));
    assert_eq!(desk.person.questions().len(), 4);
}

#[test]
fn a_file_that_changes_while_he_reads_stops_the_command() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let file = talk.folder.join("check.mjs");
    fs::write(&file, "as he saw it").unwrap();
    let run = talk.begin_with("К", &["arguments", "check.mjs"]);
    let number = desk.person.question(0).number;
    fs::write(&file, "as it is now").unwrap();
    desk.uses().answer(number, Answer::Once);
    let done = talk.result(run);
    assert_eq!(
        done.errors,
        "desk-secret: check.mjs changed while the user was reading; ask again\n"
    );
    assert!(done.output.is_empty());
    let News::Refused { words, .. } = &desk.person.news()[0] else { panic!() };
    assert_eq!(words, "check.mjs се промени, докато четеше. Командата не е пусната.");
    assert_eq!(desk.written().len(), 1);
    let why = "check.mjs се промени, докато четеше";
    assert_eq!(desk.written()[0].what, What::NotStarted(why.into()));
}

#[test]
fn a_named_file_cannot_be_written_while_the_command_runs() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let file = talk.folder.join("out.txt");
    fs::write(&file, "before").unwrap();
    desk.person.will_say(&[Answer::Once; 2]);
    let done = talk.with("К", &["writes", "out.txt"]);
    assert_eq!(
        (done.output.as_str(), fs::read_to_string(&file).unwrap().as_str()),
        ("written: false\n", "before")
    );
    assert_eq!(talk.with("К", &["writes", "new.txt"]).output, "written: true\n");
    fs::write(&file, "after").unwrap();
}

#[test]
fn what_a_command_started_ends_with_it() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let beats = desk.root.join("beats");
    desk.person.will_say(&[Answer::Once]);
    let done = talk.with("К", &["leaves", beats.to_str().unwrap()]);
    assert!(done.output.contains("left") && done.output.contains("beat"), "{done:?}");
    assert_eq!(done.code, 0);
    assert!(is_gone(&beats));
}

#[test]
fn he_the_session_and_the_asker_can_each_end_a_command() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once; 3]);
    let beating = |name: &str| {
        let file = desk.root.join(name);
        let run = talk.begin_with("К", &["beats", file.to_str().unwrap()]);
        until("it runs", || beats_in(&file) && !desk.uses().running().is_empty());
        (file, run)
    };
    let how = |place: usize| match &desk.written()[place * 2 + 1].what {
        What::Ended { how, .. } => *how,
        other => panic!("{other:?}"),
    };

    let (file, run) = beating("one");
    let running = desk.uses().running();
    let groups = desk.uses().groups();
    assert_eq!((groups.len(), &*groups[0].session, groups[0].number), (1, "А", running[0].number));
    assert!(!groups[0].members.is_empty() && !groups[0].members.contains(&std::process::id()));
    assert!(desk.uses().stop(running[0].number));
    let done = talk.result(run);
    assert_eq!(done.code, 125);
    assert!(done.errors.ends_with("desk-secret: the user stopped the command; talk to the user\n"));
    assert!(is_gone(&file) && how(0) == How::StoppedByUser);
    assert!(!desk.uses().stop(running[0].number) && desk.uses().running().is_empty());
    assert!(desk.uses().groups().is_empty());

    let (file, run) = beating("two");
    talk.stop(run);
    until("it is written", || desk.written().len() == 4);
    assert!(is_gone(&file) && how(1) == How::AskerGone);

    let (file, run) = beating("three");
    desk.uses().end("А");
    assert_eq!(talk.result(run).code, 125);
    assert!(is_gone(&file) && how(2) == How::SessionOver);
}

#[test]
fn an_earlier_run_of_a_session_ends_without_the_one_that_began_after_it() {
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    desk.person.will_say(&[Answer::UntilTheEnd; 2]);
    let beating = |talk: &Talk, name: &str| {
        let file = desk.root.join(name);
        let run = talk.begin_with("К", &["beats", file.to_str().unwrap()]);
        until("it runs", || beats_in(&file));
        (file, run)
    };
    let earlier = desk.session("А", 1);
    let (old, stops) = beating(&earlier, "old");
    // Started again in the same tab, before the window heard of the end of the first program.
    let later = desk.session("А", 1);
    let (new, goes_on) = beating(&later, "new");
    assert_eq!(desk.uses().allowed("А"), [number]);

    desk.uses().end_of(earlier.given.as_ref().unwrap());
    assert_eq!(earlier.result(stops).code, 125);
    assert!(is_gone(&old));
    assert_eq!(earlier.run(&["list"]).code, 125);
    // The later one has its command, its word and what was allowed to it.
    assert_eq!(later.with("К", &["exit", "3"]).code, 3);
    assert!(!later.is_done(goes_on) && desk.uses().running().len() == 1);
    assert_eq!(desk.person.questions().len(), 2);

    desk.uses().end_of(later.given.as_ref().unwrap());
    assert_eq!(later.result(goes_on).code, 125);
    assert!(is_gone(&new) && desk.uses().allowed("А").is_empty());
}

#[test]
fn a_question_goes_away_with_its_asker_its_session_and_the_window() {
    let mut desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let why = |place: usize| match &desk.written()[place].what {
        What::NotStarted(why) => why.clone(),
        other => panic!("{other:?}"),
    };

    let run = talk.begin_with("К", &["exit", "0"]);
    let first = desk.person.question(0).number;
    talk.stop(run);
    assert_eq!(gone(&desk, first), "Сесия „Сесия А“ спря да чака отговора ти.");
    assert!(!desk.uses().answer(first, Answer::Once));

    let run = talk.begin_with("К", &["exit", "0"]);
    let second = desk.person.question(1).number;
    // It says the name that the question had.
    desk.uses().rename("А", "Нова");
    desk.uses().end("А");
    assert_eq!(gone(&desk, second), "Сесия „Сесия А“ приключи, преди да отговориш.");
    assert_eq!(talk.result(run).code, 125);
    assert_eq!((why(0), why(1)), ("сесията спря да чака".into(), "сесията приключи".into()));

    let other = desk.session("Б", 1);
    let run = other.begin_with("К", &["exit", "0"]);
    let third = desk.person.question(2).number;
    desk.uses.take();
    assert_eq!(gone(&desk, third), concat!(name!(), " се затваря."));
    let done = other.result(run);
    assert_eq!((done.code, done.output.as_str()), (125, ""));
    let written = desk.written();
    assert_eq!(written.len(), 3);
    assert_eq!(written[2].what, What::NotStarted(concat!(name!(), " се затвори").into()));
    // Nobody is there any more.
    assert_eq!(
        other.run(&["list"]).errors,
        concat!("desk-secret: \"", name!(), "\" is not running any more\n")
    );
}

#[test]
fn a_window_that_closes_ends_the_command() {
    let mut desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once]);
    let beats = desk.root.join("beats");
    let run = talk.begin_with("К", &["beats", beats.to_str().unwrap()]);
    until("it runs", || beats_in(&beats));
    desk.uses.take();
    assert!(is_gone(&beats));
    assert_eq!(talk.result(run).code, 125);
    assert!(matches!(desk.written()[1].what, What::Ended { how: How::WindowClosed, .. }));
}

#[test]
fn a_window_that_is_killed_leaves_no_command() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let (project, beats) = (desk.project(1).folder, desk.root.join("beats"));
    let programs = std::path::Path::new(STAND_IN).parent().unwrap();
    let mut window = Command::new(STAND_IN)
        .args(["window", desk.data.to_str().unwrap(), &project, "once", "--"])
        .args(["run", "--as", "K=К", "--", COMMAND, "beats", beats.to_str().unwrap()])
        .env("PATH", programs)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    until("it runs", || beats_in(&beats));
    window.kill().unwrap();
    window.wait().unwrap();
    assert!(is_gone(&beats));
    // The line of the start is there, and it has no end.
    assert!(matches!(&desk.written()[..], [line] if line.what == What::Started(Allowed::Once)));
}

#[test]
fn more_output_than_fits_is_counted_and_the_command_goes_on() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    desk.person.will_say(&[Answer::Once]);
    let done = talk.with("К", &["much", "9"]);
    assert_eq!((done.code, done.length), (7, LARGEST_OUTPUT));
    let left: u64 = done.errors.split(' ').nth(1).unwrap().parse().unwrap();
    assert!(done.errors.ends_with("more bytes of output were left out\n"));
    let whole = 9 * 1024 * 1024 / 1051 * 1051;
    assert_eq!(left + LARGEST_OUTPUT, whole);
}

#[test]
fn without_a_record_nothing_is_started() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    // In the place of the file there is a folder.
    fs::create_dir(desk.data.join("secret-uses.jsonl")).unwrap();
    desk.person.will_say(&[Answer::Once]);
    let done = talk.with("К", &["writes", "new.txt"]);
    assert_eq!(done.errors, "desk-secret: the use could not be recorded; nothing was run\n");
    assert!(!talk.folder.join("new.txt").exists());
}

#[test]
fn a_store_that_does_not_open_is_said() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    fs::write(desk.data.join("secrets.desk"), "project-desk-secrets 1\nbroken").unwrap();
    for done in [talk.run(&["list"]), talk.with("К", &["exit", "0"])] {
        assert_eq!(done.errors, "desk-secret: the secrets cannot be opened now; tell the user\n");
    }
}

#[test]
fn a_secret_that_is_taken_from_the_project_while_he_reads_is_not_given() {
    let desk = desk();
    let number = desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    let run = talk.begin_with("К", &["say", "SHOP_KEY"]);
    let question = desk.person.question(0).number;
    desk.store.change(number, only(&[])).unwrap();
    desk.uses().answer(question, Answer::Once);
    let done = talk.result(run);
    assert!(done.errors.contains("no secret") && done.output.is_empty(), "{done:?}");
    let why = What::NotStarted("тайната вече не е за този проект".into());
    assert_eq!(desk.written()[0].what, why);
}

#[test]
fn a_program_that_windows_does_not_start_is_told_to_him() {
    let desk = desk();
    desk.secret("К", KEY, 1);
    let talk = desk.session("А", 1);
    fs::write(desk.root.join("tools").join("broken.exe"), "this is no program").unwrap();
    desk.person.will_say(&[Answer::Once]);
    let done = talk.run(&["run", "--as", "SHOP_KEY=К", "--", "broken"]);
    assert_eq!(done.errors, "desk-secret: Windows did not start the command (error 216)\n");
    let words =
        "Разрешената команда на сесия „Сесия А“ не тръгна: Windows не я пусна (грешка 216).";
    desk.person.until_news(|n| matches!(n, News::Refused { words: said, .. } if said == words));
    // The start was written before it was tried, and after it why there was none.
    let what: Vec<_> = desk.written().into_iter().map(|line| line.what).collect();
    let why = What::NotStarted("Windows не я пусна (грешка 216)".into());
    assert_eq!(what, [What::Started(Allowed::Once), why]);
}

#[test]
fn the_answers_of_the_stand_in_are_whole() {
    // The window of the stand-in, as somebody would try it by hand.
    let desk = desk();
    desk.secret("К", KEY, 1);
    let programs = std::path::Path::new(STAND_IN).parent().unwrap();
    let done = Command::new(STAND_IN)
        .args(["window", desk.data.to_str().unwrap(), &desk.project(1).folder, "session", "--"])
        .args(["run", "--as", "K=К", "--", COMMAND, "say", "K"])
        .env("PATH", programs)
        .output()
        .unwrap();
    let text = String::from_utf8(done.stdout).unwrap();
    let lines: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines[0]["question"]["until_the_end"], json!(true));
    assert!(lines.last().unwrap()["output"].as_str().unwrap().starts_with("plain [К]\n"));
    assert_eq!(done.status.code(), Some(0));
}

/// The window of OpenCode answers the question of the client for such a command. The real Windows PowerShell of
/// this computer reads the lines, as it does there.
#[test]
fn a_command_that_asks_by_itself_is_asked_for_also_after_a_yes_until_the_end() {
    let desk = desk();
    let value = Hidden::new(KEY.into());
    let number = desk.store.add("Общ ключ", &value, For::All, false).unwrap();
    desk.secret("Чужд", OTHER, 2);
    let folder = desk.root.join("window");
    fs::create_dir(&folder).unwrap();
    let tool = folder.join("desk-secret.exe");
    fs::copy(DESK_SECRET, &tool).unwrap();
    let path = std::env::join_paths([r"C:\Windows\System32".as_ref(), &*folder]).unwrap();
    let asks = |session: &str, line: &str| desk.uses().asks_by_itself(session, line, &path, &tool);
    let shell = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";
    let run = |talk: &Talk, line: &str| {
        let words = ["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", line];
        let more = json!({ "PATH": path.to_str().unwrap() });
        talk.result(talk.order(json!({ "program": shell, "arguments": words, "variables": more })))
    };
    for (at, (line, wanted)) in [
        (format!("desk-secret run --as K={number} -- {COMMAND} arguments a b"), vec!["a", "b"]),
        (
            format!(r#"desk-secret.exe run --as K="Общ ключ" -- {COMMAND} arguments 'a b' "в г""#),
            vec!["a b", "в г"],
        ),
        (
            format!("desk-secret run '--as=K=Общ ключ' {COMMAND} arguments -s --url=x/y 'it''s'"),
            vec!["-s", "--url=x/y", "it's"],
        ),
        (
            format!(r"desk-secret run --as K={number} -- {COMMAND} arguments C:\a\b https://x/y"),
            vec![r"C:\a\b", "https://x/y"],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let session = format!("А{at}");
        let talk = desk.session(&session, 1);
        let before = desk.person.questions().len();
        assert!(asks(&session, &line), "{line}");
        // While it is on its way he allows the same key for the rest of the session.
        desk.person.will_say(&[Answer::UntilTheEnd, Answer::Once]);
        talk.with("Общ ключ", &["exit", "0"]);
        assert_eq!(desk.uses().allowed(&session), [number]);
        let done = run(&talk, &line);
        let wanted = serde_json::to_string(&wanted).unwrap();
        assert_eq!((done.code, done.output.trim()), (0, &*wanted), "{line} {done:?}");
        assert_eq!(desk.person.questions().len(), before + 2, "{line}");
        // It is for that one alone. From now on no question comes here, so the other one has to stay.
        assert_eq!(run(&talk, &line).code, 0);
        assert_eq!(desk.person.questions().len(), before + 2, "{line}");
        assert!(!asks(&session, &line), "{line}");
    }

    let talk = desk.session("Б", 1);
    assert!(asks("Б", "desk-secret list") && asks("Б", "desk-secret help tasks"));
    // These give no value, so nobody is asked about them.
    assert!(asks("Б", "desk-secret names") && asks("Б", r"desk-secret names app\server"));
    assert_eq!(run(&talk, "desk-secret list").output.trim(), format!("{number}  Общ ключ"));
    let whole = format!("desk-secret run --as K={number} -- {COMMAND} arguments");
    for line in [
        format!("{whole}; calc"),
        format!("desk-secret run -- {COMMAND} arguments"),
        // One that is not for its project, one that is not there, and no form of the program.
        format!("desk-secret run --as K=Чужд -- {COMMAND} arguments"),
        format!("desk-secret run --as K=99 -- {COMMAND} arguments"),
        "desk-secret list all".into(),
        "desk-secret names; type .env".into(),
        "desk-secret names a b".into(),
        "desk-secret serve 1".into(),
    ] {
        assert!(!asks("Б", &line), "{line}");
    }
    assert!(asks("Б", &whole) && !asks("В", &whole));
    fs::write(folder.join("desk-secret.cmd"), "").unwrap();
    assert!(!asks("Б", &whole) && !asks("Б", "desk-secret list"));
}
