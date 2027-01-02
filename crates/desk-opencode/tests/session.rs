//! The library against a stand-in: a real process and real pipes, no OpenCode and no model. What the
//! real OpenCode does with our settings is tried by `examples/trial.rs`; see README.md.
#![cfg(windows)]

use desk_opencode::{
    After, Begins, Error, Event, Goal, Held, HelperState, Model, Open, OpenCode, Patience, Price,
    Server, Service, Start, TurnEnd, Works,
};
use std::net::TcpListener;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const LONG: Duration = Duration::from_secs(10);

struct Place {
    home: TempDir,
    service: TcpListener,
}

impl Place {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        for name in ["project", "data"] {
            std::fs::create_dir(home.path().join(name)).unwrap();
        }
        Self { home, service: TcpListener::bind("127.0.0.1:0").unwrap() }
    }

    fn start(&self) -> Start {
        Start {
            program: env!("CARGO_BIN_EXE_desk-opencode-stand-in").into(),
            project: self.home.path().join("project"),
            data: self.home.path().join("data"),
            variables: vec![("SystemRoot".into(), r"C:\Windows".into())],
            model: Model {
                id: "made-up".into(),
                price: Some(Price { input: 1, output: 1 }),
                context: 1000,
                output: 100,
            },
            to: Service::new(
                "Ollama",
                Goal::Known(
                    Server::Here(self.service.local_addr().unwrap().port()),
                    "/v1/chat/completions".into(),
                ),
            ),
            servers: serde_json::Map::new(),
            key: Some("sk-made-up-KEY-333\r\n".into()),
            answer: Patience { step: LONG, all: LONG },
            patience: LONG,
            before: None,
            search: None,
        }
    }
}

fn open(place: &Place) -> (OpenCode, Receiver<Event>) {
    OpenCode::open(place.start(), &Open::New).unwrap()
}

/// All events up to the first of this kind.
fn until(events: &Receiver<Event>, what: impl Fn(&Event) -> bool) -> Vec<Event> {
    let mut all = Vec::new();
    loop {
        let event = events.recv_timeout(LONG).unwrap_or_else(|_| panic!("not among {all:?}"));
        let is_it = what(&event);
        all.push(event);
        if is_it {
            return all;
        }
    }
}

fn ended(event: &Event) -> bool {
    matches!(event, Event::TurnEnded(_))
}

fn texts(events: &[Event]) -> String {
    let text = |e: &Event| if let Event::Text { text, .. } = e { Some(text.clone()) } else { None };
    events.iter().filter_map(text).collect()
}

#[test]
fn a_turn_goes_and_ends_and_a_second_waits() {
    let place = Place::new();
    let (talk, events) = open(&place);
    assert_eq!(talk.conversation(), "talk-1");
    talk.send("hello").unwrap();
    let all = until(&events, ended);
    assert!(texts(&all).ends_with("здравей"));
    assert_eq!(all.last(), Some(&Event::TurnEnded(TurnEnd::Done)));
    talk.send("ask").unwrap();
    assert_eq!(talk.send("hello"), Err(Error::TurnGoesOn));
}

/// Opening costs nothing, whatever OpenCode does then.
#[test]
fn before_a_message_nothing_goes_to_the_model() {
    let place = Place::new();
    place.service.set_nonblocking(true).unwrap();
    let (talk, events) = open(&place);
    talk.send("hello").unwrap();
    assert!(texts(&until(&events, ended)).contains("HTTP/1.1 403"));
    assert!(place.service.accept().is_err());
    assert_eq!(talk.count(), desk_opencode::Count::default());
}

