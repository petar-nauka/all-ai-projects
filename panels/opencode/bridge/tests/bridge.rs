//! The conversations as the page gets them. OpenCode is played by `desk-opencode-play`, the relay is the
//! real one, and it leads to a made-up service on this computer. The key is made up.
#![cfg(windows)]

#[path = "common/service.rs"]
mod service;

use desk_costs::{Otherwise, Says, Sum, Total};
use desk_opencode_talk::{
    Decision, Glance, Goal, Keep, LastTurn, Let, Letter, Mark, Model, Opening, Patience, Price,
    Server, Service, Standing, Talks, To, Top, Update, What,
};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const WINDOW: &str = "main";
const PLACE: &str = "one";
const KEY: &str = "sk-made-up-KEY-555";
const PATIENCE: Duration = Duration::from_secs(20);

/// What the page has.
#[derive(Default, Clone)]
struct Page {
    top: Top,
    entries: Vec<Value>,
    /// All that came, for what must never be in it.
    all: String,
}

impl Page {
    fn take(&mut self, update: Update) {
        let update_ = serde_json::to_value(&update).unwrap();
        self.all.push_str(&update_.to_string());
        if update.whole {
            self.entries.clear();
        }
        if let Some(top) = update.top {
            self.top = top;
        }
        for one in update_["entries"].as_array().unwrap() {
            let at = one[0].as_u64().unwrap() as usize;
            if at >= self.entries.len() {
                self.entries.resize(at + 1, Value::Null);
            }
            self.entries[at] = one[1].clone();
        }
        for one in update_["added"].as_array().unwrap() {
            let entry = &mut self.entries[one[0].as_u64().unwrap() as usize]["text"];
            *entry = format!("{}{}", entry.as_str().unwrap(), one[1].as_str().unwrap()).into();
        }
    }

    fn of(&self, kind: &str) -> Vec<&Value> {
        self.entries.iter().filter(|e| e["kind"] == kind).collect()
    }

    fn answers(&self) -> String {
        self.of("answer").iter().map(|e| e["text"].as_str().unwrap()).collect::<Vec<_>>().join("|")
    }

    fn waits(&self) -> Option<&Value> {
        self.of("request").into_iter().find(|e| e["state"] == "waiting")
    }

    fn over(&self, how: LastTurn) -> bool {
        self.top.turn.is_none() && self.top.last == Some(how)
    }

    fn spent(&self) -> desk_opencode_talk::Spent {
        self.top.conversation.as_ref().map(|open| open.spent).unwrap_or_default()
    }
}

struct Desk {
    root: TempDir,
    port: u16,
    talks: Arc<Talks>,
    page: Arc<Mutex<Page>>,
    variables: Vec<(&'static str, &'static str)>,
    key: Option<&'static str>,
    /// How many hold what a start was given, and whether a message may go.
    held: Arc<()>,
    allowed: Arc<AtomicBool>,
    /// As the host has it now.
    price: Arc<AtomicU32>,
    search: Option<PathBuf>,
    /// What the host heard of the tokens.
    used: Arc<Mutex<Vec<Says>>>,
}

