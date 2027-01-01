//! Lines that may fetch a program from the internet and run it, or run what a folder holds. The first are taken only
//! with an exact version, so that a newer one that nobody has chosen does not start by itself; the second only with
//! a file that can be watched. Known by the first words of the line; a program that is not here is not recognised.
//!
//! An option is taken only when it stands in a list here, also before the command of a launcher. An unknown one could
//! lead to another folder, another registry or another program, or hide the command behind it, so it is refused by its
//! name.
use super::script;
use crate::command;
use std::path::Path;

/// What a line fetches, or why it is not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Fetch {
    Nothing,
    /// The package or the image, with its version.
    Exact(String),
    /// Without one. What stands there, so that he sees it.
    NoVersion(String),
    /// Which one is fetched cannot be told from the line.
    Unclear,
    /// An option that is not known here to be harmless.
    Option(String),
    /// What it is to run is decided by files in a folder, and nobody looks at them.
    Runs(String),
    /// What it is to run is no file.
    NoFile(String),
}

const SHELLS: [&str; 6] = ["cmd", "powershell", "pwsh", "sh", "bash", "wsl"];

/// The options of a program that stand before what it runs. Each word that is not here is refused.
#[derive(Clone, Copy)]
struct Known {
    /// With nothing after them.
    alone: &'static [&'static str],
    /// They name a package.
    packages: &'static [&'static str],
    /// A version of Python. A path there would be a program that nobody has looked at.
    versions: &'static [&'static str],
    /// From this folder the names count, and what lies there decides what runs.
    folders: &'static [&'static str],
}

const NPM: Known = Known {
    alone: &["-y", "--yes", "-q", "--quiet", "-s", "--silent"],
    packages: &["-p", "--package"],
    versions: &[],
    folders: &[],
};
/// Before the command, as in `bun --bun x` and `pipx --quiet run`.
const QUIET: Known = Known { alone: &["-q", "--quiet"], ..NOTHING };
const BUN: Known =
    Known { alone: &["-b", "--bun", "--silent", "--smol", "--no-install"], ..NOTHING };
const BUNX: Known = Known { alone: &["--bun", "--silent", "--verbose", "--no-install"], ..NPM };
const DNX: Known = Known { alone: &["-y", "--yes"], ..NOTHING };
const GO: Known = Known { alone: &["-v", "-trimpath"], ..NOTHING };
const UV: Known = Known {
    alone: &[
        "-q",
        "--quiet",
        "-v",
        "--verbose",
        "--offline",
        "--no-progress",
        "--no-config",
        "--no-cache",
        "-n",
        "--isolated",
    ],
    packages: &[],
    versions: &["-p", "--python"],
    folders: &["--directory", "--project"],
};
const UV_TOOL: Known = Known { packages: &["--from", "--with"], folders: &[], ..UV };
const UV_RUN: Known = Known {
    alone: &[
        "-q",
        "--quiet",
        "-v",
        "--verbose",
        "--offline",
        "--no-progress",
        "--no-config",
        "--no-cache",
        "-n",
        "--isolated",
        "--no-project",
        "--no-sync",
        "--frozen",
        "--locked",
        "-s",
        "--script",
    ],
    packages: &["--with"],
    ..UV
};
const PIPX: Known = Known { alone: &["-q", "--quiet"], packages: &["--spec"], ..NPM };
const DENO: Known = Known {
    alone: &[
        "-A",
        "-R",
        "-W",
        "-N",
        "-E",
        "-S",
        "-I",
        "-q",
        "--quiet",
        "--allow-all",
        "--allow-read",
        "--allow-write",
        "--allow-net",
        "--allow-env",
        "--allow-sys",
        "--allow-run",
        "--allow-ffi",
        "--no-prompt",
        "--no-check",
        "--no-remote",
        "--no-config",
        "--cached-only",
    ],
    ..NOTHING
};
const NOTHING: Known = Known { alone: &[], packages: &[], versions: &[], folders: &[] };
/// Programs that build or run what lies in the folder where they stand, whatever their words are.
const RUN_A_FOLDER: [&str; 11] = [
    "make",
    "nmake",
    "just",
    "task",
    "gradle",
    "gradlew",
    "mvn",
    "mvnw",
    "turbo",
    "nx",
    "npm-run-all",
];
/// Their `run` starts a program in the surroundings that the folder describes.
const RUN_ANOTHER: [&str; 8] =
    ["poetry", "pdm", "hatch", "rye", "pixi", "conda", "mamba", "pipenv"];
/// They fetch too, and how their lines are written is not known here.
const NOT_READ: [&str; 9] =
    ["corepack", "dx", "pkgx", "nix", "nix-shell", "volta", "fnm", "mise", "asdf"];
/// Commands of pnpm and yarn that fetch or change something. Any other word can be a script of the folder.
const NO_SCRIPTS: [&str; 14] = [
    "create",
    "init",
    "innit",
    "add",
    "install",
    "i",
    "update",
    "up",
    "upgrade",
    "import",
    "link",
    "patch",
    "set",
    "self-update",
];

