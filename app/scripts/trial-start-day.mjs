// „Започни деня“: `npm run trial:start-day`. Three sessions with stand-ins work and are closed. Their hours are put back
// to yesterday in the made-up database, and the program is opened as on the next morning.
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { built, check, open, place, prepare, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const [STAND_IN, PLAYS] = ["desk-claude-stand-in.exe", "desk-claude-plays.exe"];
const START = "article [data-do=start]";

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const names = ["Проект 01", "Проект 02"];
  for (const name of names) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, STAND_IN));
  copyFileSync(join(built, STAND_IN), join(programs, PLAYS));
  for (const account of ["claude-personal", "codex-work"]) writeFileSync(join(data, "profiles", account, "received.txt"), "");
  writeFileSync(join(data, "profiles/claude-work/stand-in.txt"), "started commands remembers");

  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await begin();
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (s) => {
    await w.until(`document.querySelector(${q(s)})?.disabled===false`);
    await w.click(s);
  };
  const closeAll = async () => {
    w.cross();
    const closing = "dialog[aria-labelledby=closing] [data-do=close-all]";
    await appears(closing);
    void w.click(closing).catch(() => {});
    await w.gone();
  };
  const row = (id) => `.start li[data-session="${id}"]`;
  /** Its tick, and whether it can be given. */
  const seen = (id) => w.js(`(i=>i&&[i.checked,!i.disabled])(document.querySelector(${q(`${row(id)} input`)}))`);
  const step = (id, what) => appears(`${row(id)}[data-step=${what}]`);

  const say = async (words) => {
    await w.click(".panel .write textarea");
    await w.type(words);
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector(".panel .write textarea").value===""`);
  };

  console.log("A day of work");
  await w.click('[data-tab="1"] .name');
  const terminal = await w.make("claude-personal", "terminal");
  await press(START);
  await w.until(`${standing(terminal)}.startsWith("пусната")`);
  await w.until(`document.querySelector(".xterm-rows")?.innerText.includes("[takes a paste]")`);
  for (const word of ["open", "work", "done"]) await w.line(word);
  const talk = await w.make("claude-work", "conversation");
  await press(START);
  await appears("[data-is=trust]");
  await press("[data-do=trust-yes]");
  await appears(".panel[data-ready=true]");
  await say("първо; done");
  const other = await w.make("codex-personal", "conversation");
  await press(START);
  await appears(".panel[data-ready=true]");
  await say("първо; done");
  await sleep(1500);
  await w.js(`localStorage.removeItem("start-day")`);
  await closeAll();

  const db = new DatabaseSync(join(data, "project-desk.sqlite"));
  const yesterday = Date.now() - 86_400_000;
  const kept = db.prepare("SELECT id, conversation FROM sessions ORDER BY id").all();
  for (const { id } of kept) {
    db.prepare("DELETE FROM records WHERE session_id = ?").run(id);
    db.prepare("INSERT INTO records (session_id, began_at, worked_at) VALUES (?, ?, ?)").run(id, yesterday - 1000, yesterday);
  }
  // One that worked yesterday and has no conversation that is known.
  const { lastInsertRowid: none } = db.prepare("INSERT INTO sessions (project_id, program, profile, folder, name, used_at) VALUES (2, 'Claude Code', 'claude-personal', ?, 'Без разговор', ?)").run(join(folders, names[1]), yesterday);
  db.prepare("INSERT INTO records (session_id, began_at, worked_at) VALUES (?, ?, ?)").run(none, yesterday - 1000, yesterday);
  db.close();
  console.log("Kept:", JSON.stringify(kept));

  console.log("The next morning");
  w = await begin();
  await w.click("#tab-overview");
  await appears("[data-what=start-line]");
  check("the overview says how many can go on", await words("[data-what=start-line] p"), "Започни деня: 3 сесии могат да продължат оттам, докъдето са стигнали.");
  check("nothing has started by itself", await w.js(`document.querySelectorAll("[data-what=start-place]").length`), 0);
  await w.picture("1-line");
  await press("[data-do=start-look]");
  await appears(`.start ${"[data-do=start]"}`);
  check("each has a tick, and the one without a conversation has none", [await seen(terminal), await seen(talk), await seen(other), await seen(none)], [[true, true], [true, true], [true, true], [false, false]]);
  check("what is left stands for each account with its program, also where two have one name", await w.js(`[...document.querySelectorAll(".start [data-what=left] dt")].map(d=>d.innerText)`), ["Claude · Личен", "Claude · Служебен", "Codex · Личен"]);
  await w.picture("2-page");

  console.log("Two are started, without a text");
  await w.click(`${row(other)} input`);
  await press(".start [data-do=start]");
  await step(terminal, "starts");
  check("the view of the one that starts is there and nobody can see it", await w.js(`(d=>d&&[getComputedStyle(d).visibility,d.inert,d.clientWidth>300])(document.querySelector("[data-what=start-place]"))`), ["hidden", true, true]);
  await step(terminal, "runs");
  check("the second has not begun before the first was there", ["waits", "starts"].includes(await w.js(`document.querySelector(${q(row(talk))}).dataset.step`)));
  await step(talk, "runs");
  await w.until(`document.querySelector(".start [data-do=start]")`);
  check("the third was not started", await w.js(`document.querySelector(${q(row(other))}).dataset.step??""`), "");
  await w.picture("3-two-run");

  console.log("The third, with the text");
  await w.click("[data-field=with-text]");
  await w.click(`${row(other)} input`);
  await w.picture("4-with-text");
  await press(".start [data-do=start]");
  await step(other, "sent");
  await w.picture("5-all");

  console.log("In the project itself");
  await w.click('[data-tab="1"] .name');
  await w.choose(terminal);
  check("the terminal goes on in its own place", await w.js(`${standing(terminal)}.startsWith("пусната")`));
  check("its program has got no text", /Прочети докъде/.test(readFileSync(join(data, "profiles/claude-personal/received.txt"), "utf8")), false);
  await w.picture("6-terminal");
  await w.choose(other);
  await w.until(`document.querySelector(".panel")?.innerText.includes("Прочети докъде стигна")`);
  await w.picture("7-conversation");

  console.log("Two that have ended in this window, and the column of the sessions is folded");
  await press("article .line [data-do=end]");
  await press(".panel [data-do=end-yes]");
  await w.until(`!document.querySelector("article .line [data-do=end]")`);
  await w.choose(terminal);
  await press("article [data-do=end]");
  await w.until(`document.querySelector("article [data-do=start], article .question [data-do=yes]")`);
  if (await w.js(`!!document.querySelector("article .question [data-do=yes]")`)) await press("article .question [data-do=yes]");
  await appears(START);
  await w.click(".places > section:nth-of-type(2) [data-do=fold]");
  await w.click("#tab-overview");
  await press("[data-do=start-look]");
  await appears(`.start ${"[data-do=start]"}`);
  check("both can be started again", [await seen(terminal), await seen(other)], [[true, true], [true, true]]);
  await press(".start [data-do=start]");
  // He goes to the project while the first one starts, and leaves it again.
  await step(terminal, "starts");
  await w.click('[data-tab="1"] .name');
  await sleep(300);
  await w.click(".places > section:nth-of-type(2) [data-unfold]");
  await sleep(300);
  await w.click("#tab-overview");
  await press("[data-do=start-look]");
  await step(terminal, "runs");
  await step(other, "runs");
  await w.picture("8-again");
  await closeAll();
});
