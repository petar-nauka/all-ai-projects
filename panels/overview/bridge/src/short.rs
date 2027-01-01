//! One short word for a state, for the end of a narrow row. The full words are those of
//! `desk-overview` and stand in the tip of the row.

use desk_overview::{End, For, State, What};
use desk_words::text;

pub fn of_state(state: &State) -> &'static str {
    match state {
        State::NotKnown => text("Не се знае", "Not known"),
        State::NotStarted => text("Не е пускана", "Not started"),
        State::Open => text("Отворена", "Open"),
        State::Works => text("Работи", "Working"),
        State::Waits { what, .. } => match what {
            For::Account { .. } => text("Акаунт", "Account"),
            For::Permission { .. } => text("Разрешение", "Permission"),
            For::Answer | For::Server | For::Task => text("Въпрос", "Question"),
            For::Plan => text("План", "Plan"),
            For::Codex => text("Искане", "Request"),
            For::Something => text("Чака те", "Needs you"),
        },
        State::Over { how, .. } => match how {
            End::Done => text("Готово", "Done"),
            End::Interrupted => text("Спряна", "Stopped"),
            End::Broken => text("Прекъсната", "Interrupted"),
            End::Unsaid => text("Спряла", "Stopped"),
        },
        State::Failed { .. } => text("Грешка", "Error"),
        State::Closed { .. } => text("Приключила", "Ended"),
    }
}

pub fn of_entry(what: &What) -> &'static str {
    match what {
        What::Session { state } => of_state(state),
        What::TaskReview => text("За преглед", "To review"),
        What::TaskFailed => text("Грешка", "Error"),
        What::TaskInterrupted => text("Прекъсната", "Interrupted"),
    }
}
