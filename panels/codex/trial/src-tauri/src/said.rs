//! Made-up conversations that the trial window finds as kept from an earlier time, for the search
//! in what was said: one in two languages, one of the largest size, one that cannot be read, one
//! of the other account and one of another project. Codex, as the stand-in plays it, holds the
//! same ones and one more.

use desk_conversation::Entry;
use desk_talk::kept::{Files, Form, Head, body};
use serde_json::{Value, json};
use std::io::{Error, Result};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// As the bridge keeps them.
const FORM: Form = Form { name: "codex", first: "desk-codex-kept 1" };
const HOUR: u64 = 3600;
const DAY: u64 = 24 * HOUR;

struct One {
    id: &'static str,
    ago: u64,
    /// What the person said, and the answer.
    turns: Vec<(String, String)>,
}

fn all() -> Vec<One> {
    let one = |id, ago, turns: &[(&str, &str)]| One {
        id,
        ago,
        turns: turns.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
    };
    vec![
        one(
            "old-2",
            DAY,
            &[
                (
                    "Помогни ми да подредя тридневен преход в Рила за юли. Искам да не бързаме.",
                    "Ето един спокоен вариант:\n\n| Ден | Път | Часове |\n|---|---|---|\n| 1 | Мальовица – Страшното езеро | 4 |\n| 2 | към Седемте езера | 6 |\n| 3 | слизане до Паничище | 3 |\n\nВтория ден тръгнете рано: следобед често гърми.",
                ),
                (
                    "Къде да спим първата вечер?",
                    "Първата вечер бих спал на **хижа Мальовица**: има вода, топла храна и маркирана пътека нагоре.\n\n- Обадете се преди тръгване, през юли се пълни.\n- Носете чаршаф и челник.",
                ),
                (
                    "А ако завали?",
                    "Тогава останете при хижата. ПЪТЕКАТА КЪМ МАЛЬОВИЦА става хлъзгава над езерото и слизането отнема двойно повече.",
                ),
            ],
        ),
        one(
            "said-photos",
            3 * DAY,
            &[
                (
                    "Rename the photos from the Rila trip, but keep the originals. Имената да са с дата.",
                    "Готово. I wrote `rename_photos.py` and copied the originals to `originals/` first.\n\n```python\nfor photo in sorted(folder.glob(\"*.jpg\")):\n    photo.rename(folder / f\"{taken(photo):%Y-%m-%d}_{photo.stem}.jpg\")\n```\n\n214 снимки са преименувани, а 3 нямат дата и са оставени.",
                ),
                (
                    "Which three have no date?",
                    "Тези от стария телефон: `IMG_0007.jpg`, `IMG_0008.jpg` и `мальовица панорама.jpg`. The camera wrote no EXIF data in them.",
                ),
            ],
        ),
        long(),
    ]
}

/// More than can be kept, so that its file is of the largest size and its beginning is left out.
fn long() -> One {
    let line = "Днес вървяхме край реката, спряхме за чай и записахме какво видяхме по пътя: мостче, три кестена и един стар воденичен камък. ";
    let mut turns: Vec<_> = (1..=1_400)
        .map(|n| {
            (
                format!("Допиши дневника за разходка {n}."),
                format!("**Разходка {n}.** {}", line.repeat(14)),
            )
        })
        .collect();
    turns[1_000].1 += "\n\nПривечер над водата излязоха светулки и останахме, докато се стъмни.";
    One { id: "said-long", ago: 9 * DAY, turns }
}

/// What Codex holds of them.
pub fn in_codex(project: &Path, now: u64) -> Vec<(Value, Value)> {
    let mut held: Vec<_> = all();
    held[2].turns.truncate(3);
    let only = "Кои хижи около Мальовица приемат кучета?";
    held.push(One {
        id: "only-codex",
        ago: 2 * DAY,
        turns: vec![(only.into(), "Този разговор го пази само Codex.".into())],
    });
    held.into_iter()
        .map(|one| {
            let about = json!({
                "id": one.id, "cwd": project, "recencyAt": now - one.ago, "preview": one.turns[0].0,
                "model": "stand-in", "reasoningEffort": "medium",
                "name": (one.id == "old-2").then_some("План за пътуването до Рила"),
            });
            let turns = one.turns.iter().enumerate().map(|(n, (asked, answer))| {
                json!({ "id": format!("before-{n}"), "status": "completed", "items": [
                    { "type": "userMessage", "id": format!("asked-{n}"), "content": [{ "type": "text", "text": asked }] },
                    { "type": "agentMessage", "id": format!("answered-{n}"), "text": answer },
                ] })
            });
            (about, turns.collect())
        })
        .collect()
}

/// `key` is of the tab, so that each scene has its own. What is there from an earlier window stays.
pub fn keep(folder: &Path, key: &str, project: &Path) -> Result<()> {
    let name = |what: &str| format!("said-{key}-{what}");
    let file = |what: &str| folder.join(format!("codex-{}.kept", name(what)));
    if file("old-2").exists() {
        return Ok(());
    }
    let put = |one: One, account: &str, project: &Path| -> Result<()> {
        let head = Head::<Value, Value> {
            account: account.into(),
            account_name: super::plays::account(account != "work").1,
            who: None,
            open: json!({
                "id": one.id, "folder": project, "model": "stand-in", "effort": "medium", "reviewer": "person",
                "approvals": "on-request", "sandboxAsked": "workspaceWrite", "sandbox": { "type": "readOnly" },
            }),
            fill: None,
            going: false,
            cut: false,
        };
        let mut entries: Vec<Entry> = vec![];
        for (asked, answer) in one.turns {
            entries.push(from(json!({
                "kind": "person", "text": asked, "sent": { "how": "yes" }, "pictures": [], "skills": [], "files": [], "middle": false,
            }))?);
            // It is not searched: what a command did is not what was said.
            if one.id == "said-photos" && entries.len() == 1 {
                entries.push(from(json!({
                    "kind": "command", "command": "python rename_photos.py мальовица", "folder": project, "status": "completed", "code": 0,
                }))?);
            }
            entries.push(from(
                json!({ "kind": "answer", "text": answer, "finished": true, "by": null }),
            )?);
        }
        let files = Files::of(folder, &name(one.id), FORM).map_err(other)?;
        files.write(&body(head, &entries)).map_err(other)?;
        // Its time is in the first line, and the sum there is only of what follows it.
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |now| now.as_secs());
        let text = std::fs::read_to_string(file(one.id))?;
        let (first, rest) = text.split_once('\n').ok_or_else(|| other("no first line"))?;
        let sum = first.rsplit(' ').next().unwrap_or_default();
        std::fs::write(
            file(one.id),
            format!("{} {} {sum}\n{rest}", FORM.first, (now - one.ago) * 1000),
        )
    };
    let secret = |id| One {
        id,
        ago: HOUR,
        turns: vec![("Чужда тайна за Мальовица.".into(), "Мальовица не е за този списък.".into())],
    };
    put(secret("theirs"), "other", project)?;
    put(secret("elsewhere"), "work", &project.with_file_name("Друг проект"))?;
    std::fs::write(file("broken"), "това не е запазен разговор, а пише Мальовица\n")?;
    // The last one says that all are there.
    all().into_iter().rev().try_for_each(|one| put(one, "work", project))
}

fn from(value: Value) -> Result<Entry> {
    serde_json::from_value(value).map_err(other)
}

fn other(why: impl ToString) -> Error {
    Error::other(why.to_string())
}
