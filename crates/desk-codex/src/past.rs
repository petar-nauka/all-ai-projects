//! The conversations that Codex holds in its folder: a list of them, and one to be read. Both
//! only read what is on the disk; no model is asked and nothing is changed.

use serde_json::Value;
use std::path::PathBuf;

/// So many come with one page. Codex gives no more than 100.
pub const PAST_PAGE: usize = 50;

/// One conversation as the list of Codex has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Past {
    pub id: String,
    /// The folder that it was held in, as Codex wrote it down.
    pub folder: PathBuf,
    /// The name that somebody gave it.
    pub name: Option<String>,
    /// Usually the first message of the person, whole. It can be empty.
    pub first_words: String,
    /// When something last happened in it, in seconds since 1970.
    pub at: i64,
    pub model: Option<String>,
    pub origin: Origin,
    /// It began as a copy of another one.
    pub copy: bool,
}

/// Where a conversation was begun.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// Codex in a terminal.
    Terminal,
    /// A program that speaks with the app server without saying what it is. Codex 0.180.0 writes
    /// this one down for its extension for VS Code and for this library alike.
    Program,
    /// `codex exec`, without a person.
    Exec,
    /// By Codex itself, with its word for it: `review`, `compact`, `thread_spawn` and others.
    Itself(String),
    /// Another word of Codex.
    Other(String),
}

impl Origin {
    fn read(source: &Value) -> Option<Self> {
        if let Some(word) = source.as_str() {
            return Some(match word {
                "cli" => Self::Terminal,
                "vscode" | "appServer" => Self::Program,
                "exec" => Self::Exec,
                other => Self::Other(other.into()),
            });
        }
        if let Some(custom) = source["custom"].as_str() {
            return Some(Self::Other(custom.into()));
        }
        let of = source.get("subAgent")?;
        let word = match of {
            Value::String(word) => word,
            of => of.as_object()?.keys().next()?,
        };
        Some(Self::Itself(word.clone()))
    }
}

/// One part of the list, the newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastPage {
    pub all: Vec<Past>,
    /// So many more were in it that the library could not read.
    pub unread: usize,
    /// Gives the next part; nothing when this was the last.
    pub next: Option<String>,
}

/// One conversation with all its turns, read and not opened.
#[derive(Debug, Clone, PartialEq)]
pub struct PastTalk {
    pub of: Past,
    pub effort: Option<String>,
    /// As in [`Conversation::history`](crate::Conversation::history).
    pub history: Vec<Value>,
}

impl Past {
    pub(crate) fn read(thread: &Value) -> Option<Self> {
        let text = |name: &str| thread[name].as_str().map(String::from);
        Some(Self {
            id: text("id")?,
            folder: text("cwd")?.into(),
            name: text("name").filter(|name| !name.trim().is_empty()),
            first_words: text("preview")?,
            at: thread["recencyAt"].as_i64().or_else(|| thread["updatedAt"].as_i64())?,
            model: text("model"),
            origin: Origin::read(&thread["source"])?,
            copy: thread["forkedFromId"].is_string(),
        })
    }
}

impl PastPage {
    pub(crate) fn read(answer: &Value) -> Option<Self> {
        let given = answer["data"].as_array()?;
        let all: Vec<_> = given.iter().filter_map(Past::read).collect();
        let next = answer["nextCursor"].as_str().map(Into::into);
        Some(Self { unread: given.len() - all.len(), all, next })
    }
}

impl PastTalk {
    pub(crate) fn read(answer: &Value) -> Option<Self> {
        let thread = &answer["thread"];
        Some(Self {
            of: Past::read(thread)?,
            effort: thread["reasoningEffort"].as_str().map(Into::into),
            history: thread["turns"].as_array()?.clone(),
        })
    }
}
