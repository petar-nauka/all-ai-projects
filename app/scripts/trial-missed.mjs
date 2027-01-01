// „Какво изпуснах?“ and „Върни ме там“: `npm run trial:missed`. A stand-in ends a turn; then the hour at which the
// user left the project is set back in the database, and the program is started again.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { check, open, place, prepare, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const START = "article [data-do=start]";
const HOUR = 3_600_000;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const name of ["Проект 1", "Проект 2"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  writeFileSync(join(data, "profiles/claude-personal/received.txt"), "");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const database = (what) => {
    const db = new DatabaseSync(join(data, "project-desk.sqlite"));
    try {
      return what(db);
    } finally {
      db.close();
    }
  };
  const row = () => database((db) => ({ ...db.prepare("SELECT left_at, last_work FROM projects WHERE id = 1").get() }));
  let w = await begin();
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const mark = (id, what) => appears(`.sessions-row [data-session="${id}"] [data-mark][data-class="${what}"]`);
  const front = (id) => appears(`[data-at="session-${id}"] [role=tab][aria-selected=true]`);

  console.log("A turn, and who left");
  await w.click('[data-tab="1"] .name');
  const one = await w.make("claude-personal", "terminal");
  await w.click(START);
  await w.until(`${standing(one)}.startsWith("пусната")`);
  await w.until(`document.querySelector(".xterm-rows")?.innerText.includes("[takes a paste]")`);
  for (const [word, now] of [["open", "open"], ["work", "works"], ["done", "over"]]) {
    await w.line(word);
    await mark(one, now);
  }
  const other = await w.make("claude-personal", "terminal");
  check("no line for one who was not away", await has("[data-what=missed]"), false);
  w.cross();
  const closing = "dialog[aria-labelledby=closing] [data-do=close-all]";
  await appears(closing);
  void w.click(closing).catch(() => {});
  await w.gone();
  // While the program runs, the database is its own alone.
  check("the hour is written, and the session that got their Enter", [row().left_at > Date.now() - HOUR, JSON.parse(row().last_work)], [true, { session: one }]);
  database((db) => db.prepare("UPDATE projects SET left_at = ? WHERE id = 1").run(Date.now() - 2 * HOUR));

  console.log("Back after two hours");
  w = await begin();
  await w.click('[data-tab="1"] .name');
  await appears("[data-what=missed]");
  const line = await words("[data-what=missed]");
  check("the hours and the turn", [/^От \d\d:\d\d до \d\d:\d\d:/.test(line.replace(/\d+ [а-я]+, /g, "")), line.includes("1 приключил ход")], [true, true]);
  await front(other);
  await w.picture("1-the-line");
  await w.js(`document.querySelector("[data-do=back-there]").focus()`);
  await w.key("Enter", "Enter", 13);
  await front(one);
  check("„Върни ме там“ by the keyboard leads to the session that they wrote to last", true);
  check("the line stays until it is taken off", await has("[data-what=missed]"), true);
  await w.click("[data-do=missed-off]");
  await w.until(`!document.querySelector("[data-what=missed]")`);
  await w.click('[data-tab="2"] .name');
  await w.click('[data-tab="1"] .name');
  check("and does not come back at once", await has("[data-what=missed]"), false);
  w.cross();
  await w.gone();
});