impl Desk {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for name in ["проект", "data", "kept"] {
            std::fs::create_dir(root.path().join(name)).unwrap();
        }
        let used = Arc::default();
        let talks = Arc::new(Self::talks(root.path().join("kept"), &used));
        let port = service::begin().unwrap();
        Self {
            root,
            port,
            talks,
            page: Arc::default(),
            variables: vec![],
            key: Some(KEY),
            held: Arc::default(),
            allowed: Arc::new(true.into()),
            price: Arc::new(150.into()),
            search: None,
            used,
        }
    }

    fn talks(folder: PathBuf, used: &Arc<Mutex<Vec<Says>>>) -> Talks {
        let used = Arc::clone(used);
        let talks = Talks::new().counting(move |place, says| {
            assert_eq!(place, PLACE);
            used.lock().unwrap().push(says);
        });
        talks.keeping(move |_, _| {
            Some(Keep {
                folder: folder.clone(),
                account: "ollama".into(),
                account_name: "Ollama".into(),
            })
        })
    }

    /// As after the program was closed and opened.
    fn again(&mut self) {
        self.talks.close_all();
        self.talks = Arc::new(Self::talks(self.root.path().join("kept"), &self.used));
        self.page = Arc::default();
    }

    fn open(&self) {
        let mut variables = vec![("SystemRoot".into(), r"C:\Windows".into())];
        variables.extend(self.variables.iter().map(|(n, v)| (n.into(), v.into())));
        let (key, held, allowed) = (self.key, self.held.clone(), self.allowed.clone());
        let price = self.price.clone();
        let what = What {
            program: env!("CARGO_BIN_EXE_desk-opencode-play").into(),
            project: self.root.path().join("проект"),
            data: self.root.path().join("data"),
            variables,
            to: Service::new(
                "Ollama",
                Goal::Known(To::Here(self.port), "/v1/chat/completions".into()),
            ),
            here: false,
            servers: serde_json::Map::new(),
            model: Model {
                id: "made-up".into(),
                price: Some(Price { input: 150, output: 500 }),
                context: 200_000,
                output: 32_000,
            },
            priced: "31.12".into(),
            key: Arc::new(move || {
                let until_over = Box::new(Arc::clone(&held));
                Some(Let { key: Some(key?.into()), until_over })
            }),
            before: None,
            search: self.search.clone(),
            may_send: Arc::new(move || {
                allowed.load(Ordering::SeqCst).then_some(()).ok_or_else(|| "не е разрешено".into())
            }),
            answer: Patience { step: PATIENCE, all: PATIENCE },
            patience: PATIENCE,
            conversation: None,
        };
        let find = move || {
            let mut what = what.clone();
            what.model.price = Some(Price { input: price.load(Ordering::SeqCst), output: 500 });
            Some(what)
        };
        let page = Arc::clone(&self.page);
        let panel = move |update| {
            page.lock().unwrap().take(update);
            true
        };
        self.talks.open(WINDOW, PLACE, Opening::default(), find, panel).unwrap();
    }

    fn start(&self) {
        self.talks.start(WINDOW, PLACE, false).unwrap();
        self.until("alive", |p| p.top.server == Server::Alive);
    }

    fn say(&self, text: &str) -> Result<(), String> {
        self.say_as(None, text)
    }

    fn say_as(&self, mark: Option<&str>, text: &str) -> Result<(), String> {
        let mark = mark.and_then(Mark::new);
        self.talks.say(WINDOW, PLACE, Letter { text: text.into(), mark, ..Letter::default() })
    }

    fn decide(&self, how: Decision) {
        let page = self.until("a request", |p| p.waits().is_some());
        let number = page.waits().unwrap()["number"].as_u64().unwrap() as u32;
        self.talks.decide(WINDOW, PLACE, number, how).unwrap();
    }

    fn page(&self) -> Page {
        self.page.lock().unwrap().clone()
    }

    fn until(&self, what: &str, holds: impl Fn(&Page) -> bool) -> Page {
        let end = Instant::now() + PATIENCE;
        loop {
            let page = self.page();
            if holds(&page) {
                return page;
            }
            assert!(Instant::now() < end, "no {what}: {:#?}\n{:?}", page.top, page.entries);
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn standing(&self) -> Standing {
        self.talks.standing(WINDOW).remove(0)
    }
}

#[test]
fn nothing_starts_by_itself_and_the_cost_stays_with_the_conversation() {
    let mut desk = Desk::new();
    desk.open();
    thread::sleep(Duration::from_millis(500));
    let page = desk.page();
    assert_eq!(serde_json::to_value(page.top.rests).unwrap(), "new");
    assert!(!desk.root.path().join("data/settings").exists());
    assert!(desk.say("здравей").is_err());

    desk.start();
    assert_eq!(desk.page().spent().cost, 0);
    desk.say("здравей, свят").unwrap();
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert_eq!(page.answers(), "Получих: „здравей, свят“");
    // 12,000 in at $0.15 and 900 out at $0.50, for a million.
    assert_eq!(page.spent().cost, 12_000 * 150 + 900 * 500);
    let number = page.top.conversation.unwrap().id;

    desk.again();
    desk.open();
    let page = desk.page();
    assert_eq!(serde_json::to_value(page.top.rests).unwrap(), "returns");
    assert_eq!(page.answers(), "Получих: „здравей, свят“");
    desk.start();
    desk.say("още").unwrap();
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    let open = page.top.conversation.clone().unwrap();
    assert_eq!((open.id, open.partly), (number, false));
    assert_eq!(page.spent().cost, 2 * (12_000 * 150 + 900 * 500));
    assert!(!page.all.contains(KEY));
}

#[test]
fn that_it_cannot_search_is_said_in_a_new_conversation_and_in_one_that_comes_back() {
    let mut desk = Desk::new();
    desk.search = Some(desk.root.path().join("not-there.exe"));
    desk.open();
    desk.start();
    assert!(desk.page().top.no_search);
    desk.say("здравей").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
    desk.again();
    desk.open();
    desk.start();
    assert!(desk.page().top.no_search);
}

#[test]
fn a_command_waits_for_the_person_and_a_no_ends_the_turn() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("команда").unwrap();
    let page = desk.until("a request", |p| p.waits().is_some());
    let request = page.waits().unwrap();
    assert_eq!(request["what"], "command");
    assert_eq!(request["command"], "Get-ChildItem -Force");
    assert_eq!(desk.standing().waiting, 1);
    desk.decide(Decision::Accept);
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert_eq!(page.of("command")[0]["status"], "completed");
    assert!(page.answers().contains("**два** файла"));
    assert!(page.top.about.is_empty());

    desk.say("команда").unwrap();
    desk.decide(Decision::Decline);
    let page = desk.until("the end", |p| p.over(LastTurn::Interrupted));
    assert_eq!(page.of("command")[1]["status"], "declined");
    assert!(page.of("turnEnded")[0]["why"].as_str().unwrap().contains("Откажи"));
}

