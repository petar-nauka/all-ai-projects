//! The settings of a repository of Git. In them a line can name a program that Git starts by
//! itself, and an address can hold a login. So only a fixed list travels.

use std::iter::Peekable;
use std::str::Chars;

/// What travels. Nothing here names a program or a place on the disk.
const CORE: [&str; 11] = [
    "repositoryformatversion",
    "filemode",
    "bare",
    "logallrefupdates",
    "symlinks",
    "ignorecase",
    "autocrlf",
    "eol",
    "safecrlf",
    "longpaths",
    "precomposeunicode",
];
const EXTENSIONS: [&str; 3] = ["objectformat", "refstorage", "partialclone"];
const REMOTE: [&str; 7] =
    ["url", "pushurl", "fetch", "push", "tagopt", "promisor", "partialclonefilter"];
const BRANCH: [&str; 3] = ["remote", "merge", "description"];

/// One setting. Without a value it is what Git reads as "yes".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    /// In small letters, as Git compares it.
    pub section: String,
    pub part: Option<String>,
    pub key: String,
    pub value: Option<String>,
}

impl Setting {
    fn listed(&self) -> bool {
        let keys: &[&str] = match (self.section.as_str(), &self.part) {
            ("core", None) => &CORE,
            ("extensions", None) => &EXTENSIONS,
            ("remote", Some(_)) => &REMOTE,
            ("branch", Some(_)) => &BRANCH,
            _ => &[],
        };
        keys.contains(&self.key.as_str())
    }

    fn name(&self) -> String {
        // Some name an address, and it may hold a login.
        let shown =
            |part: &String| if part.contains(['@', ':']) { "…".into() } else { part.clone() };
        let part = self.part.as_ref().map(|part| shown(part) + ".").unwrap_or_default();
        format!("{}.{part}{}", self.section, self.key)
    }

    fn is_address(&self) -> bool {
        self.section == "remote" && ["url", "pushurl"].contains(&self.key.as_str())
    }
}

/// Nothing when it is not in the form of Git.
pub fn read(text: &str) -> Option<Vec<Setting>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n");
    let mut rest = text.chars().peekable();
    let mut section = None;
    let mut all = vec![];
    while let Some(&c) = rest.peek() {
        match c {
            c if c.is_whitespace() => {
                rest.next();
            }
            '#' | ';' => while rest.next().is_some_and(|c| c != '\n') {},
            '[' => section = Some(heading(&mut rest)?),
            c if c.is_ascii_alphabetic() => {
                let (section, part) = section.clone()?;
                let (key, value) = pair(&mut rest)?;
                all.push(Setting { section, part, key, value });
            }
            _ => return None,
        }
    }
    Some(all)
}

fn heading(rest: &mut Peekable<Chars>) -> Option<(String, Option<String>)> {
    rest.next();
    let mut name = String::new();
    loop {
        match rest.next()? {
            ']' => break,
            ' ' | '\t' => {
                while matches!(rest.peek(), Some(' ' | '\t')) {
                    rest.next();
                }
                let part = (rest.next()? == '"').then(|| quoted(rest))??;
                return (rest.next()? == ']' && !name.is_empty())
                    .then(|| (name.to_lowercase(), Some(part)));
            }
            c if c.is_ascii_alphanumeric() || c == '-' || c == '.' => name.push(c),
            _ => return None,
        }
    }
    let name = name.to_lowercase();
    // The old way of writing a part.
    match name.split_once('.') {
        Some((section, part)) => Some((section.into(), Some(part.into()))),
        None => (!name.is_empty()).then_some((name, None)),
    }
}

/// The name of a part, after its first quotation mark.
fn quoted(rest: &mut Peekable<Chars>) -> Option<String> {
    let mut part = String::new();
    loop {
        match rest.next()? {
            '"' => return Some(part),
            '\n' => return None,
            '\\' => part.push(rest.next()?),
            c => part.push(c),
        }
    }
}

