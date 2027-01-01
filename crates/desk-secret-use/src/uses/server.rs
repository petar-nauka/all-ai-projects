//! A session speaks with an MCP server of his list. The window starts the server, with its key, in a job of its
//! own, and carries what the two say; the session never has the command, and never the key.
use super::*;
use crate::mcp::{self, McpPlaces, McpSeen, McpServer, McpWay, web};
use crate::question::{ServerEnds, Starts};
use crate::room::Room;
use crate::uses::address::Goal;
use crate::wire::LONGEST_PIECE;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::sync::atomic::AtomicBool;

/// For all sessions together: each is a program that stays.
const MOST: usize = 120;
/// The same server for one session. A client that starts it anew may still have the one before.
const MOST_ALIKE: usize = 3;
/// After the end of its input a server has this long to end by itself.
const TO_END: Duration = Duration::from_secs(3);

/// A server and the mark of his "yes", as the window keeps them.
pub type McpKept = (McpServer, Vec<u8>);

/// One that runs now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningServer {
    /// For „Спри“.
    pub number: u64,
    pub server: i64,
    pub name: String,
    pub session: String,
    /// As it is called now.
    pub session_name: String,
    /// In milliseconds since 1970.
    pub since: u64,
}

pub(super) struct Serves {
    about: RunningServer,
    job: Arc<Job>,
    /// As it was when it started, and its key.
    kept: McpKept,
    key: Option<Entry>,
}

/// `desk-mcp.exe`, held as long as the window runs, so that nobody writes another program in its place.
pub(super) struct OurClient {
    _held: File,
    identity: (u32, u64),
}

impl Serves {
    pub fn job(&self) -> &Arc<Job> {
        &self.job
    }
}

impl OurClient {
    /// `None`: it is not there, and then no server starts.
    pub fn at(path: &Path) -> Option<Self> {
        let held = read_only_by_others(path).ok()?;
        let identity = win::identity(&held).ok()?;
        Some(Self { _held: held, identity })
    }

    /// Whether this process was started from it. The name says nothing: another program can have the same.
    fn is(&self, process: &Process) -> bool {
        let own = process.file().and_then(|path| win::identity(&read_only_by_others(&path)?));
        own.is_ok_and(|own| own == self.identity)
    }
}

fn read_only_by_others(path: &Path) -> io::Result<File> {
    OpenOptions::new().read(true).share_mode(1).open(path)
}

/// What a start of Claude Code gets.
pub struct ForClaude;

impl ForClaude {
    /// The text for `--mcp-config`. It holds no command of a server, no key and no word: `program` is
    /// `desk-mcp.exe`, with the number of the server. So it is with an address that gets a key: the window asks it.
    pub fn text(program: &Path, servers: &[(i64, &McpServer)]) -> String {
        let entries = servers.iter().map(|(number, server)| {
            let entry = match &server.way {
                McpWay::Address(url) if !server.is_carried() => json!({"type": "http", "url": url}),
                _ => json!({"type": "stdio", "command": program, "args": [number.to_string()]}),
            };
            (server.for_clients(), entry)
        });
        json!({"mcpServers": entries.collect::<Map<String, Value>>()}).to_string()
    }
}

/// How long Codex lets a server start: longer than a question for a key stands. By itself it waits for 10 seconds.
const FOR_A_START: u64 = PATIENCE.as_secs() + 30;

/// Nobody knows it before a session of Codex starts, and it is worth nothing in the next start. So no file that was
/// written before a start can name its servers or ask for them. Codex reads
/// `.codex/config.toml` of a project beside the settings of the start, and there one line for a tool of a server
/// whose name is known would let it run without a question (`tools.<name>.approval_mode`, SEEN in 0.180.0). During the
/// same start it holds only as long as Codex does not read that file again: so no terminal of Codex gets a server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartMark {
    /// Ends the names of the servers. The session sees it.
    name: String,
    /// `desk-mcp` gives it back. It begins with the name.
    word: String,
}

/// So many letters of the mark are in the names.
const OF_THE_NAME: usize = 8;
/// So many letters come after them in the word alone.
const OF_THE_WORD: usize = 32;