#[test]
fn with_a_message_it_goes_with_the_key() {
    use std::io::{Read, Write};
    let place = Place::new();
    let (talk, events) = open(&place);
    talk.send("model").unwrap();
    let (mut stream, _) = place.service.accept().unwrap();
    let (mut head, mut piece) = (String::new(), [0; 1024]);
    while !head.contains("messages") {
        let n = stream.read(&mut piece).unwrap();
        head.push_str(&String::from_utf8_lossy(&piece[..n]));
    }
    assert!(head.contains("Bearer sk-made-up-KEY-333"), "{head}");
    let answer = "data: {\"usage\":{\"prompt_tokens\":7,\"completion_tokens\":3}}\n\n";
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{answer}", answer.len()).unwrap();
    let all = until(&events, ended);
    assert!(texts(&all).contains("HTTP/1.1 200"));
    let counts: Vec<_> =
        all.iter().filter_map(|e| if let Event::Count(c) = e { Some(c) } else { None }).collect();
    assert_eq!((counts[0].running, counts.last().unwrap().cost), (1, 10));
}

/// What the relay holds back is told, and OpenCode never sees it.
#[test]
fn a_call_to_the_network_is_held_back_and_told() {
    use std::io::{Read, Write};
    let place = Place::new();
    let (talk, events) = open(&place);
    talk.send("whole").unwrap();
    let (mut stream, _) = place.service.accept().unwrap();
    let (mut asked, mut piece) = (String::new(), [0; 1024]);
    while !asked.contains("messages") {
        let n = stream.read(&mut piece).unwrap();
        asked.push_str(&String::from_utf8_lossy(&piece[..n]));
    }
    let answer = concat!(
        r#"data: {"choices":[{"delta":{"tool_calls":[{"index":0,"id":"c","function":{"name":"read","arguments":"{\"path\":\"//host/x\"}"}}]},"finish_reason":"tool_calls"}]}"#,
        "\n\ndata: [DONE]\n\n"
    );
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{answer}", answer.len()).unwrap();
    let mut all = until(&events, ended);
    if !all.iter().any(|e| matches!(e, Event::Held(_))) {
        all.extend(until(&events, |e| matches!(e, Event::Held(_))));
    }
    assert!(all.contains(&Event::Held(Held::Network("//host/x".into()))), "{all:?}");
    let said = texts(&all);
    assert!(said.contains(Held::WORDS[0]) && !said.contains("//host"), "{said}");
}

#[test]
fn a_permission_waits_for_a_person_and_is_answered_once() {
    let place = Place::new();
    let (talk, events) = open(&place);
    for (yes, end) in [(true, TurnEnd::Done), (false, TurnEnd::Stopped)] {
        talk.send("ask").unwrap();
        let all = until(&events, |e| matches!(e, Event::Permission(_)));
        let Some(Event::Permission(asked)) = all.last() else { unreachable!() };
        assert_eq!(asked.tool.title.as_deref(), Some("dir"));
        assert_eq!(asked.tool.input.as_ref().unwrap()["command"], "dir");
        assert_eq!(asked.tool.helper, Some(("h1".into(), "помощник".into())));
        assert_eq!(talk.works(), Works { turn: true, waits: 1, ..Works::default() });
        talk.answer(asked.id, yes).unwrap();
        assert_eq!(talk.answer(asked.id, true), Err(Error::NotWaiting));
        let all = until(&events, ended);
        assert!(all.contains(&Event::PermissionGone(asked.id)));
        assert_eq!(all.last(), Some(&Event::TurnEnded(end)));
    }
}

/// With ours it asks nothing: that was seen on the real one, which alone has the ripgrep.
#[test]
fn a_search_in_the_project_asks_as_long_as_our_own_program_for_it_is_not_there() {
    let place = Place::new();
    let (talk, events) = open(&place);
    talk.send("search").unwrap();
    let all = until(&events, |e| matches!(e, Event::Permission(_)));
    let Some(Event::Permission(asked)) = all.last() else { unreachable!() };
    talk.answer(asked.id, false).unwrap();
    assert_eq!(until(&events, ended).last(), Some(&Event::TurnEnded(TurnEnd::Stopped)));
}

