//! What the window shows: the question, a use that goes on, and the news of the rest. The words are
//! ready, in the language in which the program speaks at that moment.
use crate::command::{Command, Piece, pieces, readable};
use crate::mcp::{McpServer, McpWay};
use crate::record::{How, Wanted};
use crate::refusal::Refusal;
use desk_secrets::Entry;
use desk_words::{name, say, text};
use serde::Serialize;
use std::path::Path;
use std::time::SystemTime;

pub const ONCE: &str = "Само този път";
pub const UNTIL_THE_END: &str = "До края на сесията";
pub const NO: &str = "Не";

/// Three answers, „Само този път“ first. The window does not give it the keyboard, and lets its
/// buttons work only after a second and, for a long command, after its end was shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Question {
    pub number: u64,
    /// As `Session::id`.
    pub session: String,
    /// „Сесия „Каталог“ иска да ползва „Ключ за магазина““
    pub title: String,
    pub secrets: Vec<Wanted>,
    pub project: String,
    /// Where the command runs.
    pub folder: String,
    /// The program, with its full path, and each argument by itself.
    pub command: Vec<Vec<Piece>>,
    /// How many signs the command has.
    pub signs: usize,
    /// „check.mjs: променен преди 2 минути“, one for each file of the project in the command, and
    /// for each other one that changed within a day.
    pub files: Vec<String>,
    /// Lines under the command. When it is code, the one about it comes first.
    pub warnings: Vec<String>,
    /// The command is a shell or has code in it: show its lines as lines.
    pub code: bool,
    /// Whether „До края на сесията“ is offered.
    pub until_the_end: bool,
    /// It is for the key of the MCP server with this name.
    pub server: Option<String>,
}

/// What he answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Once,
    /// For these secrets in this session, also for other commands.
    UntilTheEnd,
    No,
}

/// A command that runs with a secret in it. For the quiet line with „Спри“ and, when nobody was
/// asked, „Отнеми разрешението“.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Use {
    pub number: u64,
    pub session: String,
    /// „Сесия „Каталог“ ползва „Ключ за магазина““
    pub title: String,
    pub secrets: Vec<Wanted>,
    pub command: Vec<Vec<Piece>>,
    /// In milliseconds since 1970.
    pub since: u64,
    /// It runs with a „До края на сесията“ that was given for an earlier command.
    pub not_asked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum News {
    /// The question goes away by itself: nobody answered, the session stopped asking or ended.
    QuestionGone {
        number: u64,
        session: String,
        /// Why.
        words: String,
    },
    Started(Use),
    Ended {
        number: u64,
        session: String,
        how: How,
    },
    /// Something was not given, and he should know. The newest for a session is enough.
    Refused {
        session: String,
        words: String,
    },
    /// It got the names in a `.env`, and no value. Of each file it is said once in a run.
    Named {
        session: String,
        words: String,
    },
    /// The session may not ask any more, until `Uses::let_ask_again`.
    MayNotAsk {
        session: String,
        words: String,
    },
}

pub(crate) fn names(secrets: &[Wanted]) -> String {
    let names: Vec<_> = secrets.iter().map(|s| say!("„{}“", "“{}”", s.name)).collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => {
            say!("{} и {last}", "{} and {last}", rest.join(", "))
        }
        _ => names.concat(),
    }
}

/// Why a server that ran was ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ServerEnds {
    Removed,
    Changed,
    Key,
    /// The list itself cannot be read, so nobody knows whether he still wants it.
    Unread,
}

/// Why the key does not go to a program of this computer that listens where his server did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NotThere {
    Several(String),
    /// The name of its file.
    OfASession(String),
    /// Another one than he saw.
    Another(String),
    Unknown,
}