#[test]
fn a_command_read_on_its_row_is_answered_once() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    let glance = || desk.talks.glance(WINDOW, PLACE);
    let press = |seen: &Glance, allows| desk.talks.decide_seen(WINDOW, PLACE, seen, allows);
    assert_eq!(glance(), None);
    desk.say("команда").unwrap();
    desk.until("a request", |p| p.waits().is_some());
    let first = glance().unwrap();
    assert!(first.may() && first.ends, "{first:#?}");
    assert_eq!(first.command.as_deref(), Some("Get-ChildItem -Force"));
    assert_eq!(first.reason.as_deref(), Some("Показва файловете"));
    let good = thread::scope(|s| {
        let all = [(); 3].map(|()| s.spawn(|| press(&first, true)));
        all.into_iter().map(|one| one.join().unwrap()).filter(Result::is_ok).count()
    });
    assert_eq!(good, 1, "three presses are one answer");
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert_eq!(page.of("command")[0]["status"], "completed");

    // The same words again are another request.
    desk.say("команда").unwrap();
    desk.until("a request", |p| p.waits().is_some());
    assert!(press(&first, true).is_err() && press(&first, false).is_err());
    assert_eq!(desk.standing().waiting, 1);
    press(&glance().unwrap(), false).unwrap();
    desk.until("the end", |p| p.over(LastTurn::Interrupted));
}

#[test]
fn only_a_command_gets_a_yes_on_the_row() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("промяна").unwrap();
    desk.until("a request", |p| p.waits().is_some());
    let files = desk.talks.glance(WINDOW, PLACE).unwrap();
    assert!(!files.may() && files.files[0].ends_with("план.md"), "{files:#?}");
    assert!(desk.talks.decide_seen(WINDOW, PLACE, &files, true).is_err());
    desk.talks.decide_seen(WINDOW, PLACE, &files, false).unwrap();
    desk.until("the end", |p| p.over(LastTurn::Interrupted));
    // In the place of a command the card has here the words of the search and the code of the script.
    for what in ["търси", "скрипт"] {
        desk.say(what).unwrap();
        desk.until("a request", |p| p.waits().is_some());
        assert_eq!(desk.talks.glance(WINDOW, PLACE), None, "{what}");
        desk.decide(Decision::Accept);
        if what == "скрипт" {
            desk.decide(Decision::Accept);
        }
        desk.until("the end", |p| p.over(LastTurn::Done));
    }
}

