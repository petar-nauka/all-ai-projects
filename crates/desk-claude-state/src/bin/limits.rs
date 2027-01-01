//! The status line of a session, when the person has let Project Desk have it. Claude Code gives it
//! what a status line may show, on standard input. It hands over how much of the limits is used and
//! nothing else, prints nothing, and ends with 0.
//!
//! It is a console program on purpose: PowerShell does not wait for one of the other kind. The shell
//! that starts it has a console, so no window appears.

use desk_claude_state::{condense_limits, end_in_time, hand_over, pipe_of};

fn main() {
    end_in_time(|| {
        let mut arguments = std::env::args().skip(1);
        let (pipe, ticket) = (pipe_of(&arguments.next()?)?, arguments.next()?);
        let given = std::io::BufReader::new(std::io::stdin().lock());
        hand_over(&pipe, &condense_limits(given, &ticket)?)
    })
}
