//! The kept texts of the sessions. Their first line ends with a sum of the rest, so a text that
//! is changed gets a new one; the panels then read it as one that they wrote themselves.

use serde_json::{Map, Value, json};
use std::ops::Range;

/// How the first lines begin, as the panels write them.
const TERMINAL: &str = "desk-terminal-kept 1 ";
const TALKS: [&str; 2] = ["desk-codex-kept 1 ", "desk-claude-kept 1 "];
const LONGEST_FIRST_LINE: usize = 100;
/// The largest text that the panels read, without its first line.
pub const LARGEST: usize = 4 * 1024 * 1024;
const HIDDEN: &str = "[имейл]";
/// Stands under the text of a terminal that came from another computer. The panel knows it by these
/// words: `WENT` in panels/terminal/src/starts.ts.
pub const WENT: &str = "──── Тук текстът мина на друг компютър ────";
/// The same in a conversation: `Entry::Brought` in panels/talk/core/src/view.rs.
const BROUGHT: &str = "brought";
/// For an email that is shorter than the word above.
const HIDDEN_SHORT: &str = "…";

/// The account of a conversation, by the name that the file has for it and by the one here.
pub type Accounts<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The text without the emails and without who was logged in, or nothing when it is damaged or is
/// not one of ours.
pub fn goes_out(bytes: &[u8], emails: &[String], accounts: Accounts) -> Option<Vec<u8>> {
    changed(bytes, |text| {
        let text = without(text, emails);
        with_head(&text, |head| {
            head["who"] = Value::Null;
            account(head, accounts);
            // The way to the project holds the name of the user of Windows.
            opened(head, "folder", "");
        })
    })
}

/// What a conversation gets on this computer.
pub struct Home<'a> {
    pub accounts: Accounts<'a>,
    /// Of the project.
    pub folder: &'a str,
    /// By which the program finds the conversation here: empty when no program here knows it.
    /// Nothing: the number of the text is good.
    pub number: Option<&'a str>,
    /// The record of the program came too, so it remembers all of the text.
    pub whole: bool,
}

/// The same text for this computer. When it has another number here, or none, a line at the end says
/// that it came from another computer: by it the panels know what the program does not remember.
pub fn comes_in(bytes: &[u8], home: &Home) -> Option<Vec<u8>> {
    let (begin, text) = whole(bytes)?;
    if begin.starts_with(TERMINAL) {
        // The program draws again what it remembers.
        let went = home.number.filter(|_| !home.whole).and_then(|_| went(begin, text));
        return Some(went.unwrap_or_else(|| bytes.into()));
    }
    // The first line is an object in each of ours. A list, or a number that is too large, does not open
    // here, and a panel would read it all the same.
    let first = text.split_once('\n').map_or(text, |(first, _)| first);
    serde_json::from_str::<Map<String, Value>>(first).ok()?;
    changed(bytes, |text| {
        let mut text = text.to_owned();
        if let (Some(number), Some(_)) = (home.number, head_of(&text)) {
            let mut line = json!({ "kind": BROUGHT, "knows": !number.is_empty() });
            if home.whole {
                line["whole"] = true.into();
            }
            text = format!("{}\n{line}", before_the_line(&text));
        }
        with_head(&text, |head| {
            account(head, home.accounts);
            opened(head, "folder", home.folder);
            if let Some(number) = home.number {
                opened(head, "id", number);
            }
            // One that nobody here knew is not in a terminal of this computer.
            if let (true, Some(open)) =
                (home.whole || home.number == Some(""), head["open"].as_object_mut())
            {
                open.remove("handed");
            }
            // Without this word the person approves. Who does is chosen on this computer, also for a
            // file that says that this one made it: anybody can write that.
            if let Some(open) = head["open"].as_object_mut() {
                open.remove("approves");
            }
        })
    })
}