#[test]
fn what_is_allowed_until_the_end_of_the_session_asks_no_more_and_can_be_taken_back() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    let runs = |n: usize| {
        desk.say("команда").unwrap();
        let page = desk.until("the end", |p| p.over(LastTurn::Done) && p.of("command").len() == n);
        assert_eq!(page.of("command")[n - 1]["status"], "completed");
        page
    };
    desk.say("команда").unwrap();
    desk.decide(Decision::AcceptSession);
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert_eq!(page.top.allowed.len(), 1);
    let asked = page.of("request").len();
    // The same words: no card, and the step stands in the conversation.
    let page = runs(2);
    assert_eq!((page.of("request").len(), page.top.about.len()), (asked, 0));

    // Another thing asks as before, and what is not offered cannot be allowed so.
    desk.say("промяна").unwrap();
    let page = desk.until("a request", |p| p.waits().is_some());
    assert_eq!(page.top.about.values().next().unwrap().session, None);
    let number = page.waits().unwrap()["number"].as_u64().unwrap() as u32;
    assert!(desk.talks.decide(WINDOW, PLACE, number, Decision::AcceptSession).is_err());
    assert!(desk.page().waits().is_some());
    desk.decide(Decision::Accept);
    desk.until("the end", |p| p.over(LastTurn::Done));

    let one = desk.page().top.allowed[0].clone();
    desk.talks.take_back(WINDOW, PLACE, &one).unwrap();
    assert!(desk.until("nothing", |p| p.top.allowed.is_empty()).waits().is_none());
    desk.say("команда").unwrap();
    desk.decide(Decision::AcceptSession);
    desk.until("the end", |p| p.over(LastTurn::Done) && !p.top.allowed.is_empty());

    // The end of the session is the end of it, also when OpenCode ends by itself or a lock ends it.
    for end in ["by a press", "падни", "друг"] {
        if end == "by a press" {
            desk.talks.end(WINDOW, PLACE).unwrap();
        } else {
            desk.say(end).unwrap();
        }
        desk.until(end, |p| {
            p.top.allowed.is_empty() && matches!(p.top.server, Server::Ended { .. })
        });
        desk.start();
        desk.say("команда").unwrap();
        desk.decide(Decision::AcceptSession);
        desk.until("the end", |p| p.over(LastTurn::Done) && !p.top.allowed.is_empty());
    }
}

#[test]
fn a_change_is_shown_as_it_will_be_and_what_leads_out_is_said() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("промяна").unwrap();
    let page = desk.until("a request", |p| p.waits().is_some());
    let change = &page.waits().unwrap()["changes"][0];
    assert_eq!(change["how"], "update");
    let diff = change["diff"].as_str().unwrap();
    assert!(diff.contains("-# План\n") && diff.contains("+# План за градината"), "{diff}");
    let about = page.top.about.values().next().unwrap();
    assert!(!about.outside && !about.in_script);
    desk.decide(Decision::Accept);
    desk.until("the end", |p| p.over(LastTurn::Done));

    desk.say("навън").unwrap();
    let page = desk.until("a request", |p| p.waits().is_some());
    assert!(page.top.about.values().next().unwrap().outside);
    desk.decide(Decision::Accept);
    desk.decide(Decision::Decline);
    desk.until("the end", |p| p.over(LastTurn::Interrupted));
}

#[test]
fn what_became_of_a_message_is_found_by_its_name_also_later() {
    let mut desk = Desk::new();
    desk.open();
    desk.start();
    desk.say_as(Some("day-1"), "промяна").unwrap();
    desk.until("a request", |p| p.waits().is_some());
    let of = |desk: &Desk, mark: &str| desk.talks.outcome(WINDOW, PLACE, mark).unwrap();
    assert_eq!(serde_json::to_value(of(&desk, "day-1").unwrap().stage).unwrap(), "works");
    desk.decide(Decision::Accept);
    desk.until("the end", |p| p.over(LastTurn::Done));
    desk.say_as(Some("day-2"), "здравей").unwrap();
    desk.until("the second end", |p| p.of("person").len() == 2 && p.over(LastTurn::Done));

    let first = of(&desk, "day-1").unwrap();
    assert_eq!(serde_json::to_value(first.stage).unwrap(), "done");
    assert_eq!(first.wrote.len(), 1, "{:?}", first.wrote);
    assert_eq!(of(&desk, "day-2").unwrap().wrote, Vec::<String>::new());
    assert_eq!(of(&desk, "day-3"), None);
    desk.again();
    assert_eq!(of(&desk, "day-1").unwrap(), first, "from the disk");
}

