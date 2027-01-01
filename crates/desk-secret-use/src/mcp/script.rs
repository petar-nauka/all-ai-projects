//! Whether every file that an interpreter is to run stands in the line. Node takes `server.js` for `server` and
//! `index.js` for a folder, so a name that is no file runs one that nobody has looked at. The same holds for what it
//! loads before the script.

/// Why the line is not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Fault {
    /// This should be a file and is none, or the program itself when there is no file: then it runs what comes to it.
    NoFile(String),
    /// It is not known here to be harmless.
    Option(String),
}

/// The options of one interpreter before its script. Any other is refused by its name: it could load a file, or lead
/// into a folder, that nobody looks at.
struct Known {
    /// With nothing after them, or with a value after `=`.
    alone: &'static [&'static str],
    /// They take the next word, and what stands there loads nothing.
    takes: &'static [&'static str],
    /// They take a file that runs or decides what runs.
    files: &'static [&'static str],
    /// A program as a text, which he reads whole. No file is needed after it, and options may follow.
    text: &'static [&'static str],
    /// The same, or a module that is installed; all that follows belongs to it.
    ends: &'static [&'static str],
}

const NODE: Known = Known {
    alone: &[
        "--no-warnings",
        "--no-deprecation",
        "--trace-warnings",
        "--trace-deprecation",
        "--trace-uncaught",
        "--enable-source-maps",
        "--max-old-space-size",
        "--stack-size",
        "--unhandled-rejections",
        "--dns-result-order",
        "--use-system-ca",
        "--experimental-strip-types",
        "--experimental-transform-types",
        "--experimental-vm-modules",
        "--experimental-sqlite",
        "--experimental-fetch",
        "--no-experimental-strip-types",
        "--preserve-symlinks",
    ],
    takes: &["-C", "--conditions", "--title", "--input-type"],
    // A file with variables can hold `NODE_OPTIONS`.
    files: &["-r", "--require", "--import", "--loader", "--experimental-loader", "--env-file"],
    text: &["-e", "--eval", "-p", "--print", "-pe"],
    ends: &[],
};
const PYTHON: Known = Known {
    alone: &[
        "-u", "-B", "-E", "-s", "-S", "-I", "-P", "-O", "-OO", "-q", "-3", "-Xutf8", "-Wignore",
    ],
    takes: &["-W"],
    files: &[],
    text: &[],
    ends: &["-c", "-m"],
};
const BUN: Known = Known {
    alone: &["-b", "--bun", "--silent", "--smol", "--no-install"],
    takes: &[],
    files: &["-r", "--preload"],
    text: &["-e", "--eval", "-p", "--print"],
    ends: &[],
};
/// Those of `deno run` are looked at in fetch.rs.
const DENO: Known =
    Known { alone: &["-q", "--quiet"], takes: &[], files: &[], text: &[], ends: &[] };
const PERL: Known =
    Known { alone: &["-w", "-T"], takes: &[], files: &[], text: &["-e", "-E"], ends: &[] };
const RUBY: Known =
    Known { alone: &["-w", "-W"], takes: &[], files: &["-r"], text: &["-e"], ends: &[] };
const PHP: Known =
    Known { alone: &["-n", "-q"], takes: &[], files: &["-f"], text: &["-r"], ends: &[] };
const LUA: Known = Known { alone: &["-E"], takes: &[], files: &["-l"], text: &["-e"], ends: &[] };

fn known(stem: &str) -> Option<&'static Known> {
    // `python3.13` is `python` too, and `python3.13t` is the one without a lock.
    let bare = |name: &str| {
        name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-').to_owned()
    };
    let short = stem.strip_suffix('t').filter(|name| name.ends_with(|c: char| c.is_ascii_digit()));
    Some(match bare(short.unwrap_or(stem)).as_str() {
        "node" | "tsx" | "ts-node" | "ts-node-esm" => &NODE,
        "python" | "pythonw" | "py" | "pyw" | "pypy" | "pypyw" => &PYTHON,
        "bun" => &BUN,
        "deno" => &DENO,
        "perl" => &PERL,
        "ruby" | "rubyw" => &RUBY,
        "php" => &PHP,
        "lua" | "luajit" => &LUA,
        _ => return None,
    })
}

