//! The console itself dies. Alone in its file: it looks for the consoles of this process.

mod common;

use common::{Run, Watched, consoles, end_of};
use desk_pty::State;

#[test]
fn a_session_without_its_console_is_never_called_alive() {
    let mut run = Run::ready(&["deaf"]);
    let program = Watched::new(run.session.process_id());
    // Another one may belong to the test itself; ours is the last to be started.
    let consoles = consoles();
    println!("{:?}", consoles.iter().map(|c| c.id).collect::<Vec<_>>());
    assert!(!consoles.is_empty());
    for console in consoles {
        console.kill();
    }
    let end = run.finish();
    println!("the program without its console: {end:?}");
    assert_ne!(run.session.state(), State::Alive);
    run.session.end().unwrap();
    assert!(matches!(end_of(&run.session, &program), State::Ended(_)));
}