#[test]
fn a_no_in_a_script_ends_only_its_step() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("скрипт").unwrap();
    let page = desk.until("a request", |p| p.waits().is_some());
    assert!(page.top.about.values().next().unwrap().in_script);
    desk.decide(Decision::Decline);
    desk.decide(Decision::Accept);
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert!(page.answers().contains("Разрешени стъпки: 1."), "{}", page.answers());
}

#[test]
fn after_a_stop_the_next_message_waits_for_a_new_start_and_is_kept() {
    let mut desk = Desk::new();
    desk.variables = vec![("PLAY_SLOW", "1500")];
    desk.open();
    desk.start();
    desk.say("дълго").unwrap();
    desk.until("a text", |p| p.answers().contains("Ред 3"));
    let begun = Instant::now();
    desk.talks.stop(WINDOW, PLACE).unwrap();
    assert!(begun.elapsed() < Duration::from_secs(1), "{:?}", begun.elapsed());
    let page = desk.until("the end", |p| p.over(LastTurn::Interrupted) && p.top.sleeps);
    assert_eq!(page.top.server, Server::Alive);

    thread::scope(|all| {
        let said = all.spawn(|| desk.say("здравей"));
        let page = desk.until("that it wakes", |p| p.top.wakes);
        assert_eq!(page.of("person").last().unwrap()["sent"]["how"], "sending");
        said.join().unwrap().unwrap();
    });
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert!(!page.top.sleeps && !page.top.wakes);
    assert!(page.answers().ends_with("Получих: „здравей“"), "{}", page.answers());

    // Stopped while it starts: the words go back, with a reason.
    for step in 0..6 {
        desk.say("дълго").unwrap();
        thread::sleep(Duration::from_millis(step * 4));
        desk.talks.stop(WINDOW, PLACE).unwrap();
        // The question to the model breaks off with it, and that is no fault of the service.
        let page = desk.until("the end", |p| p.top.turn.is_none());
        assert_eq!(page.top.last, Some(LastTurn::Interrupted), "{step}: {:?}", page.entries.last());
    }
    for step in 0..12 {
        thread::scope(|all| {
            let said = all.spawn(|| desk.say("едно"));
            // At once, also before OpenCode has been given the message.
            while !desk.page.lock().unwrap().top.wakes {
                assert!(!said.is_finished());
                thread::yield_now();
            }
            desk.talks.stop(WINDOW, PLACE).unwrap();
            assert!(said.join().unwrap().is_err(), "{step}");
        });
    }
    let page = desk.page();
    assert_eq!(page.of("person").last().unwrap()["sent"]["how"], "refused");
    assert!(page.top.turn.is_none() && !page.top.wakes);
    desk.say("две").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
}

#[test]
fn what_goes_on_after_the_answer_is_seen_and_stopped() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("помощник").unwrap();
    desk.decide(Decision::Accept);
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    let first = page.spent().cost;
    let page = desk.until("a helper at work", |p| p.top.works.helpers == 1);
    assert!(page.top.turn.is_none() && desk.standing().after_turn);
    let page = desk.until("the end of the helper", |p| {
        p.of("helper").first().is_some_and(|h| h["state"] == "done") && !desk.standing().after_turn
    });
    let helper = page.of("helper")[0].clone();
    assert_eq!(helper["steps"].as_array().unwrap().len(), 2, "{helper}");
    assert_eq!(helper["text"], "Една връзка не води никъде.");
    assert!(page.answers().contains("Помощникът свърши"));
    assert!(page.spent().cost > first);

    desk.say("помощник").unwrap();
    desk.decide(Decision::Accept);
    desk.until("the end", |p| p.over(LastTurn::Done) && p.top.works.helpers == 1);
    desk.talks.stop(WINDOW, PLACE).unwrap();
    let page = desk.until("the stop", |p| p.top.sleeps);
    assert_eq!(page.of("helper")[1]["state"], "stopped");
    assert_eq!(page.of("stoppedRest").len(), 1);
    let asked = page.spent();
    thread::sleep(Duration::from_secs(4));
    assert_eq!(desk.page().spent(), asked);
}

#[test]
fn a_command_that_stays_is_seen_until_it_is_stopped() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("остава").unwrap();
    let page = desk.until("a request", |p| p.waits().is_some());
    assert!(page.top.about.values().next().unwrap().background);
    desk.decide(Decision::Accept);
    let page = desk.until("a command", |p| p.over(LastTurn::Done) && p.top.works.commands == 1);
    assert!(page.top.problem.is_none());
    desk.talks.stop(WINDOW, PLACE).unwrap();
    desk.until("nothing", |p| p.top.works.commands == 0 && p.top.sleeps);
}