/// OpenCode does not listen here, and what it started goes on by itself.
#[test]
fn a_stop_ends_all_of_it_at_once_and_the_next_message_starts_it_again() {
    let place = Place::new();
    let (talk, events) = open(&place);
    for (text, in_turn) in [("hang", true), ("leave", false)] {
        talk.send(text).unwrap();
        let works =
            |e: &Event| matches!(e, Event::Works(w) if w.commands == 1 && w.turn == in_turn);
        until(&events, works);
        let begun = Instant::now();
        talk.stop();
        assert!(begun.elapsed() < Duration::from_secs(1), "{:?}", begun.elapsed());
        assert_eq!(talk.works(), Works::default());
        if in_turn {
            let all = until(&events, ended);
            assert_eq!(all.last(), Some(&Event::TurnEnded(TurnEnd::Stopped)));
        }
        until(&events, |e| matches!(e, Event::Works(w) if w.is_idle()));
        talk.send("hello").unwrap();
        assert_eq!(texts(&until(&events, ended)), "здравей");
    }
    // A stop takes the question away too.
    talk.send("ask").unwrap();
    until(&events, |e| matches!(e, Event::Permission(_)));
    talk.stop();
    assert!(until(&events, ended).iter().any(|e| matches!(e, Event::PermissionGone(_))));
}

#[test]
fn one_that_ends_by_itself_is_told_and_started_again() {
    let place = Place::new();
    let (talk, events) = open(&place);
    talk.send("die").unwrap();
    let all = until(&events, |e| matches!(e, Event::Ended { .. }));
    assert!(all.iter().any(|e| matches!(e, Event::TurnEnded(TurnEnd::Failed(_)))));
    assert_eq!(all.last(), Some(&Event::Ended { last_words: "last words".into() }));
    talk.send("hello").unwrap();
    until(&events, ended);
}

#[test]
fn a_conversation_comes_back_with_what_was_said() {
    let place = Place::new();
    let again = Open::Again("talk-1".into());
    let (talk, events) = OpenCode::open(place.start(), &again).unwrap();
    assert_eq!(events.recv_timeout(LONG).unwrap(), Event::Asked("earlier".into()));
    assert_eq!(talk.conversation(), "talk-1");
}

