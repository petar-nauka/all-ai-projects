//! What it answers when it plays a session of the tasks: the proposal of a lead session, one
//! with faults, and the result of a task. The first two are the examples of the tasks panel.

const PROPOSAL: &str = include_str!("../../../../../panels/tasks/trial/example.txt");
const FAULTS: &str = include_str!("../../../../../panels/tasks/trial/faults.txt");
const RESULT: &str = "Готово. Прочетох тестовия експорт и подбрах 24 заявки.

- 40-17, очаквам № 40-17
- 40 17 без тире, очаквам № 40-17
- шал зелен, очаквам № 52-03

Не съм променял файлове. Проверих, че до всяка заявка стои номер.";

/// By the word that the user types.
pub fn answer(word: &str) -> Option<String> {
    let text = match word {
        "propose" => PROPOSAL,
        "faults" => FAULTS,
        "result" => RESULT,
        _ => return None,
    };
    Some(text.trim_end().replace('\r', ""))
}

/// As Claude Code is believed to draw an answer in a terminal: a sign before it, and all the
/// other lines two places in.
pub fn in_a_terminal(answer: &str) -> String {
    let lines = answer.lines().enumerate().map(|(n, line)| match (n, line) {
        (0, _) => format!("⏺ {line}"),
        (_, "") => String::new(),
        _ => format!("  {line}"),
    });
    lines.collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_answers_only_the_three_words() {
        assert!(
            answer("propose")
                .unwrap()
                .contains("\n=== ЗАДАЧИ ===\nЗадача: Каталог\n")
        );
        assert!(answer("faults").unwrap().contains("=== КРАЙ ==="));
        assert!(answer("result").is_some());
        assert_eq!(answer("work"), None);
    }

    #[test]
    fn a_terminal_gets_a_sign_and_a_margin() {
        assert_eq!(in_a_terminal("а\n  б\n\nв"), "⏺ а\n    б\n\n  в");
    }
}