/// What stands before the thing that is run.
#[derive(Default)]
struct Before {
    packages: Vec<String>,
    /// The place of the word in the line, what of it stands before the name, and the name.
    folders: Vec<(usize, String, String)>,
    /// Where what is run begins.
    rest: usize,
    /// It stands after `--`, so no option after it is one of this program.
    closed: bool,
}

fn before(words: &[String], from: usize, known: Known) -> Result<Before, Fetch> {
    let mut all = Before { rest: from, ..Before::default() };
    while let Some(word) = words.get(all.rest) {
        if word == "--" {
            all.rest += 1;
            all.closed = true;
            break;
        }
        if !word.starts_with('-') || word == "-" {
            break;
        }
        let (name, joined) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (word.as_str(), None),
        };
        if known.alone.contains(&name) {
            all.rest += 1;
            continue;
        }
        let is = |list: &[&str]| list.contains(&name);
        if !(is(known.packages) || is(known.versions) || is(known.folders)) {
            return Err(Fetch::Option(name.into()));
        }
        let at = if joined.is_some() { all.rest } else { all.rest + 1 };
        let value = joined.or(words.get(at).map(String::as_str)).ok_or(Fetch::Unclear)?;
        if is(known.packages) {
            all.packages.push(value.into());
        } else if is(known.folders) {
            // In a word of its own nothing stands before the name.
            let begins = joined.map_or(String::new(), |own| word[..word.len() - own.len()].into());
            all.folders.push((at, begins, value.into()));
        } else if value.is_empty() || !value.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return Err(Fetch::Option(name.into()));
        }
        all.rest = at + 1;
    }
    Ok(all)
}

/// `uv --directory D run file`: the folder from which the file counts.
pub(super) struct InFolder {
    /// The place of the word, and what of it stands before the name of the folder.
    pub at: usize,
    pub begins: String,
    pub folder: String,
    /// Where what is run begins. The names from there on count from the folder.
    pub rest: usize,
}

struct UvRun {
    folders: Vec<(usize, String, String)>,
    packages: Vec<String>,
    rest: usize,
}

/// `None`: another line. The error: it is not taken.
fn uv_run(stem: &str, words: &[String]) -> Option<Result<UvRun, Fetch>> {
    if stem != "uv" && stem != "uvw" {
        return None;
    }
    let first = match before(words, 0, UV) {
        Ok(first) => first,
        Err(why) => return Some(Err(why)),
    };
    if first.closed || words.get(first.rest).map(String::as_str) != Some("run") {
        return None;
    }
    Some(before(words, first.rest + 1, UV_RUN).map(|own| UvRun {
        folders: [first.folders, own.folders].concat(),
        packages: own.packages,
        rest: own.rest,
    }))
}

/// The one folder into which the line leads, where such a line may be taken.
pub(super) fn in_a_folder(stem: &str, words: &[String]) -> Option<InFolder> {
    let own = uv_run(stem, words)?.ok()?;
    let [(at, begins, folder)] = <[_; 1]>::try_from(own.folders).ok()?;
    Some(InFolder { at, begins, folder, rest: own.rest })
}

/// Whether what the file itself wants, or the settings beside it, may be fetched: by uv, by Deno, and by Bun where
/// there is no `node_modules`.
pub(super) fn installs(stem: &str, words: &[String]) -> bool {
    match stem {
        "bun" => !words.iter().any(|word| word == "--no-install"),
        "deno" => true,
        _ => uv_run(stem, words).is_some_and(|own| own.is_ok()),
    }
}

/// `in_project`: it starts in the folder of a project, and he has seen what that means. `is_file`: by its full path,
/// or by one that counts from where it starts.
pub(super) fn of(
    stem: &str,
    words: &[String],
    in_project: bool,
    is_file: impl Fn(&str) -> bool,
) -> Fetch {
    line_of(stem, words, in_project, &is_file).unwrap_or_else(|why| why)
}

