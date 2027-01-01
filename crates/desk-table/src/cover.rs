//! What hides whose an answer is: the names that would say it are covered, in what is shown and in what goes
//! to another model. The answer itself is not changed. A manner of writing cannot be covered.

use crate::Seat;

/// In the place of a name. Always the same, so that its length says nothing.
pub const COVER: &str = "▇▇▇";

/// Under which names the models of a maker are known, and the programs that they answer in.
const MAKERS: [(&str, &[&str]); 9] = [
    ("anthropic", &["Claude", "Клод", "Anthropic", "Opus", "Sonnet", "Haiku", "Fable"]),
    ("openai", &["Codex", "OpenAI", "ChatGPT", "GPT"]),
    ("xiaomi", &["Xiaomi", "MiMo"]),
    ("z.ai", &["Z.ai", "Zhipu", "GLM"]),
    ("moonshot", &["Moonshot", "Kimi"]),
    ("minimax", &["MiniMax"]),
    ("nvidia", &["NVIDIA", "Nemotron"]),
    ("deepseek", &["DeepSeek"]),
    ("alibaba", &["Alibaba", "Qwen"]),
];

/// The names to be covered for one that was asked. A session or an account whose name is one plain word keeps
/// it: „Търсене“ and „Служебен“ are words that any answer may hold.
pub(crate) fn names_of(seat: &Seat, model: bool) -> Vec<String> {
    let mut all: Vec<String> = vec![seat.program.clone()];
    all.extend(seat.maker.clone());
    if model {
        // `glm-5.3-flash`, `gpt-oss:20b`: also by its first word.
        all.extend(seat.name.split(['-', ':', '/']).next().map(Into::into));
        all.push(seat.name.clone());
    }
    let telling = |name: &&String| name.trim().contains(|c: char| !c.is_alphabetic());
    all.extend([&seat.name, &seat.account].into_iter().filter(telling).cloned());
    let said: Vec<String> = all.iter().map(|one| one.to_lowercase()).collect();
    for (maker, names) in MAKERS {
        let known = |one: &str| said.iter().any(|said| said == one || said.starts_with(one));
        if known(maker) || names.iter().any(|name| known(&name.to_lowercase())) {
            all.extend(names.iter().map(|name| (*name).to_owned()));
        }
    }
    all
}

/// The text with the names covered, and how many were.
pub(crate) fn covered(text: &str, names: &[String]) -> (String, usize) {
    // The longest first: „Claude Code“ before „Claude“.
    let mut names: Vec<Vec<char>> = names
        .iter()
        .map(|n| n.trim().chars().collect())
        .filter(|n: &Vec<char>| n.len() > 1)
        .collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    let text: Vec<char> = text.chars().collect();
    let (mut out, mut count, mut at) = (String::new(), 0, 0);
    while at < text.len() {
        match names.iter().find_map(|name| name_at(&text, at, name)) {
            Some(end) => {
                out.push_str(COVER);
                count += 1;
                at = end;
            }
            None => {
                out.push(text[at]);
                at += 1;
            }
        }
    }
    (out, count)
}

fn same(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// Where the name that begins here ends, with the number of its version.
fn name_at(text: &[char], at: usize, name: &[char]) -> Option<usize> {
    let mut end = at + name.len();
    let here = text.get(at..end)?;
    if !here.iter().zip(name).all(|(a, b)| same(*a, *b)) {
        return None;
    }
    let before = at.checked_sub(1).map(|n| text[n]);
    // `.claude/`, `docs/codex`: a place on the disk, which every one of them sees.
    if before.is_some_and(|c| c.is_alphanumeric() || "_./\\@".contains(c)) {
        return None;
    }
    let after = |n: usize| text.get(n).copied();
    if after(end).is_some_and(|c| c.is_alphabetic() || "_/\\".contains(c)) {
        return None;
    }
    // `CLAUDE.md` is a file of the project.
    if after(end) == Some('.') && text[end + 1..].iter().take(2).copied().eq(['m', 'd']) {
        return None;
    }
    // `GPT5`, `GPT-5.6-codex`, `gpt-oss:20b`.
    loop {
        match (after(end), after(end + 1)) {
            (Some(c), _) if c.is_alphanumeric() => end += 1,
            (Some('-' | '.' | ':'), Some(c)) if c.is_alphanumeric() => end += 2,
            // „Opus 5.6“.
            (Some(' '), Some(c)) if c.is_ascii_digit() && !text[at..end].contains(&' ') => {
                let number = text[end + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
                let next = end + 1 + number;
                let part =
                    after(next) == Some('.') && after(next + 1).is_some_and(|c| c.is_ascii_digit());
                if !part {
                    break;
                }
                end = next + 1;
            }
            _ => break,
        }
    }
    Some(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover(text: &str) -> (String, usize) {
        let seat = |name: &str, program: &str, maker: Option<&str>| Seat {
            name: name.into(),
            program: program.into(),
            account: "Служебен".into(),
            maker: maker.map(Into::into),
        };
        let mut names = names_of(&seat("Сесия 1", "Claude Code", Some("Anthropic")), false);
        names.extend(names_of(&seat("Търсене", "Codex", Some("OpenAI")), false));
        names.extend(names_of(&seat("gpt-oss:20b", "Ollama", Some("OpenAI")), true));
        names.extend(names_of(&seat("glm-5.3", "Ollama", None), true));
        covered(text, &names)
    }

    #[test]
    fn a_name_is_covered_with_its_version_and_in_any_case() {
        for (text, seen, count) in [
            ("Като Claude бих", "Като ▇▇▇ бих", 1),
            ("Аз съм Claude Opus 5.6.", "Аз съм ▇▇▇ ▇▇▇.", 2),
            ("claude code и CODEX", "▇▇▇ и ▇▇▇", 2),
            ("GPT-5.6-codex, gpt-oss:20b, GPT5", "▇▇▇, ▇▇▇, ▇▇▇", 3),
            ("GLM-5.3-flash през Ollama", "▇▇▇ през ▇▇▇", 2),
            ("„Anthropic“", "„▇▇▇“", 1),
            ("от Сесия 1.", "от ▇▇▇.", 1),
        ] {
            assert_eq!(cover(text), (seen.into(), count), "{text}");
        }
    }

    #[test]
    fn a_file_of_the_project_and_another_word_stay() {
        for text in [
            "Виж CLAUDE.md и .claude/settings.json",
            "docs/codex.txt",
            "Claudette, опус, кодекс",
            "Google и Gemini не са питани",
            "Glmx",
            "Тази сесия и сесиите",
            "Търсене в служебен проект",
        ] {
            assert_eq!(cover(text), (text.into(), 0));
        }
    }
}