/// `None`: nothing is missing. `stem`: the name of the program without its ending.
pub(super) fn missing(
    stem: &str,
    arguments: &[String],
    is_file: impl Fn(&str) -> bool,
) -> Option<Fault> {
    let known = known(stem)?;
    let (mut has_text, mut runs) = (false, false);
    let mut words = arguments.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if !word.starts_with('-') {
            // `run` stands before the file. What `bun x`, `npm:` and an address fetch is looked at in fetch.rs, and
            // so are the options after `deno run`.
            match (stem, word) {
                ("deno", "run") => {
                    let what = words.find(|word| !word.starts_with('-'))?;
                    let far = what.contains("://")
                        || what.starts_with("npm:")
                        || what.starts_with("jsr:");
                    return (!far && !is_file(what)).then(|| Fault::NoFile(what.into()));
                }
                ("bun", "run") if !runs => {
                    runs = true;
                    continue;
                }
                ("bun", "x") if !runs => return None,
                _ => {}
            }
            return (!has_text && !is_file(word)).then(|| Fault::NoFile(word.into()));
        }
        let (name, joined) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (word, None),
        };
        // `py -3.12`: which Python, by its number.
        let version = stem == "py"
            && word.len() > 1
            && word[1..].chars().all(|c| c.is_ascii_digit() || c == '.');
        if version || known.alone.contains(&name) {
            continue;
        }
        if known.ends.contains(&name) {
            return None;
        }
        let is = |list: &[&str]| list.contains(&name);
        if !(is(known.takes) || is(known.files) || is(known.text)) {
            return Some(Fault::Option(name.into()));
        }
        let value = joined.or_else(|| words.next());
        has_text |= is(known.text);
        if is(known.files) && !value.is_some_and(&is_file) {
            return Some(Fault::NoFile(value.unwrap_or(name).into()));
        }
    }
    (!has_text).then(|| Fault::NoFile(stem.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(line: &str) -> Option<Fault> {
        let words: Vec<String> = line.split(' ').map(Into::into).collect();
        missing(&words[0], &words[1..], |name| name.starts_with("C:\\") && name.contains('.'))
    }

    #[test]
    fn a_name_that_is_no_file_is_told() {
        for (line, name) in [
            ("node server", "server"),
            ("node C:\\a\\build\\server --x", "C:\\a\\build\\server"),
            ("node --no-warnings server", "server"),
            ("node -r C:\\a.js .", "."),
            ("node", "node"),
            ("node --title x", "node"),
            ("python3.13 folder", "folder"),
            ("python3.13t folder", "folder"),
            ("pypy3.11 folder", "folder"),
            ("tsx server", "server"),
            ("ts-node server", "server"),
            ("bun run start", "start"),
            ("bun run x", "x"),
            ("deno run -A server", "server"),
            ("deno task mcp", "task"),
        ] {
            assert_eq!(of(line), Some(Fault::NoFile(name.into())), "{line}");
        }
    }

    /// Node runs `C:\a\pre.js` for the first of these.
    #[test]
    fn what_is_loaded_before_the_script_has_to_be_a_file_too() {
        for (line, name) in [
            ("node -r C:\\a\\pre C:\\a.mjs", "C:\\a\\pre"),
            ("node --require=C:\\a\\pre C:\\a.mjs", "C:\\a\\pre"),
            ("node --import pre C:\\a.mjs", "pre"),
            ("node --import file:///C:/a/pre.mjs C:\\a.mjs", "file:///C:/a/pre.mjs"),
            ("node --loader ts-node/esm C:\\a.ts", "ts-node/esm"),
            ("node -e 1 -r pre", "pre"),
            ("node --env-file .env C:\\a.mjs", ".env"),
            ("tsx --import pre C:\\a.ts", "pre"),
            ("ruby -r pre C:\\a.rb", "pre"),
            ("lua -l pre C:\\a.lua", "pre"),
            ("bun --preload pre C:\\a.ts", "pre"),
            ("node C:\\a.mjs -r", ""),
        ] {
            let wanted = (!name.is_empty()).then(|| Fault::NoFile(name.into()));
            assert_eq!(of(line), wanted, "{line}");
        }
    }

    #[test]
    fn an_option_that_is_not_known_is_refused_by_its_name() {
        for (line, option) in [
            ("node --unknown C:\\a.mjs", "--unknown"),
            ("node --inspect C:\\a.mjs", "--inspect"),
            ("node --experimental-config-file=C:\\a.json C:\\a.mjs", "--experimental-config-file"),
            ("node -rC:\\a.js C:\\a.mjs", "-rC:\\a.js"),
            ("python -X pycache_prefix=C:\\a C:\\s.py", "-X"),
            ("perl -I C:\\lib C:\\a.pl", "-I"),
            ("php -d auto_prepend_file=C:\\a.php C:\\b.php", "-d"),
            ("bun --cwd C:\\a C:\\s.ts", "--cwd"),
            ("deno --unknown run C:\\s.ts", "--unknown"),
        ] {
            assert_eq!(of(line), Some(Fault::Option(option.into())), "{line}");
        }
    }

    #[test]
    fn a_file_a_module_a_text_and_another_program_are_not() {
        for line in [
            "node C:\\a.mjs server --unknown",
            "node --import C:\\x.js C:\\a.mjs",
            "node --max-old-space-size=4096 --no-warnings C:\\a.mjs",
            "node -e 1 one",
            "py -3.12 -m mcp_server_git --unknown",
            "python -Xutf8 -u C:\\s.py",
            "bun x a@1.2.3",
            "deno run -A npm:a@1.2.3",
            "npx -y a@1.2.3",
            "stock-server serve --unknown",
        ] {
            assert_eq!(of(line), None, "{line}");
        }
    }
}
