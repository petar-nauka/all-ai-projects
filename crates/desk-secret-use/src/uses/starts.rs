//! He presses „Пусни“: the keys of the servers for which he has to say something are asked for now, while he is
//! there, and the session starts after his answer. Later the client would wait for him only for a while.
use super::*;
use crate::mcp::{McpServer, McpWay};
use crate::question::Starts;

/// The session that he wants to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Starting {
    /// As `Session::id`, and so on.
    pub id: String,
    pub name: String,
    pub project: Project,
    pub project_name: String,
    pub codex: bool,
}

/// What he said of the key of one server, for the run of the session that starts now.
pub struct KeySaid {
    pub(super) server: i64,
    pub(super) of: Entry,
    /// `None`: he said no.
    pub(super) value: Option<Guarded>,
}

/// The questions before one start. When it is let go, they are over.
pub struct BeforeStart {
    inner: Arc<Inner>,
    number: u64,
    halt: Arc<Halt>,
    start: Starting,
    servers: Vec<i64>,
}

impl Uses {
    /// Whether he would be asked for the key of one of these servers if it started now.
    pub fn asks_for_a_server(
        &self,
        project: &Project,
        codex: bool,
        servers: &[i64],
        said: &[KeySaid],
    ) -> bool {
        let known = |number: &i64| said.iter().any(|one| one.server == *number);
        let mut open = servers.iter().filter(|number| !known(number));
        open.any(|number| self.inner.to_ask(project, codex, *number).is_some())
    }

    /// `servers`: those with which it starts. From here on `stop_asking` ends it.
    pub fn before_start(&self, start: Starting, servers: Vec<i64>) -> io::Result<BeforeStart> {
        let halt = Arc::new(Halt { event: Event::new()?, why: OnceLock::new() });
        let mut state = self.inner.lock();
        if state.over {
            return Err(io::Error::other("the window closes"));
        }
        state.next += 1;
        let number = state.next;
        let pending = Pending {
            word: of_start(&start.id),
            name: None,
            halt: halt.clone(),
            running: None,
            job: None,
            helping: None,
            serves: None,
        };
        state.requests.insert(number, pending);
        // The end of the window waits for it, as for a request of a session.
        state.busy += 1;
        drop(state);
        Ok(BeforeStart { inner: self.inner.clone(), number, halt, start, servers })
    }

    /// The start does not come any more: he has pressed so, or `left`, he has gone from where it was to be.
    /// False when nothing was asked.
    pub fn stop_asking(&self, session: &str, left: bool) -> bool {
        let why = if left { How::AskerGone } else { How::StoppedByUser };
        let state = self.inner.lock();
        let own = state.requests.values().filter(|r| r.word == of_start(session));
        let any = own.map(|r| r.halt.set(why)).count() > 0;
        self.inner.changed.notify_all();
        any
    }
}

/// In the place of the word of a session. No word has a space in it.
fn of_start(session: &str) -> String {
    format!("before {session}")
}

impl Inner {
    /// The server and its key, when he has to say something before it can have it.
    fn to_ask(&self, project: &Project, codex: bool, number: i64) -> Option<(McpServer, Entry)> {
        let (server, _) = (self.setup.servers)(number).ok()??;
        let key = server.key.as_ref()?;
        let of = self.key_entry(project, key.secret).ok()?;
        let asks = of.ask || matches!(self.setup.store.state(), Ok(Lock::Locked));
        (asks && server.is_for(project, codex)).then_some((server, of))
    }
}

impl BeforeStart {
    /// Waits for him, so it is called from a thread that may wait for minutes. `None`: he did not answer, or
    /// does not want it any more, and the session is not to start.
    pub fn answers(self) -> Option<Vec<KeySaid>> {
        let (inner, start) = (&*self.inner, &self.start);
        let mut all = Vec::new();
        for number in &self.servers {
            // Asked anew for each: the answer to the one before may have opened „Тайни“.
            let Some((server, of)) = inner.to_ask(&start.project, start.codex, *number) else {
                continue;
            };
            let Some(question) = self.question(&server, &of) else { continue };
            let yes = self.ask(question)? != Answer::No;
            // The server itself is looked at again when it starts, and the key only here.
            let same = || inner.key_entry(&start.project, of.number).is_ok_and(|now| now == of);
            if !yes {
                all.push(KeySaid { server: *number, of, value: None });
            } else if same()
                && let Ok(value) = inner.setup.store.value(of.number)
                && let Ok(value) = Guarded::new(&value)
            {
                all.push(KeySaid { server: *number, of, value: Some(value) });
            }
            // Else it was changed or locked meanwhile: he is asked when the server starts.
        }
        Some(all)
    }

    fn question(&self, server: &McpServer, of: &Entry) -> Option<Question> {
        let given = self.inner.given();
        let (path, endings) = (super::of(&given, "PATH"), super::of(&given, "PATHEXT"));
        let folder = Path::new(&self.start.project.folder);
        let command = match &server.way {
            McpWay::Program(words) => {
                let (path, endings) = (path.to_string_lossy(), endings.to_string_lossy());
                Some(Command::read(words, folder, &path, &endings, &self.inner.sums).ok()?)
            }
            McpWay::Address(_) => None,
        };
        let secrets = vec![Wanted {
            number: of.number,
            name: of.name.clone(),
            variable: server.key.as_ref()?.into.clone(),
        }];
        Some(question::for_a_server(
            &server.name,
            secrets,
            &Starts::of(server, command.as_ref()),
            (&self.start.id, &self.start.name),
            (&self.start.project_name, folder),
        ))
    }

    fn ask(&self, question: Question) -> Option<Answer> {
        let inner = &*self.inner;
        // Each question has a number of its own.
        let number = {
            let mut state = inner.lock();
            state.next += 1;
            let number = state.next;
            state.answers.insert(number, None);
            number
        };
        inner.window.ask(Question { number, ..question });
        let gone = || self.halt.why.get().copied();
        let answer = inner.until_gone(&gone, Some(inner.setup.patience), |state| {
            state.answers.get(&number).copied().flatten()
        });
        // It may have come in the last moment.
        let late = inner.lock().answers.remove(&number).flatten();
        let answer = answer.ok().and_then(|answer| answer.or(late));
        if answer.is_none() {
            // What he has done himself is no news to him.
            let own = matches!(gone(), Some(How::StoppedByUser | How::WindowClosed));
            let words = if own { String::new() } else { question::not_started(&self.start.name) };
            let session = self.start.id.clone();
            inner.window.tell(News::QuestionGone { number, session, words });
        }
        answer
    }
}

impl Drop for BeforeStart {
    fn drop(&mut self) {
        let mut state = self.inner.lock();
        state.requests.remove(&self.number);
        state.busy -= 1;
        self.inner.changed.notify_all();
    }
}