pub(crate) fn key_kept_back(server: &str, session: &str, port: u16, why: &NotThere) -> String {
    match why {
        NotThere::Several(names) => say!(
            "Ключът на MCP сървъра „{server}“ не беше изпратен в сесия „{session}“: на порт {port} слушат няколко програми ({names}) и не се знае коя ще го получи. Спри излишната и пусни сесията отново.",
            "The key of the MCP server “{server}” was not sent in session “{session}”: several programs listen on port {port} ({names}), and it is not known which one would get it. Stop the one you do not need and start the session again."
        ),
        NotThere::OfASession(name) => say!(
            "Ключът на MCP сървъра „{server}“ не беше изпратен в сесия „{session}“: на порт {port} слуша „{name}“, пусната от сесия, а не от теб.",
            "The key of the MCP server “{server}” was not sent in session “{session}”: “{name}”, which listens on port {port}, was started by a session and not by you."
        ),
        NotThere::Another(name) => say!(
            "Ключът на MCP сървъра „{server}“ не беше изпратен в сесия „{session}“: на порт {port} слуша друга програма ({name}), а не тази, която си видял. Ако е правилната, отвори сървъра в списъка и го виж пак.",
            "The key of the MCP server “{server}” was not sent in session “{session}”: another program ({name}) listens on port {port}, not the one that you saw. If it is the right one, open the server in the list and look at it again."
        ),
        NotThere::Unknown => say!(
            "Ключът на MCP сървъра „{server}“ не беше изпратен в сесия „{session}“: Windows не казва коя програма слуша на порт {port}. Ако сървърът има адрес с https, напиши него.",
            "The key of the MCP server “{server}” was not sent in session “{session}”: Windows does not say which program listens on port {port}. If the server has an address with https, type that one."
        ),
    }
}

pub(crate) fn server_stopped(server: &str, session: &str, why: ServerEnds) -> String {
    match why {
        ServerEnds::Removed => say!(
            "MCP сървърът „{server}“ е махнат от списъка и спря за сесия „{session}“.",
            "The MCP server “{server}” was removed from the list and has stopped for session “{session}”."
        ),
        ServerEnds::Changed => say!(
            "MCP сървърът „{server}“ е променен в списъка и този, който работеше за сесия „{session}“, спря.",
            "The MCP server “{server}” was changed in the list, and the one that ran for session “{session}” has stopped."
        ),
        ServerEnds::Unread => say!(
            "Списъкът с MCP сървърите не може да се прочете, затова „{server}“ спря за сесия „{session}“.",
            "The list of the MCP servers cannot be read, so “{server}” has stopped for session “{session}”."
        ),
        ServerEnds::Key => say!(
            "Ключът на MCP сървъра „{server}“ е променен или вече го няма, затова сървърът спря за сесия „{session}“.",
            "The key of the MCP server “{server}” was changed or is gone, so the server has stopped for session “{session}”."
        ),
    }
}

/// Why a question went away by itself. `None`: its time was over.
pub(crate) fn gone(why: Option<How>, session: &str) -> String {
    match why {
        None => Refusal::NobodyAnswered.for_user(session).unwrap_or_default(),
        Some(How::SessionOver) => say!(
            "Сесия „{session}“ приключи, преди да отговориш.",
            "Session “{session}” ended before you answered."
        ),
        Some(How::WindowClosed) => {
            text(concat!(name!(), " се затваря."), "The app is closing.").into()
        }
        Some(_) => say!(
            "Сесия „{session}“ спря да чака отговора ти.",
            "Session “{session}” stopped waiting for your answer."
        ),
    }
}

pub(crate) fn shown(command: &Command) -> Vec<Vec<Piece>> {
    command.words().map(|word| pieces(&word)).collect()
}

pub(crate) fn files(command: &Command) -> Vec<String> {
    let told = command.files.iter().filter(|file| file.is_told());
    told.map(|file| format!("{}: {}", file.name, changed(file.changed))).collect()
}

pub(crate) fn warnings(command: &Command, many: bool) -> Vec<String> {
    let mut all = Vec::new();
    if command.code {
        all.push(
            text(
                "Тук командата е написан код. Прочети го целия, преди да разрешиш.",
                "This command is itself a piece of code. Read all of it before you allow it.",
            )
            .into(),
        );
    }
    all.push(if many {
        text("Командата получава тайните и може да ги прати навън или да ги запише във файл. Разреши само ако знаеш какво прави.", "The command gets the secrets and can send them out or write them to a file. Allow it only if you know what it does.").into()
    } else {
        text("Командата получава тайната и може да я прати навън или да я запише във файл. Разреши само ако знаеш какво прави.", "The command gets the secret and can send it out or write it to a file. Allow it only if you know what it does.").into()
    });
    all.push(
        text(
            "Тя може да чете и други файлове на проекта, които сесията може да е писала.",
            "It can also read other files of the project, which the session may have written.",
        )
        .into(),
    );
    all.push(if many {
        text(
            "Сесията вижда какво изписва командата, без тайните.",
            "The session sees what the command prints, without the secrets.",
        )
        .into()
    } else {
        text(
            "Сесията вижда какво изписва командата, без тайната.",
            "The session sees what the command prints, without the secret.",
        )
        .into()
    });
    all
}