impl StartMark {
    /// For one start of a session of Codex.
    pub fn new() -> io::Result<Self> {
        let mut name = win::random_word()?;
        name.truncate(OF_THE_NAME);
        let word = format!("{name}{}", win::random_word()?);
        Ok(Self { name, word })
    }

    /// Where he reads what would be started, before it is.
    pub fn shown() -> Self {
        Self { name: "…".into(), word: "…".into() }
    }
}

/// What a start of Codex gets.
pub struct ForCodex;

impl ForCodex {
    /// For [`Session::marks`](super::Session::marks): the words that stand in the arguments of one start. They are
    /// read from there and kept nowhere before it, so two starts of one session take nothing from each other.
    pub fn marks(arguments: &[OsString]) -> Vec<String> {
        let of = |one: &OsString| {
            let (name, args) = one.to_str()?.strip_prefix("mcp_servers.")?.split_once(".args=")?;
            let [_, word]: [String; 2] = serde_json::from_str(args).ok()?;
            let own = word.get(..OF_THE_NAME)?;
            let is_ours = word.len() == OF_THE_NAME + OF_THE_WORD && name.ends_with(own);
            is_ours.then_some(word)
        };
        let mut all: Vec<_> = arguments.iter().filter_map(of).collect();
        all.dedup();
        all
    }

    /// The settings, each for one `-c`. As with Claude Code there is no command of a server, no key and no word in
    /// them: only the name of the variable in which the session has its word, because Codex gives a server none
    /// that is not named. READ in the source of 0.180.0: they hold for this start, and Codex writes them in no file.
    pub fn settings(
        program: &Path,
        servers: &[(i64, &McpServer)],
        mark: &StartMark,
    ) -> Vec<String> {
        // A text of JSON is one of TOML too, for all that can stand here.
        let of = |(number, server): &(i64, &McpServer)| {
            let mut all = match &server.way {
                McpWay::Address(url) if !server.is_carried() => vec![("url", json!(url))],
                _ => vec![
                    ("command", json!(program)),
                    ("args", json!([number.to_string(), mark.word])),
                    ("env_vars", json!([VARIABLE])),
                    ("startup_timeout_sec", json!(FOR_A_START)),
                ],
            };
            // Without it Codex decides by the words of the server which tool it asks about.
            all.push(("default_tools_approval_mode", json!("prompt")));
            let name = format!("{}-{}", server.for_clients(), mark.name);
            all.into_iter()
                .map(|(what, how)| format!("mcp_servers.{name}.{what}={how}"))
                .collect::<Vec<_>>()
        };
        servers.iter().flat_map(of).collect()
    }
}

impl Uses {
    /// The servers that run now, the oldest first.
    pub fn servers(&self) -> Vec<RunningServer> {
        let state = self.inner.lock();
        let run = state.requests.values().filter_map(|pending| {
            let mut about = pending.serves.as_ref()?.about.clone();
            if let Some(held) = state.sessions.get(&pending.word) {
                about.session_name.clone_from(&held.name);
            }
            Some(about)
        });
        run.collect()
    }

    /// After each change of the list of the servers or of the keys: one that runs and is not so any more is ended at
    /// once. It has its key, and its new start is looked at as any other.
    pub fn servers_changed(&self) {
        // The list and the keys are read with nothing locked here.
        let run: Vec<_> = {
            let state = self.inner.lock();
            let all = state.requests.iter().filter_map(|(n, r)| Some((*n, r.serves.as_ref()?)));
            all.map(|(n, one)| (n, one.about.clone(), one.kept.clone(), one.key.clone())).collect()
        };
        for (number, about, kept, key) in run {
            let Some(why) = self.inner.is_other(about.server, &kept, key.as_ref()) else {
                continue;
            };
            let state = self.inner.lock();
            let Some(pending) = state.requests.get(&number) else { continue };
            // It ends already, and he was told if it was for this.
            if pending.halt.why.get().is_some() {
                continue;
            }
            pending.halt.set(How::ServerChanged);
            let session = state.sessions.get(&pending.word).map(|held| held.name.clone());
            drop(state);
            let words = question::server_stopped(&about.name, &session.unwrap_or_default(), why);
            self.inner.window.tell(News::Refused { session: about.session, words });
        }
    }

