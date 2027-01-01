//! One message that was written while the program worked and waits for the end of that turn. It
//! goes by itself in one case only: the turn ended well, and nothing in it still waits for the
//! person. After every other end it stays, says why, and only a press of the person moves it.
//! Nothing here sends: the maker of the conversation does, and tells what became of it.
//!
//! What is seen on the queue is not lost by a sudden end. So the page is told of a message after it
//! is on the disk, and it leaves the disk after what became of it is there: for a moment it is in
//! two places, and never in none.

use crate::deeds::{Mark, Outcome};
use crate::view::{LastTurn, Line, Picture, Spot};
use desk_words::text;
use serde::{Deserialize, Serialize};

/// What the person wrote, whole.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Message {
    pub line: Line,
    pub pictures: Vec<Picture>,
    /// It goes with the message into the conversation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<Mark>,
}

/// Why a message was not sent and waits for a press.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum Held {
    /// The turn was stopped, or the person has pressed the stop.
    Stopped,
    Failed,
    /// The program ended in the middle of the turn.
    Lost,
    /// The turn is over, and something in it still waits for the person.
    Asks,
    /// Project Desk was closed before the end of the turn.
    Closed,
    /// Another conversation stands in this place now.
    Left,
    /// Project Desk was closed while it was being sent, or was on its way to the line for writing:
    /// it may have been received.
    Unsure,
    /// It could not be sent, in words for the person.
    Refused {
        why: String,
    },
}

/// The message as the page shows it, and as it is on the disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Queued {
    pub text: String,
    pub skills: Vec<String>,
    pub files: Vec<Spot>,
    /// Their names.
    pub pictures: Vec<String>,
    /// The pictures themselves are gone: they are not written on the disk.
    pub lost: bool,
    /// It is being sent.
    pub goes: bool,
    /// Nothing while it waits for the end of the turn.
    pub held: Option<Held>,
    /// See [`Message::mark`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<Mark>,
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    Waits,
    Goes,
    Held(Held),
    /// The page has it, for a press of the person, and has not said yet where it stands now.
    Given,
}

#[derive(Debug)]
struct One {
    message: Message,
    names: Vec<String>,
    state: State,
    /// It is not on the disk yet, and the page is not told of it.
    unwritten: bool,
}

#[derive(Debug, Default)]
pub struct Queue {
    one: Option<One>,
    /// Of the last message that was put here.
    number: u64,
}

fn goes() -> &'static str {
    text("Съобщението вече тръгна.", "The message is already on its way.")
}