fn pair(rest: &mut Peekable<Chars>) -> Option<(String, Option<String>)> {
    let mut key = String::new();
    while let Some(c) = rest.next_if(|c| c.is_ascii_alphanumeric() || *c == '-') {
        key.push(c.to_ascii_lowercase());
    }
    while rest.next_if(|c| *c == ' ' || *c == '\t').is_some() {}
    match rest.next() {
        None | Some('\n') => return Some((key, None)),
        Some('#' | ';') => {
            while rest.next().is_some_and(|c| c != '\n') {}
            return Some((key, None));
        }
        Some('=') => {}
        Some(_) => return None,
    }
    let (mut value, mut blanks, mut inside) = (String::new(), String::new(), false);
    loop {
        let c = match rest.next() {
            None | Some('\n') if inside => return None,
            None | Some('\n') => break,
            Some('#' | ';') if !inside => {
                while rest.next().is_some_and(|c| c != '\n') {}
                break;
            }
            Some('"') => {
                inside = !inside;
                value.push_str(&std::mem::take(&mut blanks));
                continue;
            }
            Some('\\') => match rest.next()? {
                '\n' => continue,
                'n' => '\n',
                't' => '\t',
                'b' => '\u{8}',
                c @ ('"' | '\\') => c,
                _ => return None,
            },
            // At the end they do not count, and it is not known yet whether this is the end.
            Some(c) if c.is_whitespace() && !inside => {
                if !value.is_empty() {
                    blanks.push(c);
                }
                continue;
            }
            Some(c) => c,
        };
        value.push_str(&std::mem::take(&mut blanks));
        value.push(c);
    }
    Some((key, Some(value)))
}

pub fn write(settings: &[Setting]) -> String {
    let mut text = String::new();
    let mut last = None;
    for s in settings {
        let heading = (&s.section, &s.part);
        if last != Some(heading) {
            text += &match &s.part {
                Some(part) => {
                    let part = part.replace('\\', "\\\\").replace('"', "\\\"");
                    format!("[{} \"{part}\"]\n", s.section)
                }
                None => format!("[{}]\n", s.section),
            };
            last = Some(heading);
        }
        text += &match &s.value {
            Some(value) => format!("\t{} = \"{}\"\n", s.key, escaped(value)),
            None => format!("\t{}\n", s.key),
        };
    }
    text
}

fn escaped(value: &str) -> String {
    let mut text = String::new();
    for c in value.chars() {
        match c {
            '\n' => text += "\\n",
            '\t' => text += "\\t",
            '\u{8}' => text += "\\b",
            '"' | '\\' => text.extend(['\\', c]),
            c => text.push(c),
        }
    }
    text
}

/// Those that start nothing, their addresses without a login, and the names of the others.
pub fn travels(settings: &[Setting]) -> (Vec<Setting>, Vec<String>) {
    let kept = |s: &Setting| {
        let value = s.value.as_deref().unwrap_or_default();
        let good = match (s.is_address(), s.section.as_str(), s.key.as_str()) {
            (true, ..) => return Some(Setting { value: Some(address(value)?), ..s.clone() }),
            // The name of a remote, and not an address in its place.
            (_, "branch", "remote") => !value.contains([':', '\\', '@']) && !value.starts_with('-'),
            _ => true,
        };
        (good && s.listed()).then(|| s.clone())
    };
    // A remote whose address does not travel is no remote there.
    let nowhere = |s: &Setting| {
        let same = |a: &&Setting| a.section == s.section && a.part == s.part && a.is_address();
        s.section == "remote" && settings.iter().filter(same).any(|a| kept(a).is_none())
    };
    let (mut good, mut left) = (vec![], vec![]);
    for s in settings {
        match kept(s).filter(|_| !nowhere(s)) {
            Some(s) => good.push(s),
            None => left.push(s.name()),
        }
    }
    (good, left)
}

/// What a repository gets that takes the history of another computer: the list from there, and
/// everything that is not in the list from here. The same address keeps the login that it has here.
pub fn joined(there: &[Setting], here: &[Setting]) -> Vec<Setting> {
    let (mut all, _) = travels(there);
    for new in all.iter_mut().filter(|s| s.is_address()) {
        let same = |s: &&Setting| {
            (&s.section, &s.part, &s.key) == (&new.section, &new.part, &new.key)
                && s.value.as_deref().and_then(address) == new.value
        };
        if let Some(own) = here.iter().find(same) {
            *new = own.clone();
        }
    }
    all.extend(here.iter().filter(|s| !s.listed()).cloned());
    all
}