fn line_of(
    stem: &str,
    words: &[String],
    in_project: bool,
    is_file: &dyn Fn(&str) -> bool,
) -> Result<Fetch, Fetch> {
    let word = |at: usize| words.get(at).map(String::as_str);
    let runs = |what: &str| {
        let what = format!("{stem} {what}");
        if in_project { Ok(Fetch::Nothing) } else { Err(Fetch::Runs(what.trim_end().into())) }
    };
    match stem {
        "npx" | "pnpx" | "pnx" => packages(words, 0, NPM, npm),
        "bunx" => packages(words, 0, BUNX, npm),
        "uvx" => packages(words, 0, UV_TOOL, python),
        "npm" | "pnpm" | "pn" | "yarn" | "yarnpkg" => {
            let first = before(words, 0, Known { packages: &[], ..NPM })?;
            let (at, name) = (first.rest, word(first.rest).unwrap_or_default());
            match (stem, name) {
                ("npm", "exec" | "x") => {
                    let own = before(words, at + 1, NPM)?;
                    // npm looks for its own options behind the package too, up to a `--`.
                    if !own.closed {
                        only_words(&words[own.rest..])?;
                    }
                    packages(words, at + 1, NPM, npm)
                }
                ("npm", "run" | "run-script" | "start") => {
                    only_words(&words[at..])?;
                    runs(name)
                }
                ("npm", _) => Err(Fetch::Unclear),
                (_, "dlx") => packages(words, at + 1, NPM, npm),
                (_, "exec") => another(&words[at + 1..], in_project, is_file, &runs(name)?),
                (_, name) if NO_SCRIPTS.contains(&name) => Err(Fetch::Unclear),
                _ => {
                    only_words(words.get(at..).unwrap_or_default())?;
                    runs(name)
                }
            }
        }
        "bun" => match before(words, 0, BUN) {
            Ok(first) if word(first.rest) == Some("x") => {
                packages(words, first.rest + 1, BUNX, npm)
            }
            // Those before a file are looked at in script.rs. Before `x` there is no file.
            Err(why) if words.iter().any(|word| word == "x") => Err(why),
            _ => Ok(Fetch::Nothing),
        },
        "pipx" => {
            let first = before(words, 0, QUIET)?;
            match word(first.rest) {
                Some("run") => packages(words, first.rest + 1, PIPX, python),
                _ => Err(Fetch::Unclear),
            }
        }
        "dnx" => of_nuget(words, 0),
        "uv" | "uvw" => match uv_run(stem, words) {
            Some(own) => run_by_uv(&own?, words, in_project, is_file),
            None => {
                let first = before(words, 0, UV)?;
                let (at, name) = (first.rest, word(first.rest).unwrap_or_default());
                if let Some((_, begins, _)) = first.folders.first() {
                    return Err(Fetch::Option(option_of(words, first.folders[0].0, begins)));
                }
                if name == "tool" && word(at + 1) == Some("run") {
                    return packages(words, at + 2, UV_TOOL, python);
                }
                runs(name)
            }
        },
        "deno" => {
            let first = before(words, 0, QUIET)?;
            if word(first.rest) != Some("run") {
                // A file, and script.rs looks at it.
                return Ok(Fetch::Nothing);
            }
            let own = before(words, first.rest + 1, DENO)?;
            Ok(deno(word(own.rest).ok_or(Fetch::Unclear)?))
        }
        "docker" | "podman" | "nerdctl" => match (word(0), word(1)) {
            (Some("run"), _) => image(&words[1..]),
            (Some("container"), Some("run")) => image(&words[2..]),
            (Some(option), _) if option.starts_with('-') => {
                Err(Fetch::Option(option.split('=').next().unwrap_or(option).into()))
            }
            (Some("exec"), _) => in_container(&words[1..]),
            // Something that is there already.
            (Some("attach" | "start"), _) => Ok(Fetch::Nothing),
            (name, _) => Err(Fetch::Runs(format!("{stem} {}", name.unwrap_or_default()))),
        },
        // The program itself, as `dotnet C:\a\server.dll`.
        "dotnet" if word(0).is_some_and(is_file) => Ok(Fetch::Nothing),
        "dotnet" => match (word(0), word(1)) {
            (Some("dnx"), _) => of_nuget(words, 1),
            (Some("tool"), Some("exec" | "execute")) => of_nuget(words, 2),
            (Some("run"), _) | (Some("tool"), Some("run")) => {
                only_words(words)?;
                runs(word(0).unwrap_or_default())
            }
            _ => {
                only_words(&words[..words.len().min(1)])?;
                Err(Fetch::Unclear)
            }
        },
        "go" => {
            if word(0) != Some("run") {
                return Err(Fetch::Unclear);
            }
            let own = before(words, 1, GO)?;
            match word(own.rest).ok_or(Fetch::Unclear)?.split_once('@') {
                None => runs("run"),
                Some((_, version)) if version.strip_prefix('v').is_some_and(is_version) => {
                    Ok(Fetch::Exact(words[own.rest].clone()))
                }
                Some(_) => Err(Fetch::NoVersion(words[own.rest].clone())),
            }
        }
        "cargo" => {
            only_words(words)?;
            if matches!(word(0), Some("run" | "r")) { runs("run") } else { Err(Fetch::Unclear) }
        }
        name if RUN_ANOTHER.contains(&name) => {
            only_words(&words[..words.len().min(1)])?;
            if word(0) != Some("run") {
                return Err(Fetch::Unclear);
            }
            another(&words[1..], in_project, is_file, &runs("run")?)
        }
        name if NOT_READ.contains(&name) => Err(Fetch::Unclear),
        name if RUN_A_FOLDER.contains(&name) => {
            only_words(words)?;
            runs(word(0).unwrap_or_default())
        }
        // A program that is not known here can start another one: `dotenvx run -- npx a`.
        _ if !SHELLS.contains(&stem) && words.iter().any(|word| fetches(word)) => {
            Err(Fetch::Unclear)
        }
        _ => Ok(Fetch::Nothing),
    }
}

