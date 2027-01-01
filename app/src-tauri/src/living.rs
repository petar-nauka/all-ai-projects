//! How many processes the conversations have, for the diagnostic view. Their panels give no
//! number. The server of Codex is a child of this program whose command line ends with
//! `app-server`, and Claude Code outside a terminal is one that asks for its permissions on the
//! same pipe; with each is counted all that came from it.

use std::collections::BTreeMap;
use std::mem::{size_of, zeroed};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows_sys::Wdk::System::Threading::{
    NtQueryInformationProcess, ProcessCommandLineInformation,
};
use windows_sys::Win32::Foundation::{INVALID_HANDLE_VALUE, UNICODE_STRING};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

const SERVER: &str = "app-server";
const ASKS_HERE: &str = "--permission-prompt-tool stdio";
/// Windows gives it to each console program without a window. Nobody has started it.
const CONSOLE: &str = "conhost.exe";

struct Process {
    parent: u32,
    name: String,
}

/// `None` when Windows did not say.
pub fn of_talks() -> Option<usize> {
    let all = processes()?;
    let own = std::process::id();
    let is_server = |id: u32| command_line(id).is_some_and(|line| talks(&line));
    Some(families(&all, own, is_server))
}

/// Whether the program with this command line serves a conversation.
fn talks(line: &str) -> bool {
    line.trim_end().ends_with(SERVER) || line.contains(ASKS_HERE)
}

fn families(all: &BTreeMap<u32, Process>, own: u32, is_server: impl Fn(u32) -> bool) -> usize {
    let children = |of: u32| {
        let found = all
            .iter()
            .filter(move |(id, p)| p.parent == of && **id != of);
        found
            .filter(|(_, p)| !p.name.eq_ignore_ascii_case(CONSOLE))
            .map(|(id, _)| *id)
    };
    let mut found: Vec<u32> = children(own).filter(|id| is_server(*id)).collect();
    let mut at = 0;
    while let Some(&id) = found.get(at) {
        let more: Vec<_> = children(id).filter(|c| !found.contains(c)).collect();
        found.extend(more);
        at += 1;
    }
    found.len()
}

fn processes() -> Option<BTreeMap<u32, Process>> {
    // SAFETY: the snapshot is owned from here on, and the entry has the size that it says.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let snapshot = OwnedHandle::from_raw_handle(snapshot);
        let mut entry: PROCESSENTRY32W = zeroed();
        entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
        let mut all = BTreeMap::new();
        let mut more = Process32FirstW(snapshot.as_raw_handle(), &mut entry);
        while more != 0 {
            let end = entry.szExeFile.iter().position(|c| *c == 0);
            let name = String::from_utf16_lossy(&entry.szExeFile[..end.unwrap_or(0)]);
            let parent = entry.th32ParentProcessID;
            all.insert(entry.th32ProcessID, Process { parent, name });
            more = Process32NextW(snapshot.as_raw_handle(), &mut entry);
        }
        Some(all)
    }
}

/// Asked only for children of this program.
fn command_line(id: u32) -> Option<String> {
    // SAFETY: the answer is a string whose letters stand in the same buffer after it. The
    // buffer has whole 8 bytes, as the pointer in that string wants.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
        if process.is_null() {
            return None;
        }
        let process = OwnedHandle::from_raw_handle(process);
        // The longest command line of Windows is 32767 letters.
        let mut answer = vec![0u64; 8200];
        let mut length = 0;
        let status = NtQueryInformationProcess(
            process.as_raw_handle(),
            ProcessCommandLineInformation,
            answer.as_mut_ptr().cast(),
            size_of_val(&answer[..]) as u32,
            &mut length,
        );
        if status < 0 {
            return None;
        }
        let text = &*answer.as_ptr().cast::<UNICODE_STRING>();
        let letters = std::slice::from_raw_parts(text.Buffer, usize::from(text.Length / 2));
        Some(String::from_utf16_lossy(letters))
    }
}

#[tauri::command(async)]
pub fn talk_processes() -> Option<usize> {
    of_talks()
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_core::profile::{Client, four_logins};
    use desk_core::programs::find;
    use desk_core::start::{Conversation, Way, describe};
    use desk_core::store::Store;
    use std::process::{Command, Stdio};

    #[test]
    fn a_server_is_counted_with_all_that_came_from_it() {
        let one = |id, parent, name: &str| {
            (
                id,
                Process {
                    parent,
                    name: name.into(),
                },
            )
        };
        let all = BTreeMap::from([
            one(1, 0, "project-desk.exe"),
            one(2, 1, "codex.exe"),
            one(3, 2, "codex.exe"),
            one(4, 3, "git.exe"),
            one(5, 2, "ConHost.exe"),
            // In a terminal, and of another window.
            one(6, 1, "codex.exe"),
            one(7, 6, "git.exe"),
            one(8, 9, "codex.exe"),
        ]);
        assert_eq!(families(&all, 1, |id| [2, 8].contains(&id)), 3);
        assert_eq!(families(&all, 1, |_| false), 0);
    }

    #[test]
    fn a_conversation_is_told_from_a_terminal_by_its_command_line() {
        let all = tempfile::tempdir().unwrap();
        let [root, project] = ["data", "project"].map(|n| all.path().join(n));
        for folder in [&root, &project] {
            std::fs::create_dir(folder).unwrap();
        }
        std::fs::write(all.path().join("claude.exe"), "never run").unwrap();
        let installed = find(Client::ClaudeCode, all.path().as_os_str()).unwrap();
        let logins = four_logins();
        let claude = logins.iter().find(|p| p.client == Client::ClaudeCode);
        let (store, claude) = (Store { root }, claude.unwrap());
        store.prepare(&logins).unwrap();
        let line = |way| {
            let what = Conversation::Return("0199f3a2-7c11-7d02-9b1e-5a3c2f7e8d10".into());
            let start = describe(&store, claude, &installed, &project, way, &what, []);
            let words = start.unwrap().arguments;
            words
                .iter()
                .map(|w| format!("{} ", w.display()))
                .collect::<String>()
        };
        assert!(
            talks(&line(Way::Conversation)),
            "{}",
            line(Way::Conversation)
        );
        assert!(!talks(&line(Way::Terminal)));
        assert!(talks("codex.exe app-server "));
        assert!(!talks("codex.exe resume"));
    }

    #[test]
    fn windows_tells_the_command_line_of_a_child() {
        // Waits for its input, which is a pipe held here.
        let mut child = Command::new("cmd.exe")
            .args(["/d", "/q", "/k", "rem", SERVER])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let line = command_line(child.id()).unwrap();
        let count = of_talks();
        drop(child.stdin.take());
        child.wait().unwrap();
        assert!(line.trim_end().ends_with("rem app-server"), "{line}");
        assert_eq!(count, Some(1));
    }
}