/// The address of a remote without a name and a password. Nothing for one that is a program or a
/// folder of this computer.
pub fn address(url: &str) -> Option<String> {
    if url.contains("::") || url.starts_with('-') || url.contains(char::is_control) {
        return None;
    }
    if let Some((way, rest)) = url.split_once("://") {
        let way = way.to_lowercase();
        let rest = rest.split(['?', '#']).next().unwrap_or_default();
        let (place, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        let (who, host) = place.rsplit_once('@').map_or(("", place), |(who, host)| (who, host));
        let user = who.split(':').next().unwrap_or_default();
        if host.is_empty() || host.starts_with('-') || user.starts_with('-') {
            return None;
        }
        return match way.as_str() {
            "https" | "http" => Some(format!("{way}://{host}{path}")),
            // There the name says only which door is knocked on.
            "ssh" | "git" if !user.is_empty() => Some(format!("{way}://{user}@{host}{path}")),
            "ssh" | "git" => Some(format!("{way}://{host}{path}")),
            _ => None,
        };
    }
    let (place, _) = url.split_once(':')?;
    let host = place.rsplit_once('@').map_or(place, |(_, host)| host);
    let far = host.len() > 1 && !host.starts_with('-') && !place.contains(['/', '\\']);
    far.then(|| url.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(settings: &[Setting]) -> Vec<String> {
        settings.iter().map(name).collect()
    }

    fn name(s: &Setting) -> String {
        let part = s.part.as_ref().map(|p| format!("{p}.")).unwrap_or_default();
        format!("{}.{part}{}={}", s.section, s.key, s.value.as_deref().unwrap_or("-"))
    }

    #[test]
    fn the_form_of_git_is_read() {
        let text = "\u{feff}# бележка\n[core]\n\tbare = false ; край\n\tFileMode\n[Remote \"Про\\\"ба\"] url = \"a b\" c\n\
                    [alias]\n\tx = \"!echo \\\"1\\\" # не е бележка\" \n\tдве\n";
        assert_eq!(read(text), None, "a key has only Latin letters");
        let text = text.replace("\tдве\n", "\ty = a\\\nb\\tc\r\n");
        assert_eq!(
            names(&read(&text).unwrap()),
            [
                "core.bare=false",
                "core.filemode=-",
                "remote.Про\"ба.url=a b c",
                "alias.x=!echo \"1\" # не е бележка",
                "alias.y=ab\tc"
            ]
        );
        for broken in [
            "bare = 1",
            "[core",
            "[core]\n\"a\" = 1",
            "[a \"b]\nc = 1",
            "[core]\na = \"b\n",
            "[core]\na = \\q",
        ] {
            assert_eq!(read(broken), None, "{broken:?}");
        }
        assert_eq!(read(""), Some(vec![]));
    }

    #[test]
    fn what_is_written_is_read_the_same() {
        let all = read("[core]\n a\n b = \" # \\\\ \\\" \\n\\t \"\n[remote \"и \\\"две\\\\\"]\n url = x\n[core]\n c = 1\n").unwrap();
        assert_eq!(read(&write(&all)).unwrap(), all);
    }

    #[test]
    fn nothing_that_starts_a_program_travels() {
        let bad = "[core]\n fsmonitor = x\n sshCommand = x\n hooksPath = x\n editor = x\n pager = x\n askPass = x\n worktree = C:/\n\
            [filter \"a\"]\n clean = x\n smudge = x\n process = x\n[diff \"a\"]\n textconv = x\n command = x\n[merge \"a\"]\n driver = x\n\
            [credential]\n helper = x\n[credential \"https://a.example\"]\n username = x\n[alias]\n a = !x\n[include]\n path = x\n\
            [includeIf \"gitdir:a\"]\n path = x\n[remote \"o\"]\n uploadpack = x\n receivepack = x\n proxy = x\n vcs = x\n\
            [submodule \"a\"]\n update = !x\n[http]\n extraheader = Authorization: x\n cookieFile = x\n[user]\n email = az@example.invalid\n\
            [gpg]\n program = x\n[sequence]\n editor = x\n[browser \"a\"]\n cmd = x\n[url \"a\"]\n insteadOf = b\n[uploadpack]\n packObjectsHook = x\n";
        let all = read(bad).unwrap();
        let (good, left) = travels(&all);
        assert_eq!(names(&good), [""; 0]);
        assert_eq!(left.len(), all.len());
        assert!(left.contains(&"filter.a.clean".to_string()));
        let told = left.join(" ");
        assert!(!told.contains("Authorization") && !told.contains("a.example"), "{told}");
    }

    #[test]
    fn the_list_travels_and_the_addresses_lose_their_login() {
        let text = "[core]\n repositoryformatversion = 0\n autocrlf = true\n longpaths = true\n ignorecase = true\n[extensions]\n objectformat = sha256\n\
            [remote \"origin\"]\n url = https://maria:ghp_x@github.com/a/b.git\n fetch = +refs/heads/*:refs/remotes/origin/*\n\
            [remote \"диск\"]\n url = D:/архив/a.git\n fetch = x\n[branch \"главен\"]\n remote = origin\n merge = refs/heads/главен\n";
        let (good, left) = travels(&read(text).unwrap());
        assert_eq!(
            names(&good),
            [
                "core.repositoryformatversion=0",
                "core.autocrlf=true",
                "core.longpaths=true",
                "core.ignorecase=true",
                "extensions.objectformat=sha256",
                "remote.origin.url=https://github.com/a/b.git",
                "remote.origin.fetch=+refs/heads/*:refs/remotes/origin/*",
                "branch.главен.remote=origin",
                "branch.главен.merge=refs/heads/главен"
            ]
        );
        assert_eq!(left, ["remote.диск.url", "remote.диск.fetch"]);
    }

    #[test]
    fn an_address_is_a_place_on_the_network_and_no_program() {
        for (url, kept) in [
            ("https://github.com/a/b", Some("https://github.com/a/b")),
            ("HTTPS://token@github.com/a", Some("https://github.com/a")),
            ("https://a:b@c@github.com/a@b", Some("https://github.com/a@b")),
            ("https://github.com/a?private_token=x", Some("https://github.com/a")),
            ("ssh://git:x@host:22/a", Some("ssh://git@host:22/a")),
            ("git@github.com:a/b.git", Some("git@github.com:a/b.git")),
            ("ext::sh -c x", None),
            ("ssh://-oProxyCommand=x/a", None),
            ("ssh://git@-oProxyCommand=x/a", None),
            ("-oProxyCommand=x:a", None),
            ("git@-oProxyCommand=x:a", None),
            ("C:/a/b", None),
            (r"C:\a", None),
            ("../a", None),
            ("file:///C:/a", None),
            (r"\\server\a", None),
            ("", None),
        ] {
            assert_eq!(address(url).as_deref(), kept, "{url}");
        }
    }

    #[test]
    fn what_is_not_in_the_list_stays_as_it_is_here() {
        let there = read("[core]\n autocrlf = input\n fsmonitor = чуждо\n[remote \"origin\"]\n url = https://a.example/1\n").unwrap();
        let here = read(
            "[core]\n autocrlf = true\n sshCommand = мое\n[user]\n email = az@example.invalid\n[remote \"origin\"]\n url = https://a.example/2\n",
        )
        .unwrap();
        assert_eq!(
            names(&joined(&there, &here)),
            [
                "core.autocrlf=input",
                "remote.origin.url=https://a.example/1",
                "core.sshcommand=мое",
                "user.email=az@example.invalid"
            ]
        );
    }
    #[test]
    fn the_same_address_keeps_the_login_that_it_has_here() {
        let there = "[remote \"a\"]\n url = https://a.example/1\n[remote \"b\"]\n url = https://a.example/2\n";
        let here = "[remote \"a\"]\n url = https://x:y@a.example/1\n[remote \"b\"]\n url = https://x:y@a.example/3\n";
        assert_eq!(
            names(&joined(&read(there).unwrap(), &read(here).unwrap())),
            ["remote.a.url=https://x:y@a.example/1", "remote.b.url=https://a.example/2"]
        );
    }
}