    /// Of which session the server is in whose job this process runs. The window starts the servers, so they are
    /// in no job of a session.
    pub fn serves_session(&self, process: BorrowedHandle<'_>) -> Option<String> {
        let state = self.inner.lock();
        let mut all = state.requests.values().filter_map(|r| r.serves.as_ref());
        all.find(|one| one.job.holds(process)).map(|one| one.about.session.clone())
    }
}

impl Inner {
    /// Whether the list has another one under this number now, or „Тайни“ another key. When the list cannot be read,
    /// nobody knows whether he still wants it, and it ends too. When only the keys cannot be read, nothing is known to
    /// have changed.
    fn is_other(&self, server: i64, kept: &McpKept, key: Option<&Entry>) -> Option<ServerEnds> {
        match (self.setup.servers)(server) {
            Err(_) => return Some(ServerEnds::Unread),
            Ok(None) => return Some(ServerEnds::Removed),
            Ok(Some(now)) if now != *kept => return Some(ServerEnds::Changed),
            Ok(Some(_)) => {}
        }
        let entries = self.setup.store.list().ok()?;
        key.is_some_and(|key| !entries.contains(key)).then_some(ServerEnds::Key)
    }

    /// The keys of the servers with which this session starts. One that does not come now, because „Тайни“ is
    /// locked, is asked for again when its server starts.
    pub(super) fn keys_of(&self, session: &Session) -> BTreeMap<i64, Stays> {
        let one = |number: &i64| {
            let (server, _) = (self.setup.servers)(*number).ok()??;
            let key = server.key?;
            // One for which he is asked each time comes only with his answer.
            let of =
                self.key_entry(&session.project, key.secret).ok().filter(|entry| !entry.ask)?;
            let value = Guarded::new(&self.setup.store.value(key.secret).ok()?).ok()?;
            Some((*number, Stays { of, value }))
        };
        session.servers.iter().filter_map(one).collect()
    }

    pub(super) fn key_entry(&self, project: &Project, secret: i64) -> Result<Entry, Refusal> {
        let all = self.setup.store.list().map_err(|_| Refusal::StoreClosed)?;
        let own = all.into_iter().find(|e| e.number == secret && e.is_for(project));
        own.ok_or_else(|| Refusal::NoSecret(secret.to_string()))
    }

    /// The store first: it knows whether the value is another one now.
    fn key(&self, asked: &Asked, server: i64, entry: &Entry) -> Result<Hidden, Refusal> {
        let value = match self.setup.store.value(entry.number) {
            Ok(value) => value,
            Err(SecretError::Locked) => {
                let state = self.lock();
                let stays = state.sessions.get(&asked.word).and_then(|h| h.keys.get(&server));
                let stays = stays.filter(|stays| stays.of == *entry);
                stays.and_then(|stays| stays.value.clear().ok()).ok_or(Refusal::Locked)?
            }
            Err(SecretError::Altered(_)) => {
                return Err(Refusal::Altered(command::readable(&entry.name)));
            }
            Err(_) => return Err(Refusal::StoreClosed),
        };
        if !is_long_enough(value.expose()) {
            return Err(Refusal::TooShort(entry.name.clone()));
        }
        if !command::fits(value.expose()) {
            return Err(Refusal::NoVariable(entry.name.clone()));
        }
        Ok(value)
    }

    /// The server may end and be started again in this session: then it has it too, also after the lock.
    fn keep_key(&self, asked: &Asked, server: i64, of: &Entry, value: &Hidden) {
        let Ok(value) = Guarded::new(value) else { return };
        if let Some(held) = self.lock().sessions.get_mut(&asked.word) {
            held.keys.insert(server, Stays { of: of.clone(), value });
        }
    }