/// A line when the command names another place than he wrote beside the secret. It is a help and no lock: a
/// command can hide where it goes. Nothing when one of the secrets has no address, for the place can be its.
pub(crate) fn elsewhere(command: &Command, entries: &[Entry]) -> Option<String> {
    let own: Vec<_> =
        entries.iter().map(|one| places(&one.address).into_iter().next()).collect::<Option<_>>()?;
    let words: Vec<String> = command.words().skip(1).collect();
    let named = words.iter().filter(|word| word.contains("://")).flat_map(|word| places(word));
    let other = named.into_iter().find(|place| !own.contains(place))?;
    let (other, own) = (readable(&other), readable(&own.join(", ")));
    Some(say!(
        "Командата сочи към {other}, а при тайната е записан адрес {own}.",
        "The command names {other}, and the address beside the secret is {own}."
    ))
}

/// The servers in a text, in small letters and with the port where it is not the usual one. A text with no `://`
/// is taken for an address whole.
fn places(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut add = |scheme: &str, rest: &str| {
        let ends = |c: char| c.is_whitespace() || "/?#\\\"'`<>|;,)}".contains(c);
        let place = rest.split(ends).next().unwrap_or_default();
        let place = place.rsplit('@').next().unwrap_or_default().to_lowercase();
        let usual = if scheme.ends_with("http") { ":80" } else { ":443" };
        let place = place.strip_suffix(usual).unwrap_or(&place).trim_end_matches('.');
        if !place.is_empty() {
            all.push(place.to_owned());
        }
    };
    if !text.contains("://") {
        add("", text.trim());
        return all;
    }
    let parts: Vec<&str> = text.split("://").collect();
    for pair in parts.windows(2) {
        add(&pair[0].to_lowercase(), pair[1]);
    }
    all
}

