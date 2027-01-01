//! What the window does around every start of a program in one of its places: a terminal, a login,
//! a conversation with Codex and one with Claude Code. The three panels call the same function, just
//! before the start and just after it, and drop what it gave when the program has ended.

use crate::Desk;
use desk_terminal::After;
use std::ffi::OsString;
use std::sync::Arc;

type Variables = Vec<(OsString, OsString)>;

/// `place` is the name that `terminals::wanted` reads. The variables may be changed, the arguments
/// of the start may not.
pub fn around(
    desk: &Arc<Desk>,
) -> impl Fn(&str, &[OsString], &mut Variables) -> After + Send + Sync + 'static {
    let desk = Arc::clone(desk);
    move |place, given, variables| {
        // From before the start. When nothing starts, it is dropped with what is given here.
        let runs = desk.quiet.runs(place);
        let uses = desk.secret_uses.before(&desk, place, given, variables);
        // Last: no one after it sees the key.
        desk.other_models.put_key(&desk, place, variables);
        // Dropped in this order: what the session runs with a secret writes into its project too.
        let loads = desk.loads.clone();
        let place = place.to_owned();
        Box::new(move |first, holds, load| {
            let counted = loads.begins(place, first, load);
            Box::new((uses.and_then(|u| u.begins(first, holds)), runs, counted))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parcels::tests::place;

    #[test]
    fn a_place_runs_from_before_its_start_until_its_program_has_ended() {
        let p = place();
        let desk = &p.here.0;
        let around = around(desk);
        let running = || desk.quiet.running();
        let mut variables = vec![("A".into(), "1".into())];
        let after = around("session-7", &[], &mut variables);
        assert_eq!(running(), ["session-7"]);
        let guard = after(17, Box::new(|_| false), Box::new(|| None));
        assert_eq!(running(), ["session-7"]);
        drop(guard);
        assert!(running().is_empty());
        assert_eq!(variables, [("A".into(), "1".into())]);

        drop(around("terminal-1-1", &[], &mut variables));
        assert!(running().is_empty(), "it did not start");
    }
}
