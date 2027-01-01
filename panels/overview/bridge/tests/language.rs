//! Another language in the middle of the work. Alone in its file: the language is one for the whole process.

mod common;

use common::*;
use desk_claude_state::For;
use desk_words::Language;

#[test]
fn the_pages_get_everything_again_in_the_language_of_now() {
    let room = Room::new();
    room.claude(1, Claude::Works);
    room.claude(3, waits(For::Answer));
    room.settled();
    let said = || {
        room.page.see(|p| {
            let groups: Vec<_> = p.groups.iter().map(|g| g.words).collect();
            let row = &p.rows["s3"];
            let words = [p.words(1), &row.words, row.short, &p.projects[&1].words];
            (groups, words.map(str::to_owned))
        })
    };
    let bulgarian = (
        vec!["Чакат те", "Грешки", "Готови за преглед", "Работят"],
        ["Работи", "Чака те: отговор", "Въпрос", "работят: 1 · чакат те: 1"].map(str::to_owned),
    );
    assert_eq!(said(), bulgarian);

    desk_words::speak(Language::English);
    room.desk.say_anew();
    room.settled();
    let english = (
        vec!["Need you", "Errors", "Ready for review", "Working"],
        ["Working", "Needs you: an answer", "Question", "working: 1 · need you: 1"]
            .map(str::to_owned),
    );
    assert_eq!(said(), english);
    let shown = room.ended().len();
    assert_eq!(shown, 1, "no notice is told a second time for it");
}