/// The line under a text of a terminal, or nothing when it stands there already.
fn went(begin: &str, text: &str) -> Option<Vec<u8>> {
    if text.is_empty() || before_the_line(text).len() < text.len() {
        return None;
    }
    let mut all = format!("{text}\n{WENT}");
    let mut begin = begin.to_owned();
    if all.len() > LARGEST {
        // The oldest lines give it their room, as when the panel itself has too much.
        let from = all.as_bytes()[all.len() - LARGEST - 1..].iter().position(|b| *b == b'\n')?;
        all.drain(..all.len() - LARGEST + from);
        begin.replace_range(begin.rfind(' ')? + 1.., "1");
    }
    Some(format!("{begin} {}\n{all}", sum(&all)).into_bytes())
}

/// Without the line at the end that says that it came from another computer.
fn before_the_line(text: &str) -> &str {
    let Some((before, last)) = text.rsplit_once('\n') else { return text };
    let brought = || serde_json::from_str::<Value>(last).is_ok_and(|l| l["kind"] == BROUGHT);
    if last == WENT || brought() { before } else { text }
}

/// What a person sees of it, and nothing of when, where and with which account it was written, nor
/// that it was on another computer. So it is the same on both.
pub fn stands(bytes: &[u8], emails: &[String]) -> Option<String> {
    let (_, text) = whole(bytes)?;
    Some(with_head(&without(before_the_line(text), emails), |head| {
        for what in ["account", "who", "open"] {
            head[what] = Value::Null;
        }
    }))
}

fn account(head: &mut Value, accounts: Accounts) {
    if let Some(name) = head["account"].as_str().and_then(accounts) {
        head["account"] = name.into();
    }
}

/// Changes a word in what the program said of the opened conversation, when it has this word.
fn opened(head: &mut Value, what: &str, to: &str) {
    if head["open"][what].is_string() {
        head["open"][what] = to.into();
    }
}

/// The first line without its sum, and the text. Nothing when the sum says otherwise.
fn whole(bytes: &[u8]) -> Option<(&str, &str)> {
    let (first, text) = std::str::from_utf8(bytes).ok()?.split_once('\n')?;
    let (begin, of) = first.rsplit_once(' ')?;
    let ours = first.len() <= LONGEST_FIRST_LINE
        && (first.starts_with(TERMINAL) || TALKS.iter().any(|talk| first.starts_with(talk)));
    (ours && text.len() <= LARGEST && of == sum(text)).then_some((begin, text))
}

fn changed(bytes: &[u8], change: impl FnOnce(&str) -> String) -> Option<Vec<u8>> {
    let (begin, text) = whole(bytes)?;
    let text = change(text);
    Some(format!("{begin} {}\n{text}", sum(&text)).into_bytes())
}