fn fetches(word: &str) -> bool {
    let stem = command::stem(Path::new(word));
    ["npx", "pnpx", "pnx", "bunx", "uvx", "dnx", "pipx"].contains(&stem.as_str())
}

/// Whether a shell or a written program stands somewhere in a line for a container, also as `--entrypoint=sh`.
pub(super) fn is_code_in_container(stem: &str, words: &[String]) -> bool {
    let starts = |at: usize| {
        let program = words[at].rsplit('=').next().unwrap_or_default();
        command::is_code(Path::new(program), &words[at + 1..])
    };
    ["docker", "podman", "nerdctl"].contains(&stem) && (0..words.len()).any(starts)
}

/// What a container starts. A shell has the whole line in one word: a package that it is seen to fetch there is refused,
/// and of all else he is told as of a shell of this computer, by `is_code_in_container`.
fn within(program: &str, words: &[String]) -> Result<Fetch, Fetch> {
    let stem = command::stem(Path::new(program));
    let told = || words.iter().flat_map(|word| word.split_whitespace());
    if SHELLS.contains(&stem.as_str()) && told().any(fetches) {
        return Err(Fetch::Unclear);
    }
    line_of(&stem, words, true, &|_| true)
}

/// A program behind another one, as in `uv run npx a`: what it fetches is fetched too. `else_`: what is told when it
/// fetches nothing.
fn another(
    words: &[String],
    in_project: bool,
    is_file: &dyn Fn(&str) -> bool,
    else_: &Fetch,
) -> Result<Fetch, Fetch> {
    let (program, rest) = words.split_first().ok_or(Fetch::Unclear)?;
    if program.starts_with('-') {
        return Err(Fetch::Option(program.split('=').next().unwrap_or(program).into()));
    }
    let stem = command::stem(Path::new(program));
    // What a shell is told is not read here.
    if SHELLS.contains(&stem.as_str()) {
        return Err(Fetch::Unclear);
    }
    match script::missing(&stem, rest, is_file) {
        Some(script::Fault::NoFile(name)) => return Err(Fetch::NoFile(command::readable(&name))),
        Some(script::Fault::Option(name)) => return Err(Fetch::Option(name)),
        None => {}
    }
    match (line_of(&stem, rest, in_project, is_file)?, else_) {
        (Fetch::Nothing, own) => Ok(own.clone()),
        (behind, Fetch::Nothing) => Ok(behind),
        _ => Err(Fetch::Unclear),
    }
}

/// `dnx`, the `npx` of .NET. The version stands only behind an `@`: an option for it is not in the documentation of
/// .NET 10. Whether its own options are read behind the package too is not said there, so up to a `--` they count.
fn of_nuget(words: &[String], from: usize) -> Result<Fetch, Fetch> {
    let first = before(words, from, DNX)?;
    let package = words.get(first.rest).ok_or(Fetch::Unclear)?;
    let mut behind = words[first.rest + 1..].iter().take_while(|word| *word != "--");
    let unknown = |word: &&String| word.starts_with('-') && !DNX.alone.contains(&word.as_str());
    if !first.closed
        && let Some(word) = behind.find(unknown)
    {
        return Err(Fetch::Option(word.split('=').next().unwrap_or(word).into()));
    }
    if npm(package) {
        Ok(Fetch::Exact(package.clone()))
    } else {
        Err(Fetch::NoVersion(package.clone()))
    }
}

/// How the option is written to which the word at this place belongs.
fn option_of(words: &[String], at: usize, begins: &str) -> String {
    let name = if begins.is_empty() { &words[at - 1] } else { begins };
    name.trim_end_matches('=').into()
}

/// No option up to a `--`: what stands there would be read by the program itself.
fn only_words(words: &[String]) -> Result<(), Fetch> {
    let mut own = words.iter().take_while(|word| *word != "--");
    let quiet = |word: &str| ["-q", "--quiet", "-s", "--silent"].contains(&word);
    match own.find(|word| word.starts_with('-') && !quiet(word)) {
        Some(option) => Err(Fetch::Option(option.split('=').next().unwrap_or(option).into())),
        None => Ok(()),
    }
}

fn is_far(word: &str) -> bool {
    word.contains("://")
}

/// A file that is watched, or a command of a package with its version.
fn run_by_uv(
    own: &UvRun,
    words: &[String],
    in_project: bool,
    is_file: &dyn Fn(&str) -> bool,
) -> Result<Fetch, Fetch> {
    // In the folder of the project it would lead out of it; with a package or with two of them nobody can say what
    // counts from where.
    if let Some((at, begins, _)) = own.folders.first()
        && (in_project || own.folders.len() > 1 || !own.packages.is_empty())
    {
        return Err(Fetch::Option(option_of(words, *at, begins)));
    }
    let what = words.get(own.rest).ok_or(Fetch::Unclear)?;
    if is_far(what) {
        return Err(Fetch::NoVersion(what.clone()));
    }
    if let Some(package) = own.packages.iter().find(|package| !python(package)) {
        return Err(Fetch::NoVersion(package.clone()));
    }
    let fetched = if own.packages.is_empty() {
        Fetch::Nothing
    } else {
        Fetch::Exact(own.packages.join(", "))
    };
    if is_file(what) {
        return Ok(fetched);
    }
    if in_project || !own.packages.is_empty() {
        return another(&words[own.rest..], in_project, is_file, &fetched);
    }
    Err(Fetch::NoFile(command::readable(what)))
}

