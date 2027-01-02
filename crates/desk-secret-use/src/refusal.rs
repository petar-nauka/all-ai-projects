//! Why a session does not get what it asks: one line for the session in English, and, where he
//! should know of it, the words for the user in Bulgarian.
use crate::record::How;
use desk_words::{NAME, name, say, text};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The word is not one of a session that runs, or the asker is not in that session's job.
    NotASession,
    /// Between the session and the asker stands a second Claude Code, Codex or OpenCode, which may serve
    /// other sessions too.
    SecondClient,
    /// A program between the session and the asker has ended, so it cannot be seen whose it is.
    NoWayBack,
    /// Also for a secret of another project.
    NoSecret(String),
    /// Of the names in a `.env`: the client of this session reads such a file itself.
    NotForThisSession,
    /// In the project.
    NoFolder(String),
    SaidNo,
    NobodyAnswered,
    /// Three questions in a row had no "yes".
    ThreeInARow,
    /// One is asked and three wait.
    TooManyQuestions,
    BadVariable(String),
    CannotBeRead(Unreadable),
    /// These signs mean something to `cmd.exe`.
    SignsForCmd(String),
    NoProgram(String),
    /// Found, but it is no `.exe`, `.com`, `.cmd` or `.bat`.
    NotAProgram(String),
    Changed(String),
    /// Somebody writes in it at this moment.
    HeldByAnother(String),
    TooShort(String),
    /// With a zero in it, or longer than a variable of Windows can be.
    NoVariable(String),
    /// A key that cannot stand in a line of a request.
    NoHeader(String),
    StoreClosed,
    /// With his password, and he did not open them; or they were locked again before the start.
    Locked,
    /// By a program outside this one: with a lock such a value does not open.
    Altered(String),
    NotRecorded,
    /// What Windows said.
    NotStarted(i32),
    StoppedByUser,
    /// An MCP server that is not in the list, not for this session, or an address.
    NoServer,
    /// It is not what he has seen.
    ServerChanged(String),
    /// While it ran.
    ServerStopped,
    /// Something else than the client itself wants to speak with a server: the client asks him for each
    /// tool, and a command would go round that.
    NotTheClient,
    TooManyServers,
    /// The session ended or Project Desk closes.
    Over,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unreadable {
    /// It is not seen, or it turns the direction of the text.
    Sign(char),
    Encoded,
    TooLong,
}

/// So many signs of a command can still be read by a person.
pub const LONGEST_COMMAND: usize = 4_000;