/// What gets the key of an MCP server.
pub(crate) enum Starts<'a> {
    Program(&'a Command),
    /// It stays where it is, and nothing runs here.
    Address(&'a str),
}

impl<'a> Starts<'a> {
    /// `command`: of a server that is a program.
    pub fn of(server: &'a McpServer, command: Option<&'a Command>) -> Self {
        match (command, &server.way) {
            (None, McpWay::Address(address)) => Self::Address(address),
            (Some(command), _) => Self::Program(command),
            // Nobody asks so: the words of it are what he has written.
            (None, McpWay::Program(_)) => Self::Address(""),
        }
    }

    pub fn words(&self) -> Vec<String> {
        match self {
            Self::Program(command) => command.words().collect(),
            Self::Address(address) => vec![(*address).into()],
        }
    }

    /// What can be written down before anybody knows whether the key stands in the rest.
    pub fn begins(&self) -> Option<String> {
        match self {
            Self::Program(command) => command.words().next(),
            Self::Address(address) => {
                let place = address.split('/').take(3).collect::<Vec<_>>().join("/");
                Some(place.split('?').next().unwrap_or_default().into())
            }
        }
    }
}

/// For the key of an MCP server. `session`: its name in the window and the one that he reads; `place`: the name
/// of the project and the folder.
pub(crate) fn for_a_server(
    server: &str,
    secrets: Vec<Wanted>,
    starts: &Starts,
    session: (&str, &str),
    place: (&str, &Path),
) -> Question {
    let words = starts.words();
    let command = match starts {
        Starts::Program(command) => Some(*command),
        Starts::Address(_) => None,
    };
    Question {
        number: 0,
        session: session.0.into(),
        title: say!(
            "Сесия „{}“ пуска MCP сървъра „{server}“ с {}",
            "Session “{}” starts the MCP server “{server}” with {}",
            session.1,
            names(&secrets)
        ),
        secrets,
        project: place.0.into(),
        folder: place.1.to_string_lossy().into_owned(),
        command: words.iter().map(|word| pieces(word)).collect(),
        signs: words.iter().map(|w| w.chars().count()).sum::<usize>() + words.len() - 1,
        files: command.map(files).unwrap_or_default(),
        warnings: warnings_of_a_server(command, &words),
        code: command.is_some_and(|command| command.code),
        until_the_end: false,
        server: Some(server.into()),
    }
}

/// Nobody answered before the start.
pub(crate) fn not_started(session: &str) -> String {
    say!(
        "Сесия „{session}“ не е пусната: няма отговор за ключа. Натисни „Пусни“ пак.",
        "Session “{session}” was not started: there was no answer about the key. Press “Start” again."
    )
}

/// He was not there, or the client did not wait so long.
pub(crate) fn server_not_started(server: &str, session: &str) -> String {
    say!(
        "MCP сървърът „{server}“ не тръгна в сесия „{session}“: нямаше отговор за ключа. В терминала го пускаш с „/mcp“ и „Reconnect“. В разговор спри сесията и я пусни пак.",
        "The MCP server “{server}” did not start in session “{session}”: there was no answer about the key. In the terminal you start it with “/mcp” and “Reconnect”. In a conversation, stop the session and start it again."
    )
}

/// What it runs he has seen and allowed before; the question is only for the key.
fn warnings_of_a_server(command: Option<&Command>, words: &[String]) -> Vec<String> {
    let is_here = || {
        let address = words.first().and_then(|word| desk_web::Address::of(word));
        address.is_some_and(|address| address.port_here().is_some())
    };
    let code = command
        .is_some_and(|command| command.code)
        .then(|| text("Тук командата е написан код.", "This command is itself a piece of code."));
    let rest = [
        match command {
            Some(_) => text(
                "Сървърът получава ключа и може да го прати навън или да го запише във файл. Сесията не го вижда.",
                "The server gets the key and can send it out or write it to a file. The session does not see it.",
            ),
            None if is_here() => text(
                "Ключът отива при програмата на този компютър, която слуша на този порт, ако е тази, която си видял. Сесията не го вижда.",
                "The key goes to the program of this computer that listens on this port, if it is the one that you saw. The session does not see it.",
            ),
            None => text(
                "Ключът отива само на този адрес. Сесията не го вижда.",
                "The key goes only to this address. The session does not see it.",
            ),
        },
        text(
            "Ако се пусне пак в тази сесия, получава ключа, без да те питат. В нова сесия ще те питат пак.",
            "If it is started again in this session, it gets the key without asking you. In a new session you will be asked again.",
        ),
    ];
    code.into_iter().chain(rest).map(String::from).collect()
}

fn changed(when: Option<SystemTime>) -> String {
    let Some(when) = when else {
        return text("не се знае кога е променен", "it is not known when it was changed").into();
    };
    // A time in the future is as good as now.
    let minutes = when.elapsed().unwrap_or_default().as_secs() / 60;
    let count = |n: u64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let ago = match minutes {
        0 => text("по-малко от минута", "less than a minute").into(),
        1..60 => count(minutes, text("минута", "minute"), text("минути", "minutes")),
        60..1440 => count(minutes / 60, text("час", "hour"), text("часа", "hours")),
        _ => count(minutes / 1440, text("ден", "day"), text("дни", "days")),
    };
    say!("променен преди {ago}", "changed {ago} ago")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_time_of_a_change_is_said_in_words() {
        let ago = |seconds| changed(SystemTime::now().checked_sub(Duration::from_secs(seconds)));
        for (seconds, words) in [
            (5, "по-малко от минута"),
            (65, "1 минута"),
            (125, "2 минути"),
            (3700, "1 час"),
            (8000, "2 часа"),
            (90_000, "1 ден"),
            (400_000, "4 дни"),
        ] {
            assert_eq!(ago(seconds), format!("променен преди {words}"));
        }
        assert_eq!(changed(None), "не се знае кога е променен");
        let later = SystemTime::now() + Duration::from_secs(9000);
        assert_eq!(changed(Some(later)), "променен преди по-малко от минута");
    }

    #[test]
    fn a_place_is_the_server_to_which_an_address_leads() {
        for (text, place) in [
            ("https://N8N.example.com/api/v1?limit=1", "n8n.example.com"),
            ("n8n.example.com", "n8n.example.com"),
            ("https://n8n.example.com:443", "n8n.example.com"),
            ("http://localhost:5678/", "localhost:5678"),
            ("http://localhost:80/x", "localhost"),
            ("https://n8n.example.com@other.example/x", "other.example"),
            ("--url=https://other.example?a=n8n.example.com", "other.example"),
            ("fetch('https://other.example')", "other.example"),
        ] {
            assert_eq!(places(text), [place], "{text}");
        }
        assert_eq!(places("https://a.example https://b.example/"), ["a.example", "b.example"]);
        assert!(places("").is_empty() && places("https:///x").is_empty());
    }

    #[test]
    fn several_secrets_are_named_in_one_line() {
        let wanted = |name: &str| Wanted { number: 1, name: name.into(), variable: "A".into() };
        assert_eq!(names(&[wanted("А")]), "„А“");
        assert_eq!(names(&[wanted("А"), wanted("Б"), wanted("В")]), "„А“, „Б“ и „В“");
    }
}