#[test]
fn what_the_service_refuses_and_what_it_does_not_count_is_said() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    for (text, why) in [
        ("отказ 401", "authentication_failed"),
        ("отказ 402", "billing_error"),
        ("отказ 404", "model_not_found"),
        ("отказ 429", "rate_limit"),
    ] {
        desk.say(text).unwrap();
        let page = desk.until(why, |p| p.over(LastTurn::Failed) && p.top.why == Some(why));
        assert_eq!(page.spent().cost, 0);
    }
    desk.say("без брой").unwrap();
    let page = desk.until("the end", |p| p.over(LastTurn::Done) && p.spent().unknown == 1);
    assert_eq!(page.spent().cost, 0);
    assert!(page.spent().unknown_at_most > 32_000 * 500);
    desk.say("твърде").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Failed) && p.top.why == Some("too_long"));
}

#[test]
fn one_that_ends_by_itself_goes_on_only_after_a_press() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("здравей").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
    desk.say("падни").unwrap();
    let page = desk.until("its end", |p| matches!(p.top.server, Server::Ended { .. }));
    let Server::Ended { asked, last_words, .. } = &page.top.server else { unreachable!() };
    assert_eq!((*asked, &**last_words), (false, "последни думи"));
    assert_eq!(page.top.last, Some(LastTurn::Lost));
    assert!(desk.say("още").is_err());
    desk.start();
    desk.say("още").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
}

/// The account can be taken away from the project while OpenCode runs, and the model can be another one
/// at the next start.
#[test]
fn the_host_is_asked_at_each_start_and_before_each_message() {
    let desk = Desk::new();
    let holds = || Arc::strong_count(&desk.held) - 2;
    desk.open();
    assert_eq!(holds(), 0);
    desk.start();
    assert_eq!(holds(), 1);
    desk.allowed.store(false, Ordering::SeqCst);
    assert_eq!(desk.say("здравей"), Err("не е разрешено".into()));
    let page = desk.until("nothing", |_| true);
    assert!(page.of("person").is_empty() && page.top.turn.is_none());
    desk.allowed.store(true, Ordering::SeqCst);
    desk.say("здравей").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));

    desk.price.store(1400, Ordering::SeqCst);
    desk.talks.end(WINDOW, PLACE).unwrap();
    let begun = Instant::now();
    while holds() > 0 {
        assert!(begun.elapsed() < PATIENCE, "it is over, and is still held");
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(desk.page.lock().unwrap().top.paid.price, Some([150, 500]));
    desk.start();
    assert_eq!(desk.page.lock().unwrap().top.paid.price, Some([1400, 500]));
    // That end was no stop of a turn: OpenCode runs, and does not have to be woken.
    desk.say("здравей").unwrap();
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert!(!page.all.contains("\"wakes\":true"));
}

/// By a tool of its own OpenCode can begin a conversation in any folder, without asking.
#[test]
fn a_conversation_that_nobody_sees_ends_it_and_is_said() {
    let desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("друг").unwrap();
    let page = desk.until("why", |p| p.top.problem.is_some());
    assert_eq!(serde_json::to_value(&page.top.problem).unwrap(), json!({ "kind": "strayed" }));
    assert!(page.over(LastTurn::Interrupted), "{:?}", page.top.last);
    assert!(matches!(page.top.server, Server::Ended { .. }));
    assert!(desk.say("още").is_err());
    desk.start();
    desk.say("още").unwrap();
    let page = desk.until("the end", |p| p.over(LastTurn::Done));
    assert_eq!(page.top.problem, None);
}