impl Queue {
    /// Takes a message for the end of the turn that goes on. The maker looks first that one does.
    pub fn put(&mut self, message: Message) -> Result<(), &'static str> {
        // One that was given is no longer here for the person. When its page has gone without a
        // word, nobody else will say so.
        if self.one.is_some() && !self.is_given() {
            return Err(text(
                "На опашката вече чака съобщение.",
                "A message is already waiting in the queue.",
            ));
        }
        if message.line.text.trim().is_empty() && message.pictures.is_empty() {
            return Err(text("Няма какво да се изпрати.", "There is nothing to send."));
        }
        let names = message.pictures.iter().map(|p| p.name.clone()).collect();
        self.one = Some(One { message, names, state: State::Waits, unwritten: true });
        self.number += 1;
        Ok(())
    }

    /// The turn is over. Gives the message when it goes now, and never a second time: then the
    /// maker says [`Queue::sent`] or [`Queue::back`]. `asks`: something still waits for the person.
    pub fn over(&mut self, how: LastTurn, asks: bool) -> Option<Message> {
        let one = self.one.as_mut().filter(|one| one.state == State::Waits)?;
        one.state = match how {
            LastTurn::Done if !asks => State::Goes,
            LastTurn::Done => State::Held(Held::Asks),
            LastTurn::Interrupted => State::Held(Held::Stopped),
            LastTurn::Failed => State::Held(Held::Failed),
            LastTurn::Lost => State::Held(Held::Lost),
        };
        (one.state == State::Goes).then(|| one.message.clone())
    }

    /// It does not go by itself any more. The first reason stays, but for another conversation.
    pub fn hold(&mut self, why: Held) {
        let Some(one) = &mut self.one else { return };
        let stays = matches!(one.state, State::Held(_)) && why == Held::Left;
        if one.state == State::Waits || stays {
            one.state = State::Held(why);
        }
    }

    /// The person takes it off, to change it, to send it or to leave it. Nothing of it is here
    /// then: with [`Queue::give`] a sudden end does not lose it.
    pub fn take(&mut self) -> Result<Message, &'static str> {
        let message = self.give()?;
        self.one = None;
        Ok(message)
    }

    /// The same, and it stays on the disk, as one that is on its way, until [`Queue::left`].
    pub fn give(&mut self) -> Result<Message, &'static str> {
        match &mut self.one {
            Some(one) if one.state == State::Goes => Err(goes()),
            Some(one) if one.state != State::Given => {
                one.state = State::Given;
                Ok(one.message.clone())
            }
            _ => Err(text("На опашката няма съобщение.", "There is no message in the queue.")),
        }
    }

    pub fn is_given(&self) -> bool {
        self.one.as_ref().is_some_and(|one| one.state == State::Given)
    }

    /// What was given stands somewhere else now, also on the disk, or the person wants none of it.
    pub fn left(&mut self) {
        self.one.take_if(|one| one.state == State::Given);
    }

    /// It has left: what became of it is in the conversation.
    pub fn sent(&mut self) {
        self.one.take_if(|one| one.state == State::Goes);
    }

    /// It could not be sent, and nothing of it was.
    pub fn back(&mut self, why: String) {
        if let Some(one) = self.one.as_mut().filter(|one| one.state == State::Goes) {
            one.state = State::Held(Held::Refused { why });
        }
    }

    /// What was kept before the closing. It never goes by itself.
    pub fn restore(&mut self, kept: Option<Queued>) {
        self.one = kept.map(|kept| One {
            unwritten: false,
            state: State::Held(match kept.held {
                Some(why) => why,
                None if kept.goes => Held::Unsure,
                None => Held::Closed,
            }),
            names: kept.pictures,
            message: Message {
                line: Line { text: kept.text, skills: kept.skills, files: kept.files },
                pictures: vec![],
                mark: kept.mark,
            },
        });
    }

    /// How the message with this name stands, while it is here. One that the person has taken off is
    /// not.
    pub fn outcome(&self, name: &str) -> Option<Outcome> {
        let one = self.one.as_ref().filter(|one| one.state != State::Given)?;
        let mark = one.message.mark.as_ref().filter(|mark| mark.name == name);
        mark.map(|_| Outcome::queued(matches!(one.state, State::Held(_))))
    }

    /// As the page is told of it: not before it is on the disk, and no more when it was given.
    pub fn seen(&self) -> Option<Queued> {
        let there = self.one.as_ref().is_some_and(|one| !one.unwritten) && !self.is_given();
        self.shown().filter(|_| there)
    }

    /// Of the message that is here, for [`Queue::written`]. It is taken together with what is
    /// written.
    pub fn number(&self) -> u64 {
        self.number
    }

    /// The message with this number is on the disk, or the disk does not take it: now the page may
    /// be told. Gives whether that is news.
    pub fn written(&mut self, number: u64) -> bool {
        let new = |one: &&mut One| one.unwritten && number == self.number;
        self.one.as_mut().filter(new).is_some_and(|one| std::mem::take(&mut one.unwritten))
    }

    /// As it is on the disk.
    pub fn shown(&self) -> Option<Queued> {
        self.one.as_ref().map(|one| Queued {
            text: one.message.line.text.clone(),
            skills: one.message.line.skills.clone(),
            files: one.message.line.files.clone(),
            pictures: one.names.clone(),
            lost: one.names.len() > one.message.pictures.len(),
            goes: matches!(one.state, State::Goes | State::Given),
            held: match &one.state {
                State::Held(why) => Some(why.clone()),
                State::Waits | State::Goes | State::Given => None,
            },
            mark: one.message.mark.clone(),
        })
    }
}