    /// Asks him, once for a server and a session. The error says whether he was asked.
    fn may_have_its_key(
        &self,
        asked: &Asked,
        number: i64,
        server: &str,
        entry: &Entry,
        wanted: &[Wanted],
        starts: &Starts,
    ) -> Result<Allowed, (Refusal, bool)> {
        let key: Key = (wanted.to_vec(), starts.words());
        let say = |what: Say, name: &str| match what {
            Say::Ask => {
                let session = &asked.session;
                let place = (&*session.project_name, &*session.folder);
                let own = (&*session.id, name);
                let question = question::for_a_server(server, wanted.to_vec(), starts, own, place);
                self.window.ask(Question { number: asked.number, ..question });
            }
            // The client has gone on without it, and nobody else would tell him.
            Say::Gone(why) if !matches!(why, Some(How::SessionOver | How::WindowClosed)) => {
                self.window.tell(News::QuestionGone {
                    number: asked.number,
                    session: asked.session.id.clone(),
                    words: question::server_not_started(server, name),
                });
            }
            what => self.say_after(asked, what, name),
        };
        self.put_to_him(asked, key, &|held| held.has_key(number, entry), &|_| false, &say)
    }

    /// Whether this run was started with it.
    fn is_mark(&self, run: &str, mark: &str) -> bool {
        self.lock()
            .sessions
            .get(run)
            .is_some_and(|held| held.session.marks.iter().any(|own| own == mark))
    }