fn deno(what: &str) -> Fetch {
    match what.strip_prefix("npm:").or_else(|| what.strip_prefix("jsr:")) {
        Some(package) if npm(package) => Fetch::Exact(what.into()),
        None if !is_far(what) => Fetch::Nothing,
        _ => Fetch::NoVersion(what.into()),
    }
}

fn packages(
    words: &[String],
    from: usize,
    known: Known,
    exact: fn(&str) -> bool,
) -> Result<Fetch, Fetch> {
    let own = before(words, from, known)?;
    let command = words.get(own.rest).ok_or(Fetch::Unclear)?;
    let all = if own.packages.is_empty() { vec![command.clone()] } else { own.packages };
    match all.iter().find(|package| !exact(package)) {
        Some(package) => Err(Fetch::NoVersion(package.clone())),
        None => Ok(Fetch::Exact(all.join(", "))),
    }
}

/// `1.4.2`, `2026.1.30`, `1.0.0-beta.2`; not `1`, `1.4`, `^1.4.2`, `latest`.
fn is_version(text: &str) -> bool {
    let (numbers, more) = match text.split_once(['-', '+']) {
        Some((numbers, more)) => (numbers, Some(more)),
        None => (text, None),
    };
    let parts: Vec<&str> = numbers.split('.').collect();
    let digits = |part: &&str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    let sign = |c: char| c.is_ascii_alphanumeric() || ".-+".contains(c);
    (3..=4).contains(&parts.len())
        && parts.iter().all(digits)
        && more.is_none_or(|more| !more.is_empty() && more.chars().all(sign))
}

/// `name@1.4.2` or `@scope/name@1.4.2`. A folder, an address and `github:…` have no version.
fn npm(package: &str) -> bool {
    let Some((name, version)) = package.rsplit_once('@') else { return false };
    let bare = name.strip_prefix('@').unwrap_or(name);
    let slashes = usize::from(name.starts_with('@'));
    let sign = |c: char| c.is_ascii_alphanumeric() || "-_./".contains(c);
    !bare.is_empty()
        && !bare.starts_with(['.', '/'])
        && bare.matches('/').count() == slashes
        && bare.chars().all(sign)
        && is_version(version)
}

/// `name==1.4.2` or `name@1.4.2`, also with `[extra]`.
fn python(package: &str) -> bool {
    let Some((name, version)) = package.split_once("==").or_else(|| package.split_once('@')) else {
        return false;
    };
    // What stands in the brackets belongs to the same package; a comma outside of them begins another one.
    let (bare, extra) =
        name.split_once('[').map_or((name, None), |(bare, rest)| (bare, Some(rest)));
    let sign = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    let inside = |c: char| sign(c) || c == ',';
    !bare.is_empty()
        && bare.chars().all(sign)
        && extra.is_none_or(|e| e.strip_suffix(']').is_some_and(|e| e.chars().all(inside)))
        && is_version(version)
}

/// `docker exec box npx a`: the container runs already, but what stands behind its name is started now.
fn in_container(words: &[String]) -> Result<Fetch, Fetch> {
    const TAKE: [&str; 7] = ["-e", "--env", "--env-file", "-u", "--user", "-w", "--workdir"];
    let mut at = 0;
    while let Some(word) = words.get(at).filter(|word| word.starts_with('-')) {
        let name = word.split('=').next().unwrap_or(word);
        let short = word.len() > 1 && word[1..].chars().all(|c| "itd".contains(c));
        let alone = short || ["--interactive", "--tty", "--detach"].contains(&name);
        if !alone && !TAKE.contains(&name) {
            return Err(Fetch::Option(name.into()));
        }
        at += if alone || word.contains('=') { 1 } else { 2 };
    }
    let behind = words.get(at + 1..).and_then(<[String]>::split_first);
    let (first, rest) = behind.ok_or(Fetch::Unclear)?;
    within(first, rest)
}