#[test]
fn why_there_is_no_conversation_is_said() {
    let problem = |desk: &Desk| {
        desk.open();
        desk.talks.start(WINDOW, PLACE, false).unwrap();
        let page = desk.until("a problem", |p| p.top.problem.is_some());
        assert_eq!(page.top.server, Server::Failed);
        serde_json::to_value(page.top.problem).unwrap()
    };
    let mut desk = Desk::new();
    desk.key = None;
    assert_eq!(problem(&desk), json!({ "kind": "key" }));
    let mut desk = Desk::new();
    desk.variables = vec![("PLAY_VERSION", "2.7.0")];
    let version = json!({ "kind": "version", "found": "2.7.0", "checked": "2.6.7" });
    assert_eq!(problem(&desk), version);

    let mut desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("здравей").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
    desk.again();
    desk.variables = vec![("PLAY_FORGETS", "1")];
    assert_eq!(problem(&desk), json!({ "kind": "return", "why": "Session not found" }));
    // What was said stays to be read, and a new one can begin.
    assert!(desk.page().answers().contains("здравей"));
    desk.talks.start(WINDOW, PLACE, true).unwrap();
    let page = desk.until("a new one", |p| p.top.server == Server::Alive);
    assert!(page.entries.is_empty() && page.top.problem.is_none());
}

/// A model can name a place on the network, and Windows would connect to it before the card.
#[test]
fn what_the_relay_holds_back_is_said_in_the_conversation() {
    let mut desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("мрежа").unwrap();
    let page = desk.until("the end", |p| {
        p.over(LastTurn::Done) && !p.of("heldBack").is_empty() && !p.answers().contains("window")
    });
    let held = json!({ "kind": "heldBack", "why": "network", "place": "//host/x" });
    assert_eq!(page.of("heldBack"), [&held]);
    assert_eq!(page.answers(), "[Спряно от програмата, преди да се изпълни.]");
    desk.again();
    desk.open();
    assert_eq!(desk.page().of("heldBack"), [&held]);
}

/// The window or the computer goes down while a question is on its way: its cost is never known.
#[test]
fn after_a_sudden_end_the_cost_is_not_said_as_whole() {
    let mut desk = Desk::new();
    desk.open();
    desk.start();
    desk.say("здравей").unwrap();
    let cost = desk.until("the end", |p| p.over(LastTurn::Done) && p.spent().cost > 0).spent().cost;
    desk.say("бавно").unwrap();
    desk.until("a question", |p| p.top.works.asks == 1);
    // What is on the disk now is what a later start finds.
    let there = desk.root.path().join("later");
    let end = Instant::now() + PATIENCE;
    let page = loop {
        let _ = std::fs::remove_dir_all(&there);
        std::fs::create_dir(&there).unwrap();
        for one in std::fs::read_dir(desk.root.path().join("kept")).unwrap().flatten() {
            // One that is being written is not whole yet.
            let _ = std::fs::copy(one.path(), there.join(one.file_name()));
        }
        let now = std::mem::replace(
            &mut desk.talks,
            Arc::new(Desk::talks(there.clone(), &Arc::default())),
        );
        let page = std::mem::take(&mut desk.page);
        desk.open();
        let later = desk.page();
        (desk.talks, desk.page) = (now, page);
        if later.spent().unknown == 1 || Instant::now() > end {
            break later;
        }
        thread::sleep(Duration::from_millis(100));
    };
    assert_eq!((page.spent().cost, page.spent().unknown), (cost, 1));
    assert!(page.spent().unknown_at_most > 32_000 * 500, "{:?}", page.spent());
    // Before the person here it is still on its way, and not unknown.
    assert_eq!(desk.page().spent().unknown, 0);
}