impl Refusal {
    /// What the user reads in the window. `None`: the session is told, and he need not be.
    pub fn for_user(&self, session: &str) -> Option<String> {
        use Refusal::*;
        Some(match self {
            SecondClient | NoWayBack => say!(
                "Сесия „{session}“ поиска тайна през програма, която може да обслужва и други сесии. Отказах.", "Session “{session}” asked for a secret through a program that may also serve other sessions. The request was refused."
            ),
            NoSecret(name) => {
                say!("Сесия „{session}“ поиска „{name}“. За този проект няма такава тайна.", "Session “{session}” asked for “{name}”. There is no such secret for this project.")
            }
            NobodyAnswered => {
                say!("Сесия „{session}“ поиска тайна и не дочака отговор.", "Session “{session}” asked for a secret and got no answer in time.")
            }
            ThreeInARow => say!(
                "Три поредни въпроса на сесия „{session}“ останаха без „да“. Тя вече не може да пита за тайни.", "Three questions in a row from session “{session}” got no “yes”. It can no longer ask for secrets."
            ),
            CannotBeRead(why) => {
                say!("Отказах команда, която не може да се прочете: {}.", "A command that cannot be read was refused: {}.", why.for_user())
            }
            Changed(file) => {
                say!("{file} се промени, докато четеше. Командата не е пусната.", "{file} changed while you were reading. The command was not started.")
            }
            HeldByAnother(file) => {
                say!("Друга програма пише в {file}. Командата не е пусната.", "Another program is writing to {file}. The command was not started.")
            }
            TooShort(name) => say!(
                "„{name}“ е под 8 знака. Сесия не може да я ползва, но ти можеш да я копираш.", "“{name}” has fewer than 8 characters. A session cannot use it, but you can copy it."
            ),
            NoHeader(name) => say!(
                "„{name}“ не може да се прати на адрес: има знак, който не е латински.", "“{name}” cannot be sent to an address: it has a character that is not Latin."
            ),
            NoVariable(name) => say!(
                "„{name}“ не може да се подаде на команда: твърде дълга е или има знак, който Windows не приема.", "“{name}” cannot be given to a command: it is too long or has a character that Windows does not accept."
            ),
            Locked => say!(
                "„Тайни“ се заключи, преди командата на сесия „{session}“ да тръгне. Тя не е пусната.", "“Secrets” was locked before the command of session “{session}” could start. It was not started."
            ),
            Altered(name) => say!(
                "„{name}“ е променен извън {NAME} и не е даден. Провери за кои проекти е и напиши ключа отново.", "“{name}” was changed outside the app and was not given. Check which projects it is for and type the key again."
            ),
            NotRecorded => {
                text("Не можах да запиша, че тайната се ползва, затова командата не е пусната.", "It could not be recorded that the secret is being used, so the command was not started.").into()
            }
            ServerChanged(name) => say!(
                "MCP сървърът „{name}“ е променен, откакто си го видял, и не тръгна за сесия „{session}“. Виж го в „Тайни“, „MCP сървъри“.", "The MCP server “{name}” has changed since you saw it and did not start for session “{session}”. Look at it in “Secrets”, “MCP servers”."
            ),
            NotTheClient => say!(
                "Команда в сесия „{session}“ поиска да говори направо с MCP сървър. Отказах.", "A command in session “{session}” wanted to speak directly with an MCP server. The request was refused."
            ),
            NotStarted(_) => say!(
                "Разрешената команда на сесия „{session}“ не тръгна: {}.", "The allowed command of session “{session}” did not start: {}.",
                self.why_not_started(None)
            ),
            // The page of the secrets has its own words for a store that does not open.
            NotASession | NotForThisSession | NoFolder(_) | SaidNo | TooManyQuestions
            | BadVariable(_) | SignsForCmd(_)
            | NoProgram(_) | NotAProgram(_) | StoreClosed | StoppedByUser | NoServer
            | TooManyServers | ServerStopped | Over => {
                return None;
            }
        })
    }

    /// Why a command that he was asked about did not start, for the list of the uses. `gone`: when
    /// nobody waited for it any more, why.
    pub(crate) fn why_not_started(&self, gone: Option<How>) -> String {
        use Refusal::*;
        match self {
            NoSecret(_) => {
                text("тайната вече не е за този проект", "the secret is no longer for this project")
                    .into()
            }
            Changed(file) => {
                say!("{file} се промени, докато четеше", "{file} changed while you were reading")
            }
            HeldByAnother(file) => {
                say!("друга програма пишеше в {file}", "another program was writing to {file}")
            }
            TooShort(name) => {
                say!("„{name}“ е под 8 знака", "“{name}” has fewer than 8 characters")
            }
            NoHeader(name) => say!(
                "„{name}“ не може да се прати на адрес",
                "“{name}” cannot be sent to an address"
            ),
            NoVariable(name) => say!(
                "„{name}“ не може да се подаде на команда",
                "“{name}” cannot be given to a command"
            ),
            StoreClosed => {
                text("тайните не можаха да се отворят", "the secrets could not be opened").into()
            }
            Locked => text(
                "„Тайни“ се заключи, преди да тръгне",
                "“Secrets” was locked before it could start",
            )
            .into(),
            Altered(name) => {
                say!("„{name}“ е променен извън {NAME}", "“{name}” was changed outside the app")
            }
            NotStarted(code) => say!(
                "Windows не я пусна (грешка {code})",
                "Windows did not start it (error {code})"
            ),
            NotASession => {
                text("не се вижда коя сесия я иска", "it is not clear which session wants it")
                    .into()
            }
            _ => match gone {
                Some(How::SessionOver) => text("сесията приключи", "the session ended"),
                Some(How::WindowClosed) => {
                    text(concat!(name!(), " се затвори"), "the app was closed")
                }
                _ => text("сесията спря да чака", "the session stopped waiting"),
            }
            .into(),
        }
    }
}