    pub(super) fn serve_server(
        &self,
        asked: &Asked,
        number: i64,
        mark: Option<&str>,
    ) -> Result<Vec<u8>, Refusal> {
        let session = &asked.session;
        if !session.servers.contains(&number) {
            return Err(Refusal::NoServer);
        }
        // Another entry of the project could name our program too, and let its tools run without a question.
        if session.codex && !mark.is_some_and(|mark| self.is_mark(&asked.word, mark)) {
            return Err(Refusal::NoServer);
        }
        // The client asks him for each tool. A command of the session that speaks with the server by itself
        // would be asked for nothing.
        let is_ours = self.client.as_ref().is_some_and(|client| client.is(&asked.asker));
        if !asked.direct || !is_ours {
            return Err(Refusal::NotTheClient);
        }
        let (server, mark) =
            (self.setup.servers)(number).ok().flatten().ok_or(Refusal::NoServer)?;
        let project = &asked.session.project;
        // The client itself goes to an address without a key.
        if !server.is_carried() {
            return Err(Refusal::NoServer);
        }
        if !server.is_for(project, asked.session.codex) {
            return Err(Refusal::NoServer);
        }

        let given = self.given();
        let (path, endings) = (of(&given, "PATH"), of(&given, "PATHEXT"));
        let (path, endings) = (path.to_string_lossy(), endings.to_string_lossy());
        let folder = Path::new(&project.folder);
        // Only one that starts there may have names that count from there.
        let counts_from = if server.in_project { folder } else { Path::new(mcp::NOWHERE) };
        let changed = || Refusal::ServerChanged(server.name.clone());
        let command = match &server.way {
            McpWay::Program(words) => {
                let read = Command::read(words, counts_from, &path, &endings, &self.sums);
                Some(read.map_err(|_| changed())?)
            }
            McpWay::Address(_) => None,
        };
        let starts = Starts::of(&server, command.as_ref());
        let places = McpPlaces { path: &path, endings: &endings, projects: &[] };
        let is_seen = || server.seen(number, Some(&mark), folder, places) == McpSeen::Yes;

        let mut wanted = vec![];
        let mut of_key = None;
        if let Some(key) = &server.key {
            let entry = self.key_entry(project, key.secret)?;
            if command.is_some() {
                command::variable(&key.into, &given)?;
            }
            wanted.push(Wanted {
                number: entry.number,
                name: entry.name.clone(),
                variable: key.into.clone(),
            });
            of_key = Some(entry);
        }
        // Until the value is here nobody can tell whether it stands in the command.
        let cleaned: OnceCell<Vec<String>> = OnceCell::new();
        let unseen = || starts.begins().into_iter().chain(["…".into()]).collect();
        let line = |what| Written {
            at: now_ms(),
            number: asked.number,
            session: asked.session.id.clone(),
            session_name: self.name(asked),
            project: project.number,
            project_name: asked.session.project_name.clone(),
            secrets: wanted.clone(),
            command: cleaned.get().cloned().unwrap_or_else(unseen),
            what,
        };
        let mut allowed = Allowed::Server;
        let mut values = vec![];
        if let Some(key) = &server.key {
            let entry = self.key_entry(project, key.secret)?;
            let (is_here, said_no) = {
                let state = self.lock();
                let held = state.sessions.get(&asked.word).ok_or(Refusal::Over)?;
                (held.has_key(number, &entry), held.no_key.contains(&number))
            };
            if said_no {
                return Err(Refusal::SaidNo);
            }
            let asks = entry.ask && !is_here;
            let mut value =
                if asks { Err(Refusal::Locked) } else { self.key(asked, number, &entry) };
            // He opens „Тайни“ with his answer.
            if matches!(value, Err(Refusal::Locked)) {
                if !is_seen() {
                    return Err(changed());
                }
                let said =
                    self.may_have_its_key(asked, number, &server.name, &entry, &wanted, &starts);
                allowed = said.map_err(|(why, was_asked)| {
                    let what = match why {
                        Refusal::SaidNo => What::SaidNo,
                        Refusal::NobodyAnswered => What::NobodyAnswered,
                        _ => What::NotStarted(why.why_not_started(asked.halt.why.get().copied())),
                    };
                    if was_asked {
                        let _ = self.record.write(&line(what));
                    }
                    why
                })?;
                // Much may have changed while he was reading.
                if self.key_entry(project, key.secret)? != entry {
                    return Err(changed());
                }
                value = self.key(asked, number, &entry);
            }
            let mut value = value?;
            if command.is_none() {
                // One that was pasted can end with a new line.
                value = Hidden::new(value.expose().trim().into());
            }
            if command.is_none() && !web::fits(value.expose()) {
                return Err(Refusal::NoHeader(entry.name.clone()));
            }
            self.keep_key(asked, number, &entry, &value);
            values.push(value);
        }

        // Held first and looked at then, so that nobody writes in them between the look and the start.
        let held = command.as_ref().map(|command| command.hold_some(|file| !mcp::is_data(file)));
        let held = held.transpose()?.unwrap_or_default();
        let kept = (server.clone(), mark.clone());
        if !is_seen() || self.is_other(number, &kept, of_key.as_ref()).is_some() {
            return Err(changed());
        }
        // Held until the server has ended.
        let room = if server.in_project || command.is_none() {
            None
        } else {
            let room = Room::at(&self.setup.folder);
            Some(room.map_err(|e| Refusal::NotStarted(e.raw_os_error().unwrap_or_default()))?)
        };
        let starts_in = room.as_ref().map_or(folder, |room| &room.path);
        // In the place of a key in a message stands its name, written so that the message stays whole.
        let quoted = |name: &str| {
            let text = Value::from(name).to_string();
            text[1..text.len() - 1].to_owned()
        };
        let names: Vec<String> = wanted.iter().map(|one| quoted(&one.name)).collect();
        let forms = Arc::new(Forms::of(names.iter().map(String::as_str).zip(&values)));
        let _ = cleaned.set(starts.words().iter().map(|word| forms.clean(word)).collect());
        // As for a command: what gets no key is not in the list of the uses.
        let has_key = !wanted.is_empty();
        if has_key {
            let started = line(What::Started(allowed));
            self.record.write(&started).map_err(|_| Refusal::NotRecorded)?;
        }
        let not_started = |why: Refusal| {
            if has_key {
                let gone = asked.halt.why.get().copied();
                let _ = self.record.write(&line(What::NotStarted(why.why_not_started(gone))));
            }
            why
        };
        let own = self.is_own(asked);
        if self.gone(asked).is_some() || !own {
            return Err(not_started(if own { Refusal::Over } else { Refusal::NotASession }));
        }
        let begun = Instant::now();
        let job = Arc::new(Job::new().map_err(|_| not_started(Refusal::Over))?);
        // Counted and known in one step, before the start: two at once would both see room.
        let serves = Serves {
            about: RunningServer {
                number: asked.number,
                server: number,
                name: server.name.clone(),
                session: asked.session.id.clone(),
                session_name: asked.session.name.clone(),
                since: now_ms(),
            },
            job: job.clone(),
            kept: kept.clone(),
            key: of_key.clone(),
        };
        self.enter(asked, serves).map_err(not_started)?;
        // From here on a change ends it. One from before that is seen here.
        if self.is_other(number, &kept, of_key.as_ref()).is_some() {
            return Err(not_started(changed()));
        }
        let how = match (&server.way, &command, &server.key, values.first()) {
            (_, Some(command), ..) => {
                let started =
                    self.launch_in(&job, command, starts_in, &given, &wanted, &values, true);
                drop(values);
                let started = started.map_err(|e| {
                    not_started(Refusal::NotStarted(e.raw_os_error().unwrap_or_default()))
                })?;
                self.speak(asked, started, &forms, held)
            }
            (McpWay::Address(address), None, Some(key), Some(value)) => {
                let to = Goal { server: &server, listener: mcp::listener_in(&mark), address, key };
                self.speak_over_the_web(asked, to, value, &forms)
            }
            _ => return Err(not_started(Refusal::NoServer)),
        };
        if has_key {
            let what = What::Ended { how, seconds: begun.elapsed().as_secs() };
            let _ = self.record.write(&Written { command: Vec::new(), ..line(what) });
        }
        match how {
            How::Exit(code) => Ok(part(Kind::Exit, &code.to_le_bytes())),
            How::StoppedByUser => Err(Refusal::StoppedByUser),
            How::ServerChanged => Err(Refusal::ServerStopped),
            _ => Err(Refusal::Over),
        }
    }