#[test]
fn a_start_can_be_called_off() {
    let desk = Desk::new();
    desk.open();
    for _ in 0..3 {
        desk.talks.start(WINDOW, PLACE, false).unwrap();
        assert_eq!(desk.page().top.server, Server::Starting);
        desk.talks.end(WINDOW, PLACE).unwrap();
        assert!(matches!(desk.page().top.server, Server::Ended { asked: true, .. }));
    }
    desk.start();
    desk.say("здравей").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
    desk.talks.end(WINDOW, PLACE).unwrap();
    let end = Instant::now() + PATIENCE;
    while Arc::strong_count(&desk.held) > 2 {
        assert!(Instant::now() < end, "one that was called off still runs");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_key_of_nothing_is_none() {
    let mut desk = Desk::new();
    desk.key = Some(" \r\n");
    desk.open();
    desk.talks.start(WINDOW, PLACE, false).unwrap();
    let page = desk.until("a problem", |p| p.top.problem.is_some());
    assert_eq!(serde_json::to_value(page.top.problem).unwrap(), json!({ "kind": "key" }));
}

/// The end of the stop must not be said of what was sent after it began.
#[test]
fn a_message_in_the_middle_of_a_stop_is_not_taken_for_stopped() {
    let mut desk = Desk::new();
    desk.variables = vec![("PLAY_SLOW", "400")];
    desk.open();
    desk.start();
    let mut later = 0;
    for step in 0..60 {
        desk.say("остава").unwrap();
        desk.decide(Decision::Accept);
        desk.until("a command", |p| p.over(LastTurn::Done) && p.top.works.commands == 1);
        let said = thread::scope(|all| {
            let stop = all.spawn(|| desk.talks.stop(WINDOW, PLACE).unwrap());
            thread::sleep(Duration::from_millis(step % 6));
            let said = all.spawn(|| desk.say("команда"));
            stop.join().unwrap();
            thread::sleep(Duration::from_millis(100));
            let page = desk.page();
            if !said.is_finished() && page.top.turn.is_some() {
                // OpenCode starts again for it, and the page says so.
                assert!(page.top.wakes, "{step}: {:?}", page.top);
            }
            said.join().unwrap()
        });
        // The message can come before the stop, and then it is stopped as well.
        let page =
            desk.until("one of both", |p| p.waits().is_some() || p.over(LastTurn::Interrupted));
        if said.is_ok() && page.waits().is_some() {
            later += 1;
            // The stop is over by now, and has said what it says.
            assert!(!page.top.sleeps && page.top.turn.is_some(), "{step}: {:?}", page.top);
            desk.decide(Decision::Decline);
            desk.until("the end", |p| p.over(LastTurn::Interrupted));
        }
        assert!(!desk.page().top.wakes, "{step}");
        if later == 5 {
            return;
        }
    }
    panic!("no message came in the middle of a stop: {later}");
}

#[test]
fn what_a_conversation_has_used_is_told_from_its_beginning() {
    let mut desk = Desk::new();
    desk.open();
    desk.start();
    let totals = |conversation: &str, new, turns: u64| Says {
        conversation: conversation.into(),
        new,
        before: false,
        all: vec![Total {
            counter: String::new(),
            model: "made-up".into(),
            sum: Sum {
                whole: Some(12_000 * turns),
                answered: Some(900 * turns),
                cost: Some((12_000 * 150 + 900 * 500) * turns),
                unknown: Some(0),
                most: Some(0),
                ..Sum::default()
            },
        }],
        otherwise: Otherwise::Undated,
    };
    // A count can come a moment after the turn, so only the last word is sure.
    let heard = |used: &Mutex<Vec<Says>>, last: Says| {
        let end = Instant::now() + PATIENCE;
        while used.lock().unwrap().last() != Some(&last) {
            assert!(Instant::now() < end, "{:?}", used.lock().unwrap());
            thread::sleep(Duration::from_millis(10));
        }
        std::mem::take(&mut *used.lock().unwrap())
    };
    assert!(desk.used.lock().unwrap().is_empty(), "nothing was said in it yet");
    desk.say("здравей, свят").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
    let id = desk.page().top.conversation.unwrap().id;
    heard(&desk.used, totals(&id, true, 1));

    desk.again();
    desk.used.lock().unwrap().clear();
    desk.open();
    desk.start();
    desk.say("още").unwrap();
    desk.until("the end", |p| p.over(LastTurn::Done));
    heard(&desk.used, totals(&id, false, 2));
}

/// The last word of it, once nothing more can come.
#[test]
fn what_was_counted_before_an_end_is_told_and_what_was_on_its_way_is_not_known() {
    let last = |text: &str, falls| {
        let desk = Desk::new();
        desk.open();
        desk.start();
        desk.say(text).unwrap();
        if falls {
            desk.until("its end", |p| matches!(p.top.server, Server::Ended { .. }));
        } else {
            desk.until("a question", |p| p.top.works.asks == 1);
        }
        desk.talks.close(WINDOW, PLACE);
        desk.used.lock().unwrap().last().expect("it was told").all[0].sum
    };
    let counted = last("падни", true);
    assert_eq!((counted.whole, counted.unknown), (Some(12_000), Some(0)));
    for (text, falls) in [("падни бавно", true), ("бавно", false)] {
        let sum = last(text, falls);
        assert_eq!(sum.unknown, Some(1), "{text}: {sum:?}");
        assert!(sum.most.unwrap() > 32_000 * 500, "{text}: {sum:?}");
    }
}