impl Unreadable {
    fn for_user(&self) -> String {
        match self {
            Self::Sign(sign) => say!("скрит знак {}", "a hidden character {}", code(*sign)),
            Self::Encoded => text("част от нея е кодирана", "a part of it is encoded").into(),
            Self::TooLong => {
                say!("над {LONGEST_COMMAND} знака", "over {LONGEST_COMMAND} characters")
            }
        }
    }
}

pub(crate) fn code(sign: char) -> String {
    format!("U+{:04X}", sign as u32)
}

/// What `desk-secret` prints for the session.
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Refusal::*;
        match self {
            NotASession => write!(f, "this is not a running session of \"{NAME}\""),
            SecondClient => write!(
                f,
                "asked through a second Claude Code, Codex or OpenCode inside the session; run it from the session itself"
            ),
            NoWayBack => write!(
                f,
                "a program between the session and this one has ended; run it directly, not in the background of a shell"
            ),
            NoSecret(name) => {
                write!(f, "no secret \"{name}\" for this project; see desk-secret list")
            }
            NotForThisSession => write!(
                f,
                "the names are only for a session that may not read such a file; read the file itself"
            ),
            NoFolder(name) => write!(f, "no such folder in this project: {name}"),
            SaidNo => write!(f, "the user said no; do not ask again, talk to the user"),
            NobodyAnswered => write!(f, "nobody answered in time; talk to the user"),
            ThreeInARow => write!(
                f,
                "the last three requests had no yes, so this session may not ask until the user allows it in \"{NAME}\"; do not retry, talk to the user"
            ),
            TooManyQuestions => {
                write!(f, "too many requests of this session wait for the user; ask one at a time")
            }
            BadVariable(name) => write!(f, "a secret cannot be put in {name}"),
            CannotBeRead(why) => {
                write!(f, "the command cannot be shown to the user: ")?;
                match why {
                    Unreadable::Sign(sign) => write!(f, "hidden sign {}", code(*sign)),
                    Unreadable::Encoded => write!(f, "a part of it is encoded"),
                    Unreadable::TooLong => write!(f, "over {LONGEST_COMMAND} signs"),
                }
            }
            SignsForCmd(signs) => {
                write!(f, "these signs are not allowed for a .cmd or .bat program: {signs}")
            }
            NoProgram(name) => write!(f, "program not found in PATH: {name}"),
            NotAProgram(name) => {
                write!(f, "not an .exe, .com, .cmd or .bat: {name}; name the program that runs it")
            }
            Changed(file) => write!(f, "{file} changed while the user was reading; ask again"),
            HeldByAnother(file) => write!(f, "another program is writing in {file}; ask again"),
            TooShort(name) => {
                write!(f, "\"{name}\" is too short to be hidden in the output")
            }
            NoHeader(name) => write!(f, "\"{name}\" cannot be sent to an address"),
            NoVariable(name) => write!(f, "\"{name}\" cannot be given in a variable"),
            StoreClosed => write!(f, "the secrets cannot be opened now; tell the user"),
            Locked => write!(f, "the secrets are locked and the user did not open them"),
            Altered(name) => write!(
                f,
                "\"{name}\" was changed outside \"{NAME}\" and is not given; tell the user"
            ),
            NotRecorded => write!(f, "the use could not be recorded; nothing was run"),
            NotStarted(code) => write!(f, "Windows did not start the command (error {code})"),
            StoppedByUser => write!(f, "the user stopped the command; talk to the user"),
            NoServer => write!(f, "no such MCP server for this session"),
            ServerChanged(name) => write!(
                f,
                "the MCP server \"{name}\" changed since the user saw it; the user has to look at it in \"{NAME}\""
            ),
            ServerStopped => write!(
                f,
                "the user removed or changed this MCP server or its key, so it was stopped; talk to the user"
            ),
            NotTheClient => {
                write!(f, "only the client starts an MCP server, not a command of the session")
            }
            TooManyServers => write!(f, "too many MCP servers run now"),
            Over => write!(f, "the session or \"{NAME}\" is closing"),
        }
    }
}