/// `image:1.4.2` or `image@sha256:…`. What the options change stands in the line: a folder that is given to it, a
/// file with variables, another program of the image.
fn image(words: &[String]) -> Result<Fetch, Fetch> {
    const ALONE: [&str; 9] = [
        "--rm",
        "--init",
        "--interactive",
        "--tty",
        "--read-only",
        "--detach",
        "--no-healthcheck",
        "--quiet",
        "--publish-all",
    ];
    const TAKE: [&str; 25] = [
        "-e",
        "--env",
        "--env-file",
        "--name",
        "--network",
        "--net",
        "-v",
        "--volume",
        "--mount",
        "-p",
        "--publish",
        "-w",
        "--workdir",
        "-u",
        "--user",
        "--entrypoint",
        "--pull",
        "-l",
        "--label",
        "-m",
        "--memory",
        "--cpus",
        "--add-host",
        "--platform",
        "--tmpfs",
    ];
    let mut words = words.iter();
    let mut program = None;
    while let Some(word) = words.next().map(String::as_str) {
        if !word.starts_with('-') {
            let name = word.rsplit('/').next().unwrap_or(word);
            let digest = word.split_once("@sha256:").is_some_and(|(_, sum)| {
                sum.len() == 64 && sum.chars().all(|c| c.is_ascii_hexdigit())
            });
            let tag = name
                .split_once(':')
                .is_some_and(|(_, tag)| is_version(tag.strip_prefix('v').unwrap_or(tag)));
            if !(digest || tag) {
                return Err(Fetch::NoVersion(word.into()));
            }
            // What stands behind it is a program of the image, or words for it.
            let inside: Vec<String> = program.into_iter().chain(words.cloned()).collect();
            let Some((first, rest)) = inside.split_first() else {
                return Ok(Fetch::Exact(word.into()));
            };
            return Ok(match within(first, rest)? {
                Fetch::Exact(more) => Fetch::Exact(format!("{word}, {more}")),
                _ => Fetch::Exact(word.into()),
            });
        }
        let short = !word.starts_with("--")
            && word.len() > 1
            && word[1..].chars().all(|c| "itdqP".contains(c));
        let (name, joined) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value.to_owned())),
            None => (word, None),
        };
        if short || ALONE.contains(&name) {
            continue;
        }
        if !TAKE.contains(&name) {
            return Err(Fetch::Option(name.into()));
        }
        let value = joined.or_else(|| words.next().cloned());
        if name == "--entrypoint" {
            program = value;
        }
    }
    Err(Fetch::Unclear)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(line: &str, in_project: bool) -> Fetch {
        let words: Vec<String> = line.split(' ').map(Into::into).collect();
        let is_file = |name: &str| name.starts_with("C:\\") && name.contains('.');
        of(&words[0], &words[1..], in_project, is_file)
    }

    fn line(line: &str) -> Fetch {
        told(line, false)
    }

    #[test]
    fn an_exact_version_is_taken() {
        for (words, package) in [
            ("npx -y supergateway@3.4.3 --port 1", "supergateway@3.4.3"),
            ("npx @scope/server@1.0.0-beta.2", "@scope/server@1.0.0-beta.2"),
            ("npx -y --package=a@1.2.3 -p b@2.0.0 a-command --x", "a@1.2.3, b@2.0.0"),
            ("npm exec -- a@1.2.3 --x", "a@1.2.3"),
            ("npm exec --yes a@1.2.3 x", "a@1.2.3"),
            ("pnpm dlx a@1.2.3", "a@1.2.3"),
            ("uvx mcp-server-git==2026.1.30 --repo x", "mcp-server-git==2026.1.30"),
            ("uvx --python 3.12 a==1.2.3", "a==1.2.3"),
            ("uvx --from a[x,y]==1.2.3 a", "a[x,y]==1.2.3"),
            ("uv run --with a==1.2.3 --with=b==2.0.0 a run C:\\s.py", "a==1.2.3, b==2.0.0"),
            ("uv --quiet tool run a@1.2.3", "a@1.2.3"),
            ("deno run --allow-net=a.b npm:@a/b@1.2.3 x", "npm:@a/b@1.2.3"),
            ("uv tool run a@1.2.3", "a@1.2.3"),
            ("docker run -i --rm -e KEY ghcr.io/a/b:v1.2.3 stdio", "ghcr.io/a/b:v1.2.3"),
            ("docker run node:20.1.0 npx -y a@1.2.3", "node:20.1.0, a@1.2.3"),
            ("docker exec -i box npx -y a@1.2.3", "a@1.2.3"),
            ("bunx --bun a@1.2.3", "a@1.2.3"),
            ("bun --bun x a@1.2.3", "a@1.2.3"),
            ("deno --quiet run -A npm:a@1.2.3", "npm:a@1.2.3"),
            ("pipx --quiet run a==1.2.3", "a==1.2.3"),
            ("dnx A.Mcp@1.2.3 --yes", "A.Mcp@1.2.3"),
            ("dnx -y A.Mcp@1.2.3 -- --x", "A.Mcp@1.2.3"),
            ("dotnet dnx A.Mcp@1.2.3", "A.Mcp@1.2.3"),
            ("dotnet tool exec -y A.Mcp@1.2.3", "A.Mcp@1.2.3"),
            ("go run a.b/c@v1.2.3", "a.b/c@v1.2.3"),
            ("pnx a@1.2.3", "a@1.2.3"),
            ("uvw tool run a@1.2.3", "a@1.2.3"),
        ] {
            assert_eq!(line(words), Fetch::Exact(package.into()), "{words}");
        }
        let digest = format!("a/b@sha256:{}", "0f".repeat(32));
        assert_eq!(line(&format!("docker run -it {digest}")), Fetch::Exact(digest));
    }

    #[test]
    fn anything_that_could_be_another_tomorrow_is_not() {
        for (words, package) in [
            ("npx -y a", "a"),
            ("npx a@latest", "a@latest"),
            ("npx a@1", "a@1"),
            ("npx a@^1.2.3", "a@^1.2.3"),
            ("npx @scope/a", "@scope/a"),
            ("npx github:a/b@1.2.3", "github:a/b@1.2.3"),
            ("npx a/b@1.2.3", "a/b@1.2.3"),
            ("npx ./a@1.2.3", "./a@1.2.3"),
            ("npx https://a.b/c@1.2.3", "https://a.b/c@1.2.3"),
            ("npx -p a@1.2.3 -p b b", "b"),
            ("uvx a", "a"),
            ("uvx --from git+https://a.b/c@1.2.3 a", "git+https://a.b/c@1.2.3"),
            ("uvx --from a==1.2.3 --with b a", "b"),
            ("uvx --from a,b==1.2.3 a", "a,b==1.2.3"),
            ("uvx --from a[x],b==1.2.3 a", "a[x],b==1.2.3"),
            ("uv run --with a C:\\s.py", "a"),
            ("uv run https://a.b/s.py", "https://a.b/s.py"),
            ("deno run -A jsr:@a/b", "jsr:@a/b"),
            ("deno run https://a.b/s.ts", "https://a.b/s.ts"),
            ("docker run --rm a/b", "a/b"),
            ("docker run -e K=a@sha256:x a:latest", "a:latest"),
            ("docker run localhost:5000/a", "localhost:5000/a"),
            ("docker run node:20.1.0 npx -y a", "a"),
            ("docker run --entrypoint npx node:20.1.0 -y a", "a"),
            ("docker exec box npx -y a", "a"),
            ("docker exec -i -e KEY -w /srv box npx -y a", "a"),
            ("podman exec -it --user=me box uvx a", "a"),
            ("bun --bun x a", "a"),
            ("deno --quiet run npm:a", "npm:a"),
            ("pipx --quiet run a", "a"),
            ("dnx A.Mcp --yes", "A.Mcp"),
            ("dotnet dnx A.Mcp", "A.Mcp"),
            ("go run a.b/c@latest", "a.b/c@latest"),
            ("uv run --with a==1.2.3 npx -y b", "b"),
        ] {
            assert_eq!(line(words), Fetch::NoVersion(package.into()), "{words}");
        }
    }

    #[test]
    fn a_line_from_which_it_cannot_be_told_is_unclear() {
        for words in
            ["npx", "npx -y", "npx -p", "docker run -e K", "uv run --with", "uv run", "deno run"]
        {
            assert_eq!(line(words), Fetch::Unclear, "{words}");
        }
        // Not read here, or one program behind another one.
        for words in [
            "corepack yarn dlx a@1.2.3",
            "pkgx a@1.2.3",
            "mise exec a@1.2.3",
            "uv run --with a==1.2.3 cmd /c npx b",
            "uv run --with a==1.2.3 npx b@1.2.3",
            "docker exec -i",
            "docker exec -i box",
            // Behind a program that nobody here knows, and in what a shell of a container is told.
            "dotenvx run -- npx a",
            "op run -- C:\\node\\npx.cmd a@1.2.3",
        ] {
            assert_eq!(line(words), Fetch::Unclear, "{words}");
        }
    }

    /// What it is told there is only that files of the folder decide. A program that is fetched is more than that.
    #[test]
    fn in_the_folder_of_a_project_what_is_fetched_is_known_too() {
        for (words, package) in [
            ("uv run npx -y a", "a"),
            ("poetry run uvx a", "a"),
            ("pnpm exec npx a", "a"),
            ("dotnet tool exec A.Mcp", "A.Mcp"),
            ("go run a.b/c@latest", "a.b/c@latest"),
        ] {
            assert_eq!(told(words, true), Fetch::NoVersion(package.into()), "{words}");
        }
        for words in
            ["npm create a", "npm init a", "yarn create a", "pnpm create a", "cargo install a"]
        {
            assert_eq!(told(words, true), Fetch::Unclear, "{words}");
        }
        for words in ["poetry run python -m a", "uv run python C:\\s.py", "pnpm exec a", "go run ."]
        {
            assert_eq!(told(words, true), Fetch::Nothing, "{words}");
        }
        assert_eq!(told("uv run python server", true), Fetch::NoFile("server".into()));
    }

    /// Each of these leads to another folder, another registry, another computer or a file that nobody looks at.
    #[test]
    fn an_option_that_is_not_known_is_refused_by_its_name() {
        for (words, option) in [
            ("npx --registry https://a.b a@1.2.3", "--registry"),
            ("npx --prefix=C:\\proj a@1.2.3", "--prefix"),
            ("npx --unknown 3 a@1.2.3", "--unknown"),
            ("npm --prefix C:\\proj run mcp", "--prefix"),
            ("npm --prefix C:\\proj exec --yes -- a@1.2.3", "--prefix"),
            ("npm exec a@1.2.3 --prefix C:\\proj", "--prefix"),
            ("npm run mcp --prefix C:\\proj", "--prefix"),
            ("pnpm -C C:\\proj dlx a@1.2.3", "-C"),
            ("yarn --cwd C:\\proj dlx a@1.2.3", "--cwd"),
            ("uvx --index-url https://a.b a==1.2.3", "--index-url"),
            ("uvx --python C:\\proj\\python.exe a==1.2.3", "--python"),
            ("uv --config-file C:\\x.toml run C:\\s.py", "--config-file"),
            ("uv run --env-file C:\\x.env C:\\s.py", "--env-file"),
            ("uv run --with-requirements C:\\r.txt C:\\s.py", "--with-requirements"),
            ("uv run -m module", "-m"),
            ("uv --directory C:\\proj run --with a==1.2.3 C:\\s.py", "--directory"),
            ("uv --directory C:\\a run --project=C:\\b C:\\s.py", "--directory"),
            ("uv --directory=C:\\proj tool run a@1.2.3", "--directory"),
            ("deno run --import-map C:\\m.json C:\\s.ts", "--import-map"),
            ("docker --context far run a:1.2.3", "--context"),
            ("docker run --privileged a:1.2.3", "--privileged"),
            ("docker exec --privileged box a", "--privileged"),
            ("cargo run --manifest-path C:\\proj\\Cargo.toml", "--manifest-path"),
            ("deno -q run --import-map C:\\m.json C:\\s.ts", "--import-map"),
            ("deno --config C:\\d.json run npm:a@1.2.3", "--config"),
            ("bun --cwd C:\\proj x a@1.2.3", "--cwd"),
            ("bun -r C:\\a.js x a@1.2.3", "-r"),
            ("pipx --global run a==1.2.3", "--global"),
            ("dnx A.Mcp@1.2.3 --source C:\\proj", "--source"),
            ("dnx A.Mcp --version 1.2.3", "--version"),
            ("dnx A.Mcp@1.2.3 --configfile=C:\\n.config", "--configfile"),
        ] {
            for in_project in [false, true] {
                assert_eq!(told(words, in_project), Fetch::Option(option.into()), "{words}");
            }
        }
        // In the folder of a project it would lead out of it.
        let there = "uv --directory C:\\x run C:\\x\\s.py";
        assert_eq!(line(there), Fetch::Nothing);
        assert_eq!(told(there, true), Fetch::Option("--directory".into()));
    }

    #[test]
    fn what_a_folder_decides_runs_only_in_the_folder_of_the_project() {
        for (words, what) in [
            ("npm run mcp", "npm run"),
            ("npm start", "npm start"),
            ("pnpm mcp", "pnpm mcp"),
            ("yarn mcp", "yarn mcp"),
            ("uv sync", "uv sync"),
            ("cargo run", "cargo run"),
            ("dotnet run", "dotnet run"),
            ("make", "make"),
        ] {
            assert_eq!(line(words), Fetch::Runs(what.into()), "{words}");
            assert_eq!(told(words, true), Fetch::Nothing, "{words}");
        }
        assert_eq!(line("docker compose up"), Fetch::Runs("docker compose".into()));
        // The command of a package that is installed in that folder.
        assert_eq!(line("uv --directory C:\\x run mcp-server"), Fetch::NoFile("mcp-server".into()));
        assert_eq!(told("uv run mcp-server", true), Fetch::Nothing);
    }

    /// A shell has it in one word.
    #[test]
    fn what_a_shell_of_a_container_is_told_to_fetch_is_refused() {
        for (before, told) in [("exec box", "npx -y a"), ("run node:20.1.0", "cd /srv && uvx a")] {
            let mut words: Vec<String> = before.split(' ').map(Into::into).collect();
            words.extend(["sh", "-c", told].map(Into::into));
            assert_eq!(of("docker", &words, false, |_| true), Fetch::Unclear, "{words:?}");
        }
    }

    #[test]
    fn a_program_that_is_here_fetches_nothing() {
        for words in [
            "node server.mjs",
            "uv run C:\\s.py",
            "uv run --frozen C:\\s.py --x",
            "deno run -A C:\\s.ts",
            "docker exec -i a b",
            "dotnet C:\\a\\server.dll --x",
            "stock-server --anything",
            "deno --quiet run C:\\s.ts",
            "bun --smol C:\\s.ts",
            "bun -r C:\\a.js C:\\s.ts",
        ] {
            assert_eq!(line(words), Fetch::Nothing, "{words}");
        }
    }
}
