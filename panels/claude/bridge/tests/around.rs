//! What the host does around a start of Claude Code: it may change the variables, it hears which
//! process it is, and it is told when that has ended. Only the stand-in is started.

mod common;

use common::*;
use desk_claude_talk::{Holds, LastTurn, Load, Opening, Server, Talks, Trusted};
use serde_json::json;
use std::os::windows::io::{AsHandle, FromRawHandle, OwnedHandle};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[link(name = "kernel32")]
unsafe extern "system" {
    /// Declared here: two calls are no reason for one more library.
    fn OpenProcess(rights: u32, inherit: i32, id: u32) -> *mut std::ffi::c_void;
    fn WaitForSingleObject(what: *mut std::ffi::c_void, longest: u32) -> u32;
}

fn process(id: u32) -> OwnedHandle {
    const QUERY_LIMITED_AND_WAIT: u32 = 0x1000 | 0x0010_0000;
    // SAFETY: a plain call, and the handle is ours alone.
    unsafe {
        let handle = OpenProcess(QUERY_LIMITED_AND_WAIT, 0, id);
        assert!(!handle.is_null(), "{id}");
        OwnedHandle::from_raw_handle(handle)
    }
}

/// Until this one has ended.
fn is_gone(process: &OwnedHandle) {
    use std::os::windows::io::AsRawHandle;
    // SAFETY: the handle is open for as long as it is borrowed here.
    let ended =
        unsafe { WaitForSingleObject(process.as_raw_handle(), PATIENCE.as_millis() as u32) };
    assert_eq!(ended, 0, "it still runs");
}

/// What a host was told of each start, in their order.
#[derive(Default)]
struct Starts {
    /// The places for which it was called just before a start.
    before: Mutex<Vec<String>>,
    after: Mutex<Vec<(u32, Holds, Load)>>,
    /// Which of the guards were dropped.
    over: Mutex<Vec<usize>>,
}

struct Guard(Arc<Starts>, usize);

impl Drop for Guard {
    fn drop(&mut self) {
        self.0.over.lock().unwrap().push(self.1);
    }
}

impl Starts {
    /// The talks of this desk get this host. `home` is given to each start in place of the folder of
    /// its account.
    fn of(desk: &mut Desk, home: Option<PathBuf>) -> Arc<Self> {
        let starts: Arc<Self> = Arc::default();
        let host = Arc::clone(&starts);
        desk.shut();
        let talks = Talks::new(Trusted::at(desk.root.path().join("trusted"))).around(
            move |place, variables| {
                host.before.lock().unwrap().push(place.into());
                if let Some(home) = &home {
                    variables.retain(|(name, _)| name != "CLAUDE_CONFIG_DIR");
                    variables.push(("CLAUDE_CONFIG_DIR".into(), home.into()));
                }
                let host = Arc::clone(&host);
                Box::new(move |id, holds, load| {
                    let mut after = host.after.lock().unwrap();
                    after.push((id, holds, load));
                    Box::new(Guard(Arc::clone(&host), after.len() - 1))
                })
            },
        );
        desk.talks = Some(Arc::new(talks));
        starts
    }

    fn over(&self) -> Vec<usize> {
        self.over.lock().unwrap().clone()
    }

    fn number(&self, start: usize) -> u32 {
        self.after.lock().unwrap()[start].0
    }

    fn holds(&self, start: usize, process: &OwnedHandle) -> bool {
        self.after.lock().unwrap()[start].1(process.as_handle())
    }

    /// The numbers of the processes of this start.
    fn members(&self, start: usize) -> Option<Vec<u32>> {
        Some(self.after.lock().unwrap()[start].2()?.0)
    }