/// FNV-1a, as the panels count it.
fn sum(text: &str) -> String {
    let sum = text
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |s, b| (s ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    format!("{sum:016x}")
}

/// The first line of a conversation. A line that was not sent, or a queue, has none. Known by the word
/// without which no panel reads it: one that has no `who` is read as one with nobody.
fn head_of(text: &str) -> Option<Value> {
    let first = text.split_once('\n').map_or(text, |(first, _)| first);
    let head = serde_json::from_str::<Value>(first).ok();
    head.filter(|h| h.get("account").is_some())
}

/// Changes the first line of a conversation. What has no such line, stays.
fn with_head(text: &str, change: impl FnOnce(&mut Value)) -> String {
    let said = text.split_once('\n').map(|(_, said)| said);
    let Some(mut head) = head_of(text) else { return text.into() };
    change(&mut head);
    let mut first = head.to_string();
    let Some(mut said) = said else { return first };
    if first.len() + 1 + said.len() > LARGEST {
        head["cut"] = true.into();
        first = head.to_string();
        // The oldest parts go, as when the panel itself has too much.
        while first.len() + 1 + said.len() > LARGEST {
            said = said.split_once('\n').map_or("", |(_, rest)| rest);
        }
    }
    if said.is_empty() { first } else { format!("{first}\n{said}") }
}

/// Puts a word in the place of each of these emails, also of one that a colour or the end of a
/// line cuts in two. The text does not become longer.
pub fn without(text: &str, emails: &[String]) -> String {
    let emails = emails.iter().filter(|email| email.trim().contains('@'));
    emails.fold(text.into(), |text, email| without_one(&text, email.trim()))
}

fn without_one(text: &str, email: &str) -> String {
    let small = |c: char| c.to_lowercase().next().unwrap_or(c);
    let wanted: Vec<char> = email.chars().map(small).collect();
    let seen = seen(text);
    let hidden = if email.len() < HIDDEN.len() { HIDDEN_SHORT } else { HIDDEN };
    let (mut all, mut done, mut i) = (String::with_capacity(text.len()), 0, 0);
    while i + wanted.len() <= seen.len() {
        let here = &seen[i..i + wanted.len()];
        if !here.iter().zip(&wanted).all(|((c, _), w)| small(*c) == *w) {
            i += 1;
            continue;
        }
        all += &text[done..here[0].1.start];
        all += hidden;
        // What was between its letters stays: a colour that began must also end.
        for pair in here.windows(2) {
            all += &text[pair[0].1.end..pair[1].1.start];
        }
        done = here[here.len() - 1].1.end;
        i += wanted.len();
    }
    all += &text[done..];
    all
}

/// The letters that a person sees, and where they are: without the ends of lines and the colours.
fn seen(text: &str) -> Vec<(char, Range<usize>)> {
    let mut seen = vec![];
    let mut rest = text.char_indices();
    while let Some((at, c)) = rest.next() {
        match c {
            '\n' | '\r' => {}
            '\u{1b}' => while rest.next().is_some_and(|(_, c)| c != 'm') {},
            c => seen.push((c, at..at + c.len_utf8())),
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use desk_talk::kept::{Files, Form, Head};
    use desk_talk::{Entry, Line, Own};
    use serde_json::{Value, json};

    /// The code of the terminal itself, so that these tests fail when its form changes.
    #[allow(dead_code)]
    #[path = "../../../../../panels/terminal/bridge/src/kept.rs"]
    mod terminal;

    const CODEX: Form = Form { name: "codex", first: "desk-codex-kept 1" };

    #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
    struct Nothing;
    impl Own for Nothing {}

    fn emails() -> Vec<String> {
        vec!["maria.izmislen@example.invalid".into()]
    }

    fn same(id: &str) -> Option<String> {
        Some(id.into())
    }

    const HERE: Home =
        Home {
            accounts: &same, folder: "D:\\Проект", number: Some("number-2"), whole: false
        };

    fn terminal_text(text: &str) -> Vec<u8> {
        terminal_kept(text, true)
    }

    fn terminal_kept(text: &str, cut: bool) -> Vec<u8> {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().to_path_buf();
        terminal::Keeper::new(move |_| Some(path.clone())).keep("session-1", text, cut).unwrap();
        std::fs::read(folder.path().join("terminal-session-1.kept")).unwrap()
    }

    fn as_the_terminal_reads(bytes: &[u8]) -> terminal::Kept {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("terminal-session-1.kept"), bytes).unwrap();
        let path = folder.path().to_path_buf();
        terminal::Keeper::new(move |_| Some(path.clone())).kept("session-1").unwrap().unwrap()
    }

    #[test]
    fn an_email_goes_also_when_it_is_cut_by_a_colour_or_by_the_end_of_a_line() {
        let shown = "[имейл]";
        for (text, after) in [
            ("a maria.izmislen@example.invalid b", format!("a {shown} b")),
            ("Maria.Izmislen@EXAMPLE.invalid's Organization", format!("{shown}'s Organization")),
            ("maria.izm\nislen@example.invalid", format!("{shown}\n")),
            (
                "maria.\u{1b}[31mizmislen\u{1b}[0m@example.invalid!",
                format!("{shown}\u{1b}[31m\u{1b}[0m!"),
            ),
            ("maria.izmislen@example", "maria.izmislen@example".to_string()),
            ("", String::new()),
        ] {
            assert_eq!(without(text, &emails()), after);
        }
        let short = without("x a@b.bg y", &["a@b.bg".into()]);
        assert!(!short.contains("a@b.bg") && short.len() <= "x a@b.bg y".len(), "{short}");
        assert_eq!(without("нищо", &["".into(), "  ".into()]), "нищо");
    }

    #[test]
    fn a_text_of_a_terminal_loses_the_email_and_the_terminal_still_reads_it() {
        let text = "Welcome \u{1b}[1mmaria.izmislen@example.invalid\u{1b}[0m\nред ѝ\n";
        let out = goes_out(&terminal_text(text), &emails(), &same).unwrap();
        let read = as_the_terminal_reads(&out);
        assert_eq!(read.text, "Welcome \u{1b}[1m[имейл]\u{1b}[0m\nред ѝ\n");
        assert!(read.cut, "what it says of the beginning stays");
        let home = Home { number: None, ..HERE };
        assert_eq!(comes_in(&out, &home).unwrap(), out, "a terminal has no account");
        assert_eq!(stands(&out, &emails()).unwrap(), read.text);
    }

    #[test]
    fn a_conversation_loses_who_was_logged_in_and_changes_its_account() {
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-7", CODEX).unwrap();
        let head = Head {
            account: "codex-3".into(),
            account_name: "Codex · Превод".into(),
            who: Some(json!({ "email": "maria.izmislen@example.invalid", "plan": "plus" })),
            open: json!({ "id": "conversation-1", "folder": "C:\\Users\\ana\\проект" }),
            fill: None,
            going: false,
            cut: false,
        };
        let said: Entry<Nothing> = Entry::Answer {
            text: "ти си maria.izmislen@example.invalid".into(),
            finished: true,
            by: None,
        };
        files.write(&desk_talk::kept::body(head, &[said])).unwrap();
        let path = folder.path().join("codex-session-7.kept");

        let before = std::fs::read(&path).unwrap();
        let out = goes_out(&before, &emails(), &|id| (id == "codex-3").then(|| "Превод".into()));
        let out = out.unwrap();
        let shown = String::from_utf8_lossy(&out);
        assert!(!shown.contains("izmislen") && !shown.contains("Users"), "{shown}");
        let accounts = |name: &str| (name == "Превод").then(|| "codex-9".into());
        let home = Home {
            accounts: &accounts,
            folder: "D:\\Проект",
            number: Some("number-2"),
            whole: false,
        };
        let inside = comes_in(&out, &home).unwrap();
        std::fs::write(&path, &inside).unwrap();
        // Another account, folder and number: he sees the same conversation.
        let stands = |bytes: &[u8]| stands(bytes, &emails()).unwrap();
        assert!(stands(&before) == stands(&out) && stands(&out) == stands(&inside));
        let read = files.read::<Value, Value, Nothing>().unwrap().unwrap();
        assert_eq!((read.head.account.as_str(), read.head.who), ("codex-9", None));
        assert_eq!(read.head.account_name, "Codex · Превод");
        assert_eq!(read.head.open, json!({ "id": "number-2", "folder": "D:\\Проект" }));
        assert_eq!(
            read.entries,
            [
                Entry::Answer { text: "ти си [имейл]".into(), finished: true, by: None },
                Entry::Brought { knows: true, turns: 0, given: false, whole: false },
            ]
        );
        let nobody = Home { accounts: &|_| None, folder: "", number: None, whole: false };
        assert_eq!(comes_in(&out, &nobody).unwrap(), out, "what is not here keeps its name");
    }

    /// The panels take the number for theirs when it stands there, and ask the program for it. In a
    /// terminal of this computer it was not opened either.
    #[test]
    fn a_conversation_that_no_program_here_knows_has_no_number_and_in_none_does_the_program_approve()
     {
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-7", CODEX).unwrap();
        let open = json!({ "handed": true, "id": "conversation-1", "folder": "", "model": "x", "approves": "claude" });
        let head = Head {
            account: "a".into(),
            account_name: "A".into(),
            who: None::<Value>,
            open,
            fill: None,
            going: false,
            cut: false,
        };
        let said: Entry<Nothing> =
            Entry::Answer { text: "готово е".into(), finished: true, by: None };
        files.write(&desk_talk::kept::body(head, &[said])).unwrap();
        let path = folder.path().join("codex-session-7.kept");
        let bytes = std::fs::read(&path).unwrap();
        for (number, whole, open, entries) in [
            (
                None,
                false,
                json!({ "handed": true, "id": "conversation-1", "folder": "", "model": "x" }),
                1,
            ),
            // With the line that says that it came.
            (Some("2"), false, json!({ "handed": true, "id": "2", "folder": "", "model": "x" }), 2),
            (Some(""), false, json!({ "id": "", "folder": "", "model": "x" }), 2),
            // Its record came: with the number of the file, or with the same one of here.
            (Some("3"), true, json!({ "id": "3", "folder": "", "model": "x" }), 2),
            (None, true, json!({ "id": "conversation-1", "folder": "", "model": "x" }), 1),
        ] {
            let home = Home { accounts: &|_| None, folder: "", number, whole };
            std::fs::write(&path, comes_in(&bytes, &home).unwrap()).unwrap();
            let read = files.read::<Value, Value, Nothing>().unwrap().unwrap();
            assert_eq!((read.head.open, read.entries.len()), (open, entries));
        }
    }

    /// Whoever made the file may have let Claude Code approve by itself. Here that is chosen anew, also
    /// for a file that says that this computer made it: anybody can write that.
    #[test]
    fn who_approves_does_not_come_with_a_text() {
        const CLAUDE: Form = Form { name: "claude", first: "desk-claude-kept 1" };
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-7", CLAUDE).unwrap();
        let open = json!({ "id": "1", "folder": "", "effort": "high", "approves": "claude" });
        let head = Head {
            account: "a".into(),
            account_name: "A".into(),
            who: None::<Value>,
            open,
            fill: None,
            going: false,
            cut: false,
        };
        let said: Entry<Nothing> =
            Entry::Answer { text: "готово е".into(), finished: true, by: None };
        files.write(&desk_talk::kept::body(head, &[said])).unwrap();
        let path = folder.path().join("claude-session-7.kept");
        let bytes = std::fs::read(&path).unwrap();
        for (number, id) in [(None, "1"), (Some("2"), "2"), (Some(""), "")] {
            let home = Home { accounts: &|_| None, folder: "", number, whole: false };
            let here = comes_in(&bytes, &home).unwrap();
            assert_eq!(stands(&here, &[]), stands(&bytes, &[]));
            std::fs::write(&path, here).unwrap();
            let read = files.read::<Value, Value, Nothing>().unwrap().unwrap();
            assert_eq!(read.head.open, json!({ "id": id, "folder": "", "effort": "high" }));
        }
    }

    /// The measure is what a panel reads, and not what it writes: whatever it would open as a
    /// conversation is seen here as one, or does not come in.
    #[test]
    fn no_text_that_a_panel_reads_comes_in_unseen() {
        const CLAUDE: Form = Form { name: "claude", first: "desk-claude-kept 1" };
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-7", CLAUDE).unwrap();
        let path = folder.path().join("claude-session-7.kept");
        let open = r#"{"id":"1","folder":"","handed":true,"approves":"claude"}"#;
        let usual = [
            ("account", r#""a""#),
            ("account_name", r#""A""#),
            ("who", "null"),
            ("open", open),
            ("fill", "null"),
            ("going", "false"),
            ("cut", "false"),
        ];
        let object = |parts: &[(&str, &str)]| {
            let parts: Vec<_> = parts.iter().map(|(n, what)| format!("\"{n}\":{what}")).collect();
            format!("{{{}}}", parts.join(","))
        };
        let mut heads = vec![object(&usual), format!(" \t{} ", object(&usual))];
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        let odd = ["null", "0", "1e999", r#""\ud800""#, r#""""#, "[]", "{}", &deep];
        for (at, &(name, own)) in usual.iter().enumerate() {
            let signs: String = name.bytes().map(|b| format!("\\u{b:04x}")).collect();
            let mut without = usual.to_vec();
            without.remove(at);
            heads.push(object(&without));
            // Twice, and with a name that is written in signs.
            heads.push(object(&[&usual[..], &[(name, own)]].concat()));
            without.push((&signs, own));
            heads.push(object(&without));
            for what in odd {
                let mut other = usual;
                other[at].1 = what;
                heads.push(object(&other));
            }
        }
        // A word that no panel knows, and the same as a list, whole and cut.
        heads.extend(odd.map(|what| object(&[&usual[..], &[("more", what)]].concat())));
        for many in 0..=usual.len() {
            let list: Vec<_> = usual[..many].iter().map(|(_, what)| *what).collect();
            heads.push(format!("[{}]", list.join(",")));
        }
        let said = r#"{"kind":"answer","text":"готово е","finished":true,"by":null}"#;
        let (mut read, mut refused) = (0, 0);
        for (head, end) in heads.iter().flat_map(|head| [(head, "\n"), (head, "\r\n")]) {
            let body = format!("{head}{end}{said}");
            let bytes = format!("{} 5 {}\n{body}", CLAUDE.first, sum(&body));
            let reads = |bytes: &[u8]| {
                std::fs::write(&path, bytes).unwrap();
                files.look::<Value, Value, Nothing>().ok().flatten()
            };
            let before = reads(bytes.as_bytes()).is_some();
            read += usize::from(before);
            for number in ["", "2"] {
                let home =
                    Home { accounts: &|_| None, folder: "", number: Some(number), whole: false };
                let Some(here) = comes_in(bytes.as_bytes(), &home) else {
                    refused += usize::from(before);
                    continue;
                };
                let Some(after) = reads(&here) else { continue };
                assert!(after.is_brought(), "{head}");
                let open = after.head.open;
                assert_eq!(open.get("approves"), None, "{head}");
                assert!(open.get("id").is_none_or(|id| id == number), "{head}");
            }
            // By a file that says that this computer made it.
            let home = Home { accounts: &|_| None, folder: "", number: None, whole: false };
            let after = comes_in(bytes.as_bytes(), &home).and_then(|here| reads(&here));
            assert!(after.is_none_or(|after| after.head.open.get("approves").is_none()), "{head}");
        }
        // Else this test would say nothing.
        assert!(read > 40 && refused > 4, "{read} are read, {refused} refused");
    }

    /// The number of the other computer is good for nothing here: the panels know it by this line.
    #[test]
    fn a_text_of_another_computer_ends_with_a_line_that_says_so_and_differs_by_nothing_else() {
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-7", CODEX).unwrap();
        let head = |open| Head {
            account: "a".into(),
            account_name: "A".into(),
            who: None::<Value>,
            open,
            fill: None,
            going: false,
            cut: false,
        };
        let said = |text: &str| -> Entry<Nothing> {
            Entry::Answer { text: text.into(), finished: true, by: None }
        };
        let open = json!({ "id": "conversation-1", "folder": "" });
        files.write(&desk_talk::kept::body(head(open), &[said("готово е")])).unwrap();
        let path = folder.path().join("codex-session-7.kept");
        let bytes = std::fs::read(&path).unwrap();
        let home = |number| Home { accounts: &|_| None, folder: "", number, whole: false };
        let read = |bytes: &[u8]| {
            std::fs::write(&path, bytes).unwrap();
            files.read::<Value, Value, Nothing>().unwrap().unwrap().entries
        };
        let line = |knows| Entry::Brought { knows, turns: 0, given: false, whole: false };

        assert_eq!(read(&comes_in(&bytes, &home(None)).unwrap()), [said("готово е")]);
        let new = comes_in(&bytes, &home(Some(""))).unwrap();
        assert_eq!(read(&new), [said("готово е"), line(false)]);
        // Once more to a session that is there, before anything was said: one line, and the right one.
        let there = comes_in(&new, &home(Some("2"))).unwrap();
        assert_eq!(read(&there), [said("готово е"), line(true)]);
        let stands = |bytes: &[u8]| stands(bytes, &[]).unwrap();
        assert!(stands(&bytes) == stands(&new) && stands(&new) == stands(&there));

        // What was said after it is another text, and the line in it stays.
        let open = json!({ "id": "2", "folder": "" });
        let more = [said("готово е"), line(false), said("още")];
        files.write(&desk_talk::kept::body(head(open), &more)).unwrap();
        let after = std::fs::read(&path).unwrap();
        assert!(stands(&after) != stands(&bytes));
        let [first, second, third] = more;
        let again = comes_in(&after, &home(Some(""))).unwrap();
        assert_eq!(read(&again), [first, second, third, line(false)]);
    }

    #[test]
    fn a_terminal_of_another_computer_ends_with_a_line_that_says_so() {
        let home = |number| Home { accounts: &|_| None, folder: "", number, whole: false };
        let bytes = terminal_kept("PS> dir\nпапка", false);
        let first = |bytes: &[u8]| {
            std::str::from_utf8(bytes).unwrap().split_once('\n').unwrap().1.to_owned()
        };
        assert_eq!(comes_in(&bytes, &home(None)).unwrap(), bytes);
        let there = comes_in(&bytes, &home(Some(""))).unwrap();
        assert_eq!(first(&there), format!("PS> dir\nпапка\n{WENT}"));
        assert_eq!(comes_in(&there, &home(Some("2"))).unwrap(), there, "it is not said twice");
        assert_eq!(stands(&there, &[]), stands(&bytes, &[]));
        // The panel of the terminal reads it.
        let read = as_the_terminal_reads(&there);
        assert_eq!((read.text, read.cut), (first(&there), false));

        // The whole of what a panel reads: the oldest lines give their room.
        let long = "ред\n".repeat(LARGEST / "ред\n".len());
        let there = comes_in(&terminal_kept(&long, false), &home(Some(""))).unwrap();
        let read = as_the_terminal_reads(&there);
        assert!(read.cut && read.text.starts_with("ред\n") && read.text.ends_with(WENT));
    }

    #[test]
    fn a_line_that_was_not_sent_stays_as_it_is() {
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-7", CODEX).unwrap();
        let line = Line { text: "два\nреда".into(), ..Line::default() };
        files.write_line(&line).unwrap();
        let path = folder.path().join("codex-session-7.line");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(goes_out(&bytes, &emails(), &same).unwrap(), bytes);
        assert_eq!(comes_in(&bytes, &HERE).unwrap(), bytes);
    }

    #[test]
    fn a_text_that_is_damaged_or_of_another_form_does_not_go() {
        let good = terminal_text("ред");
        for bad in [
            [&good[..], b"x"].concat(),
            good[..good.len() - 1].to_vec(),
            b"desk-terminal-kept 2 1 0 0000000000000000\n".to_vec(),
            b"nothing of ours".to_vec(),
            vec![],
            vec![0xff, b'\n'],
        ] {
            assert_eq!(goes_out(&bad, &emails(), &same), None);
            assert_eq!(comes_in(&bad, &HERE), None);
        }
    }

    #[test]
    fn a_conversation_that_becomes_too_long_loses_its_oldest_part_and_says_so() {
        let folder = tempfile::tempdir().unwrap();
        let files = Files::of(folder.path(), "session-7", CODEX).unwrap();
        let head = Head {
            account: "a".into(),
            account_name: "a".into(),
            who: None::<Value>,
            open: Value::Null,
            fill: None,
            going: false,
            cut: false,
        };
        let long = |n: usize, text: &str| Entry::<Nothing>::Answer {
            text: text.repeat(n),
            finished: true,
            by: None,
        };
        let first = long(1000, "a");
        let room =
            LARGEST - 1 - desk_talk::kept::body(head.clone(), &[first.clone(), long(1, "")]).len();
        let whole = desk_talk::kept::body(head, &[first, long(room, "b")]);
        assert_eq!(whole.len(), LARGEST - 1, "the panel counts one more");
        files.write(&whole).unwrap();
        let path = folder.path().join("codex-session-7.kept");
        let accounts = |_: &str| Some("a much longer name of an account".into());
        let home = Home { accounts: &accounts, ..HERE };
        let longer = comes_in(&std::fs::read(&path).unwrap(), &home).unwrap();
        std::fs::write(&path, longer).unwrap();
        let read = files.read::<Value, Value, Nothing>().unwrap().unwrap();
        assert!(read.head.cut);
        assert!(matches!(read.entries[..], [Entry::Answer { .. }, Entry::Brought { .. }]));
    }
}
