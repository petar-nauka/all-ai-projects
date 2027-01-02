//! A permission answered from „Общ преглед“. The row shows the request whole, and the press brings back what
//! was shown: the bridge of the conversation answers only when exactly that still waits. A request that the
//! row cannot say whole opens the conversation, where the card has all of it.

use crate::Desk;
use crate::terminals::{Wanted, wanted};
use desk_conversation::Glance;
use desk_words::text;
use serde::Serialize;
use tauri::{AppHandle, WebviewWindow};

/// What a row carries. `who` is the name of the program, for the words of the card.
#[derive(Serialize)]
struct OnRow<'a> {
    who: &'a str,
    may: bool,
    seen: &'a Glance,
}

/// Gives the row of the session what waits in this conversation, or takes it away.
pub fn show(desk: &Desk, place: &str, who: &str, glance: Option<&Glance>) {
    let Some(Wanted::Session(session)) = wanted(place) else {
        return;
    };
    let on_row = |seen: &Glance| {
        let may = seen.may();
        serde_json::to_value(OnRow { who, may, seen }).ok()
    };
    desk.picture.to_answer(session, glance.and_then(on_row));
}

/// „Веднъж“ or „Откажи“ on a row. The conversation is the one in which it was read: no two since the start of
/// the program have the same number, whichever program they are with.
#[tauri::command(async)]
pub fn answer_here(
    app: AppHandle,
    window: WebviewWindow,
    session: i64,
    seen: Glance,
    allows: bool,
) -> Result<(), String> {
    let (window, place) = (window.label(), format!("session-{session}"));
    let is_there = |now: Option<Glance>| now.is_some_and(|now| now.talk == seen.talk);
    if is_there(desk_claude_talk::glance(&app, window, &place)) {
        desk_claude_talk::decide_seen(&app, window, &place, &seen, allows)
    } else if is_there(desk_conversation::glance(&app, window, &place)) {
        desk_conversation::decide_seen(&app, window, &place, &seen, allows)
    } else if is_there(desk_opencode_talk::glance(&app, window, &place)) {
        desk_opencode_talk::decide_seen(&app, window, &place, &seen, allows)
    } else {
        Err(text(
            "Тук вече нищо не чака отговор.",
            "Nothing is waiting for an answer here any more.",
        )
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// `OnRow` in `src/lib/answerHere.ts` is written by hand.
    #[test]
    fn the_page_gets_the_request_in_the_form_it_knows() {
        let seen = json!({ "talk": 3, "number": 1, "kind": "command", "command": "dir", "files": [], "others": 0,
            "folder": null, "reason": null, "helper": false, "behind": 0, "ends": false, "why": null });
        let glance: Glance = serde_json::from_value(seen.clone()).unwrap();
        let row = OnRow {
            who: "Codex",
            may: glance.may(),
            seen: &glance,
        };
        let page = json!({ "who": "Codex", "may": true, "seen": seen });
        assert_eq!(serde_json::to_value(row).unwrap(), page);
        for name in page["seen"].as_object().unwrap().keys() {
            assert!(
                include_str!("../../src/lib/answerHere.ts").contains(&format!("  {name}: ")),
                "{name}"
            );
        }
    }
}
