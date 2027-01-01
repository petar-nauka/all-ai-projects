//! Made-up earlier conversations for the scenes with a list of them, in the account folder of the
//! scene, as the stand-in reads them.

use serde_json::{Value, json};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;

/// `project` is the folder of the scene. The other account has only one conversation in it. What
/// is there from an earlier window stays.
pub fn make(home: &Path, project: &Path, name: &str, other: bool) -> std::io::Result<()> {
    let list = home.join("conversations.json");
    if list.exists() {
        return Ok(());
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |now| now.as_secs());
    let one = |id: &str, folder: &Path, ago: u64, words: &str, more: Value| {
        let mut one = json!({
            "id": id, "cwd": folder, "recencyAt": now - ago, "preview": words,
            "model": "stand-in", "reasoningEffort": "medium",
        });
        if let (Some(all), Value::Object(more)) = (one.as_object_mut(), more) {
            all.extend(more);
        }
        one
    };
    let usual = |id: &str, ago: u64, words: &str| one(id, project, ago, words, json!({}));
    let mut all = match name {
        _ if other => vec![usual("other-1", 2 * DAY, "разговор с другия акаунт")],
        "past-none" => vec![],
        "past-many" => vec![],
        _ => vec![
            usual("old-1", 5, "Кои снимки от Рила са двойни?\nПокажи ги в таблица."),
            one("old-2", project, DAY, "", json!({ "name": "План за пътуването до Рила" })),
            one(
                "old-3",
                project,
                3 * DAY,
                "Провери дали скриптът за подреждане работи",
                json!({ "source": "cli" }),
            ),
            one(
                "old-4",
                project,
                4 * DAY,
                "Направи списък на снимките без дата",
                json!({ "forkedFromId": "old-1", "model": "stand-in-max", "reasoningEffort": "high" }),
            ),
            usual("old-5", 400 * DAY, "Как да кръстя папките по години?"),
            // None of these is for the list.
            one("strange-1", &project.join("бележки"), HOUR, "разговор в подпапка", json!({})),
            one(
                "strange-2",
                &project.with_file_name("Друг проект"),
                HOUR,
                "разговор в друга папка",
                json!({}),
            ),
            one(
                "strange-3",
                project,
                HOUR,
                "преглед на промените",
                json!({ "source": { "subAgent": "review" } }),
            ),
        ],
    };
    let more = match name {
        _ if other => 0,
        "past" | "past-words" => 60,
        "past-many" => 500,
        _ => 0,
    };
    let what = ["Подреди", "Преименувай", "Опиши", "Намери", "Сравни"];
    let of = ["снимките от морето", "бележките за Пирин", "списъка с места", "дневника"];
    all.extend((1..=more).map(|n: usize| {
        let words = format!("{} {}, част {n}", what[n % what.len()], of[n % of.len()]);
        one(&format!("part-{n}"), project, (5 + n as u64) * DAY, &words, json!({}))
    }));
    std::fs::create_dir_all(home)?;
    if name == "past-said" && !other {
        all = vec![];
        for (one, turns) in crate::said::in_codex(project, now) {
            let id = one["id"].as_str().unwrap_or_default();
            std::fs::write(home.join(format!("{id}.json")), turns.to_string())?;
            all.push(one);
        }
        return std::fs::write(list, Value::from(all).to_string());
    }
    for one in &all {
        let id = one["id"].as_str().unwrap_or_default();
        let words = one["name"].as_str().or(one["preview"].as_str()).unwrap_or_default();
        std::fs::write(home.join(format!("{id}.json")), turns(words).to_string())?;
    }
    std::fs::write(list, Value::from(all).to_string())
}

fn turns(words: &str) -> Value {
    let turn = |n: usize, asked: &str, answer: &str| {
        json!({ "id": format!("before-{n}"), "status": "completed", "items": [
            { "type": "userMessage", "id": format!("asked-{n}"), "content": [{ "type": "text", "text": asked }] },
            { "type": "agentMessage", "id": format!("answered-{n}"), "text": answer },
        ] })
    };
    let first = "Ето какво виждам в папката:\n\n| Папка | Снимки |\n|---|---|\n| Рила | 214 |\n| Море | 98 |\n\nНищо не съм променял.";
    let second = "Да. Започвам от **най-старите** и спирам, ако две имат еднакво име.";
    json!([turn(1, words, first), turn(2, "А после по месеци?", second)])
}
