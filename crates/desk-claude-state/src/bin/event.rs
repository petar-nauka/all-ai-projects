//! Claude Code runs this at an event and gives the event on standard input. It hands over
//! the little that Project Desk needs and ends. It says nothing and always ends with 0, so
//! it decides nothing: a request for permission goes to the person as always.

// No console of its own.
#![windows_subsystem = "windows"]

use desk_claude_state::{condense, end_in_time, hand_over};

fn main() {
    end_in_time(|| {
        let mut arguments = std::env::args().skip(1);
        let (pipe, ticket) = (arguments.next()?, arguments.next()?);
        let event = std::io::BufReader::new(std::io::stdin().lock());
        hand_over(&pipe, &condense(event, &ticket)?)
    })
}