    fn enter(&self, asked: &Asked, serves: Serves) -> Result<(), Refusal> {
        let mut state = self.lock();
        let number = serves.about.server;
        let run = || state.requests.values().filter_map(|r| Some((r, r.serves.as_ref()?)));
        let alike = run().filter(|(r, one)| r.word == asked.word && one.about.server == number);
        if run().count() >= MOST || alike.count() >= MOST_ALIKE {
            return Err(Refusal::TooManyServers);
        }
        let pending = state.requests.get_mut(&asked.number).ok_or(Refusal::Over)?;
        pending.serves = Some(serves);
        Ok(())
    }

    /// Carries both ways until the server, the client, the session or the window ends.
    fn speak(&self, asked: &Asked, started: Started, forms: &Arc<Forms>, held: Vec<File>) -> How {
        let Started { job, process, output, errors, input } = started;
        let (Ok(drained), Some(input)) = (Event::new(), input) else {
            job.end();
            return How::Exit(1);
        };
        // Whether the client says no more. A server ends by itself then, as the protocol has it.
        let silent = AtomicBool::new(false);
        // Once it answers it has read its files, and he may write in them again.
        let held = Mutex::new(Some(held));
        thread::scope(|threads| {
            let one = |from: Pipe, kind: Kind| {
                let (drained, held) = (&drained, &held);
                move || {
                    let mut cleaner = Cleaner::new(forms.clone());
                    let (mut buffer, mut out) = (vec![0; LONGEST_PIECE], Vec::new());
                    while let Ok(Some(read)) = from.read(&mut buffer, None, drained) {
                        if read == 0 {
                            break;
                        }
                        // Each message is one line, and the client waits for all of it.
                        for line in buffer[..read].split_inclusive(|byte| *byte == b'\n') {
                            cleaner.put(line, &mut out);
                            if line.ends_with(b"\n") {
                                cleaner.end_of_message(&mut out);
                            }
                        }
                        wipe(&mut buffer[..read]);
                        if kind == Kind::Output {
                            held.lock().unwrap_or_else(PoisonError::into_inner).take();
                        }
                        if !out.is_empty() && !self.give(asked, kind, &out) {
                            return;
                        }
                        out.clear();
                    }
                    cleaner.finish(&mut out);
                    if !out.is_empty() {
                        self.give(asked, kind, &out);
                    }
                }
            };
            let readers = [
                threads.spawn(one(output, Kind::Output)),
                threads.spawn(one(errors, Kind::Errors)),
            ];
            let (silent, drained) = (&silent, &drained);
            threads.spawn(move || {
                while let Some(piece) = self.piece(asked, drained) {
                    if piece.is_empty() || !matches!(input.write(&piece, drained), Ok(true)) {
                        break;
                    }
                }
                drop(input);
                silent.store(true, Ordering::Release);
            });

            let mut last = None;
            let how = loop {
                if process.ends_within(TICK) {
                    break How::Exit(process.code());
                }
                if let Some(why) = self.gone(asked) {
                    break why;
                }
                if silent.load(Ordering::Acquire) {
                    let until = *last.get_or_insert_with(|| Instant::now() + TO_END);
                    if Instant::now() >= until {
                        break How::AskerGone;
                    }
                }
            };
            let read = || readers.iter().all(|r| r.is_finished());
            let until = Instant::now() + LAST_OUTPUT;
            while !read() && self.gone(asked).is_none() && Instant::now() < until {
                thread::sleep(Duration::from_millis(5));
            }
            // Nothing that holds the key stays.
            job.end();
            drained.set();
            while !read() {
                let _ = self.gone(asked);
                thread::sleep(Duration::from_millis(5));
            }
            match (how, asked.halt.why.get()) {
                (How::Exit(_), Some(why)) => *why,
                (how, _) => how,
            }
        })
    }