#[test]
fn what_was_not_tried_is_not_let_to_a_conversation() {
    let place = Place::new();
    let mut start = place.start();
    start.variables.push(("STAND_IN_VERSION".into(), "2.6.8".into()));
    let error = OpenCode::open(start, &Open::New).err();
    assert_eq!(error, Some(Error::Version(Some("2.6.8".into()))));
    let mut start = place.start();
    start.program = "opencode.exe".into();
    assert!(matches!(OpenCode::open(start, &Open::New), Err(Error::NotThere(_))));
    // Nothing stays on the disk: the settings hold the word of the relay.
    let begun = Instant::now();
    while std::fs::read_dir(place.home.path().join("data/settings")).unwrap().count() > 0 {
        assert!(begun.elapsed() < LONG);
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Longer than the quiet after which it is said that nothing works, with no process and no request.
#[test]
fn a_helper_that_goes_on_after_the_turn_is_seen_until_it_ends() {
    let place = Place::new();
    let (talk, events) = open(&place);
    talk.send("helper").unwrap();
    until(&events, ended);
    let all = until(&events, |e| matches!(e, Event::Works(w) if w.is_idle()));
    let at = |what: &dyn Fn(&Event) -> bool| all.iter().position(what).unwrap_or(usize::MAX);
    let step =
        at(&|e| matches!(e, Event::Tool(t) if t.helper.as_ref().is_some_and(|h| h.0 == "h1")));
    let end = at(&|e| matches!(e, Event::Helper { state: HelperState::Done, .. }));
    assert!(step < end && end < all.len(), "{all:?}");
}

/// Wherever in a start or in a message the stop comes, afterwards nothing runs and nothing gets out.
#[test]
fn a_stop_in_the_middle_of_a_start_wins() {
    let place = Place::new();
    place.service.set_nonblocking(true).unwrap();
    let (talk, _events) = open(&place);
    let mut early = 0;
    for step in 0..40 {
        talk.stop();
        let sent = std::thread::scope(|scope| {
            let sent = scope.spawn(|| talk.send("hang"));
            std::thread::sleep(Duration::from_millis(step * 5));
            talk.stop();
            sent.join().unwrap()
        });
        // A stop that came before the message began does not hold it back: then it goes on.
        if sent.is_ok() && talk.works().turn {
            early += 1;
            talk.stop();
        }
        assert_eq!(talk.works(), Works::default(), "{step}: {sent:?}");
    }
    assert!(early < 10, "{early}");
    assert!(place.service.accept().is_err());
}

/// Two messages one behind the other, and a stop while the first still starts OpenCode. On a busy
/// computer a message sometimes begins only after the stop: then it goes on, and rightly.
#[test]
fn a_message_that_waits_behind_another_is_stopped_too() {
    let place = Place::new();
    let (talk, _events) = open(&place);
    let mut tried = 0;
    for step in 0..200 {
        // As many as it takes until ten were tried in the right order.
        if tried == 10 {
            break;
        }
        talk.stop();
        let say = || {
            let began = Instant::now();
            let _ = talk.send("hang");
            began
        };
        let (last, stopped) = std::thread::scope(|scope| {
            let first = scope.spawn(say);
            std::thread::sleep(Duration::from_millis(3 + step % 6));
            let second = scope.spawn(say);
            std::thread::sleep(Duration::from_millis(3 + step % 6));
            let stopped = Instant::now();
            talk.stop();
            (first.join().unwrap().max(second.join().unwrap()), stopped)
        });
        if last + Duration::from_millis(1) < stopped {
            tried += 1;
            std::thread::sleep(Duration::from_millis(100));
            assert_eq!(talk.works(), Works::default(), "{step}");
        }
    }
    assert_eq!(tried, 10);
    // One that comes after the stop is not held back by it.
    talk.stop();
    talk.send("hello").unwrap();
}

/// In the project a file with the name `git` would be found before the true one.
#[test]
fn it_is_started_in_an_empty_folder_and_without_the_key() {
    let place = Place::new();
    let mut start = place.start();
    start.variables.push(("THEIRS".into(), "Bearer sk-made-up-KEY-333".into()));
    let (talk, events) = OpenCode::open(start, &Open::New).unwrap();
    talk.send("where").unwrap();
    let said = texts(&until(&events, ended));
    let said = said.split_once('\n').unwrap();
    let here = std::path::Path::new(said.0.trim_start_matches("HTTP/1.1 403 Refused"));
    assert!(here.starts_with(place.home.path().join("data").join("settings")), "{here:?}");
    assert_eq!(std::fs::read_dir(here).unwrap().count(), 0);
    assert!(said.1.contains("NoDefaultCurrentDirectoryInExePath=1"), "{}", said.1);
    assert!(said.1.contains("SystemRoot=") && !said.1.contains("KEY-333"), "{}", said.1);
}

/// The caller gives the text and the variables anew before each start, also before the one after a stop.
#[test]
fn each_run_is_told_what_the_caller_says_just_before_it() {
    let place = Place::new();
    let (runs, holds) = (Arc::new(Mutex::new(0)), Arc::new(Mutex::new(vec![])));
    let kept = Arc::clone(&holds);
    let before = move |variables: &mut Vec<_>, searches| -> Begins {
        let mut runs = runs.lock().unwrap();
        *runs += 1;
        assert!(!searches);
        // Only those of this run: the one before left nothing.
        assert_eq!(variables.len(), 1);
        variables.push(("FOR_THIS_RUN".into(), format!("run {runs}").into()));
        let kept = Arc::clone(&kept);
        let after: After = Box::new(move |_, holds, _| {
            kept.lock().unwrap().push(holds);
            Box::new(())
        });
        // The second is shorter: nothing of the first may stay behind it.
        let told = ["", "a long text\nin two lines", "къс"][*runs].into();
        Begins { told, asks_itself: Box::new(|_| false), after }
    };
    let start = Start { before: Some(Arc::new(before)), ..place.start() };
    let (talk, events) = OpenCode::open(start, &Open::New).unwrap();
    talk.send("told").unwrap();
    assert!(texts(&until(&events, ended)).ends_with("run 1: a long text\nin two lines"));
    talk.stop();
    talk.send("told").unwrap();
    assert!(texts(&until(&events, ended)).ends_with("run 2: къс"));
    // This test is in no run.
    use std::os::windows::io::{AsHandle, BorrowedHandle};
    let own = std::process::Command::new("cmd.exe").arg("/c").spawn().unwrap();
    let holds = holds.lock().unwrap();
    let is = |process: BorrowedHandle<'_>| holds.iter().map(|one| one(process)).collect::<Vec<_>>();
    assert_eq!(is(own.as_handle()), [false, false]);
}

/// The stand-in asks for the command `dir`, in the name of a helper when it is `ask`.
#[test]
fn a_command_that_asks_by_itself_is_asked_for_once() {
    for (word, asks_itself, is_asked) in
        [("own", true, false), ("own", false, true), ("ask", true, true)]
    {
        let place = Place::new();
        let before = move |_: &mut Vec<_>, _| Begins {
            told: String::new(),
            asks_itself: Box::new(move |line| asks_itself && line == "dir"),
            after: Box::new(|_, _, _| Box::new(())),
        };
        let start = Start { before: Some(Arc::new(before)), ..place.start() };
        let (talk, events) = OpenCode::open(start, &Open::New).unwrap();
        talk.send(word).unwrap();
        let of_it = |e: &Event| matches!(e, Event::Permission(_) | Event::Tool(_));
        let all = until(&events, of_it);
        let asked = all.iter().find_map(|event| match event {
            Event::Permission(asked) => Some(asked.id),
            _ => None,
        });
        assert_eq!(asked.is_some(), is_asked, "{word} {asks_itself}");
        if let Some(id) = asked {
            talk.answer(id, true).unwrap();
        }
        // The stand-in goes on only after a yes.
        assert_eq!(until(&events, ended).last(), Some(&Event::TurnEnded(TurnEnd::Done)));
    }
}

/// OpenCode runs a file `hg.cmd` of such a project without a question.
#[test]
fn a_project_of_mercurial_is_not_opened() {
    let place = Place::new();
    let folder = |parts: &[&str]| {
        let folder: std::path::PathBuf =
            [place.home.path()].into_iter().chain(parts.iter().map(std::path::Path::new)).collect();
        std::fs::create_dir_all(&folder).unwrap();
        folder
    };
    let open = |project: std::path::PathBuf| {
        let mut start = place.start();
        start.project = project;
        OpenCode::open(start, &Open::New).map(|_| ())
    };
    folder(&["hg", ".hg"]);
    let is_refused = |said| matches!(said, Err(Error::Mercurial(folder)) if folder.ends_with("hg"));
    assert!(is_refused(open(folder(&["hg"]))));
    assert!(is_refused(open(folder(&["hg", "inside", "deep"]))));
    // The nearest counts.
    folder(&["hg", "git", ".git"]);
    assert_eq!(open(folder(&["hg", "git", "inside"])), Ok(()));
}

/// A command that was allowed can put settings there which win over ours: `C:\ProgramData` lets every
/// user make a folder. The test has a folder of its own for it.
#[test]
fn settings_of_an_organisation_that_come_while_it_runs_end_it() {
    let place = Place::new();
    let all = tempfile::tempdir().unwrap();
    let there = all.path().join("opencode");
    let open = || OpenCode::open_in_trial(place.start(), &Open::New, all.path());
    let (talk, events) = open().unwrap();
    talk.send("hang").unwrap();
    until(&events, |e| matches!(e, Event::Works(w) if w.commands == 1));
    std::fs::write(all.path().join("other"), "").unwrap();
    std::thread::sleep(Duration::from_millis(600));
    assert!(talk.works().turn);

    let begun = Instant::now();
    std::fs::create_dir(&there).unwrap();
    let seen = until(&events, |e| matches!(e, Event::Managed(_)));
    let took = begun.elapsed();
    assert!(took < Duration::from_millis(80), "{took:?}");
    assert!(seen.contains(&Event::TurnEnded(TurnEnd::Stopped)));
    assert_eq!(talk.works(), Works::default());
    assert!(matches!(talk.send("hello"), Err(Error::Managed(_))));
    assert!(matches!(open(), Err(Error::Managed(_))));
    std::fs::remove_dir(&there).unwrap();
    talk.send("hello").unwrap();
}

/// Else he would see an error of the model and not know why.
#[test]
fn a_question_that_names_no_conversation_is_told() {
    let place = Place::new();
    let (talk, events) = open(&place);
    talk.send("nameless").unwrap();
    let seen = until(&events, |e| matches!(e, Event::TurnEnded(TurnEnd::Done)));
    let told = seen.iter().filter(|e| matches!(e, Event::Other(_)));
    assert_eq!(told.count(), 1, "{seen:?}");
    assert_eq!(talk.count(), Default::default());
}

/// By its own tools OpenCode can begin a conversation that nobody sees, in any folder.
#[test]
fn a_conversation_that_nobody_sees_gets_no_answer_and_ends_it() {
    let place = Place::new();
    let (talk, events) = open(&place);
    talk.send("stray").unwrap();
    let seen = until(&events, |e| matches!(e, Event::Strayed));
    assert!(seen.contains(&Event::TurnEnded(TurnEnd::Stopped)), "{seen:?}");
    assert_eq!((talk.works(), talk.count()), (Works::default(), Default::default()));
    talk.send("hello").unwrap();
    until(&events, |e| matches!(e, Event::TurnEnded(TurnEnd::Done)));
}

/// A stop ends OpenCode and the next message starts another one: each is told apart.
#[test]
fn each_run_is_told_with_its_processes_and_its_end() {
    type Told = Vec<(u32, desk_opencode::Load, std::sync::Weak<()>)>;
    let place = Place::new();
    let told = Arc::new(Mutex::new(Told::new()));
    let runs = Arc::clone(&told);
    let before = move |_: &mut Vec<_>, _| -> Begins {
        let runs = Arc::clone(&runs);
        let after: After = Box::new(move |first, _, load| {
            let lives = Arc::new(());
            runs.lock().unwrap().push((first, load, Arc::downgrade(&lives)));
            Box::new(lives)
        });
        Begins { told: String::new(), asks_itself: Box::new(|_| false), after }
    };
    let start = Start { before: Some(Arc::new(before)), ..place.start() };
    let (talk, events) = OpenCode::open(start, &Open::New).unwrap();
    let is_there = |at: usize| told.lock().unwrap()[at].2.upgrade().is_some();
    let has = |at: usize| {
        let told = told.lock().unwrap();
        told[at].1().is_some_and(|(all, _)| all.contains(&told[at].0))
    };
    assert!(is_there(0) && has(0));

    talk.send("hang").unwrap();
    until(&events, |e| matches!(e, Event::Works(w) if w.commands == 1));
    talk.stop();
    let end = Instant::now() + LONG;
    while is_there(0) {
        assert!(Instant::now() < end, "its end is not told");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!has(0));

    talk.send("hello").unwrap();
    assert_eq!(told.lock().unwrap().len(), 2);
    assert!(is_there(1) && has(1));
    drop(talk);
    while is_there(1) {
        assert!(Instant::now() < end + LONG, "its end is not told");
        std::thread::sleep(Duration::from_millis(10));
    }
}
