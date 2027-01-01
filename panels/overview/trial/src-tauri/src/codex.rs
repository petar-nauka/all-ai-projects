//! From what the Codex panel tells to what the overview hears. The real window needs exactly
//! this, once: the two panels do not know of each other.

use desk_conversation as panel;
use desk_overview_bridge::{Conversation, LastTurn, Server, Turn};

pub fn conversation(now: &panel::Standing) -> Conversation {
    Conversation {
        server: match now.server {
            panel::Server::Starting => Server::Starting,
            panel::Server::Alive => Server::Alive,
            panel::Server::Failed => Server::Failed,
            panel::Server::Ended { asked, .. } => Server::Ended { asked },
        },
        turn: now.turn.map(|turn| match turn {
            panel::Turn::Asked => Turn::Asked,
            panel::Turn::Works => Turn::Works,
            panel::Turn::Stops => Turn::Stops,
        }),
        waiting: now.waiting,
        last: now.last.map(|last| match last {
            panel::LastTurn::Done => LastTurn::Done,
            panel::LastTurn::Interrupted => LastTurn::Interrupted,
            panel::LastTurn::Failed => LastTurn::Failed,
            panel::LastTurn::Lost => LastTurn::Lost,
        }),
        why: None,
    }
}