    /// The next piece from the client. Empty: it says no more. `None`: it is gone, or `stop` was set.
    pub(super) fn piece(&self, asked: &Asked, stop: &Event) -> Option<Vec<u8>> {
        let read = |bytes: &mut [u8]| {
            let mut done = 0;
            while done < bytes.len() {
                match asked.pipe.read(&mut bytes[done..], None, stop) {
                    Ok(Some(n)) if n > 0 => done += n,
                    _ => return None,
                }
            }
            Some(())
        };
        let mut length = [0; 4];
        read(&mut length)?;
        let length = Some(u32::from_le_bytes(length) as usize).filter(|n| *n <= LONGEST_PIECE)?;
        let mut bytes = vec![0; length];
        read(&mut bytes)?;
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::McpKey;

    #[test]
    fn a_client_gets_no_command_and_no_key() {
        let server = |short: &str, way, key: bool| McpServer {
            name: short.into(),
            short: short.into(),
            way,
            projects: None,
            claude: true,
            codex: false,
            key: key.then(|| McpKey { secret: 7, into: "SHOP_KEY".into(), bearer: false }),
            in_project: false,
        };
        let program = |key| server("stock", McpWay::Program(vec!["node".into(), "s".into()]), key);
        let address = |short, key| server(short, McpWay::Address("https://a.b/mcp".into()), key);
        let given = [(3, &program(true)), (4, &address("site", false)), (5, &address("own", true))];
        let text = ForClaude::text(Path::new(r"C:\Мои\tools\desk-mcp.exe"), &given);
        let all: Value = serde_json::from_str(&text).unwrap();
        let wanted = json!({"mcpServers": {
            "desk-stock": {"type": "stdio", "command": r"C:\Мои\tools\desk-mcp.exe", "args": ["3"]},
            "desk-site": {"type": "http", "url": "https://a.b/mcp"},
            "desk-own": {"type": "stdio", "command": r"C:\Мои\tools\desk-mcp.exe", "args": ["5"]},
        }});
        assert_eq!(all, wanted);
        assert!(!text.contains("SHOP_KEY") && !text.contains("node"));

        let mark = StartMark { name: "0a1b2c3d".into(), word: "0a1b2c3dffff".into() };
        let settings = ForCodex::settings(Path::new(r"C:\Мои\tools\desk-mcp.exe"), &given, &mark);
        let carried = |name: &str, number: &str| {
            let name = format!("{name}-0a1b2c3d");
            vec![
                format!(r#"mcp_servers.{name}.command="C:\\Мои\\tools\\desk-mcp.exe""#),
                format!(r#"mcp_servers.{name}.args=["{number}","0a1b2c3dffff"]"#),
                format!(r#"mcp_servers.{name}.env_vars=["PROJECT_DESK_SESSION"]"#),
                format!("mcp_servers.{name}.startup_timeout_sec=630"),
                format!(r#"mcp_servers.{name}.default_tools_approval_mode="prompt""#),
            ]
        };
        let site = vec![
            r#"mcp_servers.desk-site-0a1b2c3d.url="https://a.b/mcp""#.to_owned(),
            r#"mcp_servers.desk-site-0a1b2c3d.default_tools_approval_mode="prompt""#.to_owned(),
        ];
        assert_eq!(settings, [carried("desk-stock", "3"), site, carried("desk-own", "5")].concat());
    }
}