    /// Windows counts a process to its job up to some 20 ms after its end, and the part that listens
    /// lets go of the job only after the guard.
    fn holds_no_more(&self, start: usize, process: &OwnedHandle) {
        let end = Instant::now() + PATIENCE;
        while self.holds(start, process) {
            assert!(Instant::now() < end, "still kept after {PATIENCE:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Until these guards were dropped, and no other.
    fn are_over(&self, starts: &[usize]) {
        let end = Instant::now() + PATIENCE;
        while self.over().len() < starts.len() {
            assert!(Instant::now() < end, "kept: {:?}, wanted {starts:?}", self.over());
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(self.over(), starts);
    }
}

#[test]
fn the_host_changes_the_variables_of_each_start_and_hears_which_process_it_is() {
    let mut desk = Desk::new(&["started"]);
    let other = desk.root.path().join("another home");
    std::fs::create_dir(&other).unwrap();
    let starts = Starts::of(&mut desk, Some(other.clone()));
    let panel = desk.started();
    desk.say("здравей");
    over(&panel, LastTurn::Done);
    assert!(other.join("started.json").exists() && !desk.home().join("started.json").exists());
    assert_eq!(*starts.before.lock().unwrap(), [PLACE]);
    let first = process(starts.number(0));
    assert!(starts.holds(0, &first) && !starts.holds(0, &process(std::process::id())));
    let members = starts.members(0).unwrap();
    assert!(members.contains(&starts.number(0)) && !members.contains(&std::process::id()));
    assert!(starts.over().is_empty());

    // It ends by itself, and another start is another one.
    desk.say("crash");
    over(&panel, LastTurn::Lost);
    starts.are_over(&[0]);
    is_gone(&first);
    desk.talks().start(WINDOW, PLACE, true).unwrap();
    panel.until("the new program", |s| {
        (s.top.server == Server::Alive && s.entries.is_empty()).then_some(())
    });
    assert_eq!(*starts.before.lock().unwrap(), [PLACE, PLACE]);
    let second = process(starts.number(1));
    assert!(starts.holds(1, &second) && !starts.holds(0, &second));
    assert!(starts.members(1).unwrap().contains(&starts.number(1)));
    assert_eq!(starts.over(), [0]);
}

#[test]
fn the_guard_of_a_start_is_dropped_once_with_each_way_of_ending() {
    type Way = fn(&Desk);
    let ways: [(&str, Way); 5] = [
        ("end", |d| d.talks().end(WINDOW, PLACE).unwrap()),
        ("close", |d| d.talks().close(WINDOW, PLACE)),
        ("close_of", |d| d.talks().close_of(WINDOW)),
        ("close_all", |d| d.talks().close_all()),
        // It goes on in a terminal, and that is another start.
        ("hand_over", |d| drop(d.talks().hand_over(WINDOW, PLACE).unwrap())),
    ];
    for (name, way) in ways {
        let mut desk = Desk::new(&["remembers"]);
        let starts = Starts::of(&mut desk, None);
        let panel = desk.started();
        desk.say("здравей");
        over(&panel, LastTurn::Done);
        assert!(starts.over().is_empty(), "{name}");
        way(&desk);
        starts.are_over(&[0]);
    }

    // It could act without asking the person, so it is ended.
    let mut desk = Desk::new(&["play=say"]);
    let bad = json!({ "type": "system", "subtype": "init", "permissionMode": "bypassPermissions" });
    desk.plays(&[bad]);
    let starts = Starts::of(&mut desk, None);
    let _panel = desk.started();
    desk.say("x");
    starts.are_over(&[0]);
}

#[test]
fn what_the_host_keeps_of_a_start_does_not_keep_the_program_running() {
    let mut desk = Desk::new(&[]);
    let starts = Starts::of(&mut desk, None);
    let _panel = desk.started();
    let held = process(starts.number(0));
    assert!(starts.holds(0, &held));
    desk.talks().close(WINDOW, PLACE);
    is_gone(&held);
    starts.are_over(&[0]);
    starts.holds_no_more(0, &held);
}

#[test]
fn a_start_that_windows_refuses_is_told_to_nobody() {
    let mut desk = Desk::new(&[]);
    desk.program = desk.root.path().join("claude.exe");
    std::fs::write(&desk.program, "no program").unwrap();
    let starts = Starts::of(&mut desk, None);
    let panel = desk.open(Opening::default());
    panel.until("the failure", |s| (s.top.server == Server::Failed).then_some(()));
    assert_eq!(*starts.before.lock().unwrap(), [PLACE]);
    assert!(starts.after.lock().unwrap().is_empty() && starts.over().is_empty());
}
