// A task whose condition names a command, done in a conversation with Claude Code and in one with Codex, from the command to
// „Какво изпуснах?“: `npm run trial:proof`. Claude Code is played by the stand-in of desk-claude, as in
// trial-claude.mjs. No command is run: the stand-in only says that it was, and how it ended.
import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { built, check, open, place, prepare, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const HOUR = 3_600_000;
const WHEN = /\d{1,2} [а-я]+ в \d\d:\d\d/g;
const COMPOSER = ".panel .write textarea";
const PROPOSAL = "=== ЗАДАЧИ ===\nЗадача: Търсене\nЦел: Подреди резултатите\nРезултат: Кратък списък\nФайл: src\nПриемане: `npm test` минава\n=== КРАЙ ===";

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const project = join(folders, "Проект 1");
  mkdirSync(join(project, "src"), { recursive: true });
  prepare(data, folders, programs);
  copyFileSync(join(built, "desk-test-client.exe"), join(programs, "desk-claude-stand-in.exe"));
  copyFileSync(join(built, "desk-claude-stand-in.exe"), join(programs, "desk-claude-plays.exe"));
  for (const account of ["claude-work", "claude-personal"]) writeFileSync(join(data, "profiles", account, "stand-in.txt"), "started commands remembers");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w;
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const press = async (what) => {
    const selector = what.startsWith("[") ? what : `[data-do="${what}"]`;
    await w.until(`document.querySelector(${q(selector)})?.disabled===false`);
    await w.click(selector);
  };
  const mark = (id, what) => appears(`[data-session="${id}"] [data-mark][data-class="${what}"]`);
  const pick = (s, what) => w.js(`(()=>{const e=document.querySelector(${q(s)});e.value=${q(`${what}`)};e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  /** One message, and the end of its turn. */
  const say = async (line) => {
    const before = await w.js(`document.querySelectorAll(".panel .list .answer").length`);
    await w.click(COMPOSER);
    await w.type(line);
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelectorAll(".panel .list .answer").length>${before}`);
    await appears(".panel[data-ready=true]");
  };
  const conditions = async () => (await w.js(`[...document.querySelectorAll("[data-is=conditions] > li > .text, [data-is=conditions] > li > .bad")].map(e=>e.innerText.trim())`)).map((one) => one.replace(WHEN, "…"));
  const leave = async () => {
    w.cross();
    // With a program that runs it asks first. The press closes the window, so it may be gone before it answers.
    const closing = `document.querySelector("dialog[aria-labelledby=closing] [data-do=close-all]")`;
    for (let i = 0; i < 40 && !(await w.js(`${closing}?.click()??!!${closing}`).catch(() => true)); i++) await sleep(50);
    await w.gone();
  };

  w = await begin();
  await w.size(1700, 1000);
  await w.click('[data-tab="1"] .name');
  await w.make("claude-work", "terminal");
  await w.menu("lead");
  const worker = await w.make("claude-personal", "conversation");
  await press("start");
  await w.until(`document.querySelector("[data-is=trust]")||document.querySelector(".panel[data-ready=true]")`);
  if (await has("[data-is=trust]")) await press("trust-yes");
  await appears(".panel[data-ready=true]");
  await w.beside("tasks");
  await appears("[data-view=create]");
  await press("[data-view=create]");
  await w.click("[data-field=proposal]");
  await w.type(PROPOSAL);
  await press("read");
  await appears('[data-draft="0"]');
  await pick('[data-draft="0"] [data-field=session]', worker);
  await press("approve");
  await appears('[data-task="1"]');
  await w.click('[data-task="1"]');
  await press("hand-over");
  await press("give");
  await w.until(`document.activeElement?.matches(${q(COMPOSER)})`);

  console.log("A command that the conversation ran");
  await w.key("Enter", "Enter", 13);
  await mark(worker, "over");
  await say("then writes src/a.txt; done");
  await say("fails npm test");
  await say("runs npm run lint");
  await press("result");
  check("the file that the session wrote stands in the form", await w.js(`document.querySelector("[data-field=files]").value`), "src/a.txt");
  await w.click("[data-field=text]");
  await w.type("Готово");
  await press("save");
  if (await has("[data-do=cancel]")) await press("cancel");
  await appears("[data-is=failed-check]");
  check("the named command ended with an error: it is said, and nothing is filled", [await conditions(), await w.js(`document.querySelector("[data-do=accept]").disabled`)], [["✕ Видяно: „npm test“ завърши с грешка (…)."], true]);
  await w.picture("1-failed-check");
  await w.picture("1-failed-check-dark", true);
  await say("runs npm test");
  await appears("[data-is=conditions] .proof");
  check("run again while the result waits for him: it counts, and is said to be only seen", [await conditions(), await words("[data-is=only-seen]")], [["✓ Видяно: „npm test“ завърши без грешка (…)."], "Видяно е само, че командата е завършила без грешка, не и какво е проверила."]);
  await say("then writes package.json; done");
  await appears("[data-is=later]");
  await say("runs npm test");
  await w.until(`document.querySelector("[data-is=only-seen]")?.innerText.includes("package.json")`);
  check("a file that it wrote after its result is named, also beside the command that it decides", [await words("[data-is=later] li"), await words("[data-is=only-seen]")], ["package.json", "Видяно е само, че командата е завършила без грешка, не и какво е проверила. Сесията сама е писала по това, което решава какво се проверява: package.json."]);
  await w.picture("1-written-later");
  await say("runs cd src");
  await say("fails npm test");
  await appears("[data-is=failed-check]");
  await say("runs npm test");
  await press("pick");
  await appears("[data-is=runs]");
  check("after a move a good end checks nothing by itself, and a bad one still does", [await conditions(), (await words("[data-is=runs] li")).replace(WHEN, "…")], [["✕ Видяно: „npm test“ завърши с грешка (…), може да е пусната в друга папка."], "npm test без грешка · … · може да е пусната в друга папка Това е проверката"]);
  await w.picture("1-may-be-elsewhere");

  console.log("Back after two hours");
  await leave();
  const db = new DatabaseSync(join(data, "project-desk.sqlite"));
  db.prepare("UPDATE projects SET left_at = ? WHERE id = 1").run(Date.now() - 2 * HOUR);
  db.close();
  w = await begin();
  await w.size(1700, 1000);
  await w.click('[data-tab="1"] .name');
  await appears("[data-missed=checks]");
  check("„Какво изпуснах?“ tells of the failed check", await words("[data-missed=checks]"), "1 неуспешна проверка на задача");
  await w.picture("2-missed");
  await w.click("[data-missed=checks]");
  await appears(".tasks");
  if (!(await has("[data-task-open='1']"))) await w.click('[data-task="1"]');
  await appears("[data-is=failed-check]");
  check("the commands went with the program, and that is said", [await words("[data-is=forgot]"), await has("[data-do=pick]")], ["Командите се помнят, докато програмата е отворена. Тези отпреди последното ѝ пускане вече не могат да се изберат.", false]);

  console.log("His own check, and a file that is saved after it");
  await w.click("[data-field=more-proof]");
  await w.type("Пуснах го сам");
  writeFileSync(join(project, "src/a.txt"), "още преди да е погледнал");
  await press("prove");
  await appears("[data-is=since]");
  check("his press does not speak for a file that was changed meanwhile", [(await words("[data-is=since] li")).replace(WHEN, "…"), (await conditions()).length], ["src/a.txt · променен на … · не се знае от кого", 1]);
  await w.picture("2-changed-meanwhile");
  await press("prove");
  await appears("[data-is=conditions] .proof");
  check("it decides, though the command had failed", (await conditions()).at(-1), "✓ Ти: Пуснах го сам (…)");
  writeFileSync(join(project, "src/a.txt"), "друго");
  // It looks when „Задачи“ is opened, after a turn and after a save in the editor.
  await w.beside("tasks");
  await goes(".tasks");
  await w.beside("tasks");
  await appears("[data-is=stale]");
  check("a change that nobody was seen to make", (await words("[data-is=stale] li")).replace(WHEN, "…"), "src/a.txt · променен на … · не се знае от кого");
  await w.picture("3-changed-later");

  console.log("The same in a conversation with Codex");
  const codex = await w.make("codex-work", "conversation");
  await press("start");
  await appears(".panel[data-ready=true]");
  if (!(await has(".tasks"))) await w.beside("tasks");
  await appears("[data-view=create]");
  await press("[data-view=create]");
  await w.click("[data-field=proposal]");
  await w.type(PROPOSAL.replace("Търсене", "Подредба"));
  await press("read");
  await appears('[data-draft="0"]');
  await pick('[data-draft="0"] [data-field=session]', codex);
  await press("approve");
  await appears('[data-task="2"]');
  await w.click('[data-task="2"]');
  await press("hand-over");
  await press("give");
  await w.until(`document.activeElement?.matches(${q(COMPOSER)})`);
  await w.key("Enter", "Enter", 13);
  await mark(codex, "over");
  // With the shell around them, as the real one names them, and each with its folder: a `cd` before says
  // nothing of the next one. The stand-in plays the lines of this file. The hand-over was its first turn.
  const ran = (id, command) => ({ type: "commandExecution", id, command: String.raw`"C:\\WINDOWS\\System32\\WindowsPowerShell\\v1.0\\powershell.exe" -Command "${command}"`, cwd: project, commandActions: [], status: "completed", exitCode: 0 });
  const threadId = await w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-conversation|standing").then(a=>a.find(t=>t.place==="session-${codex}").conversation)`);
  const line = (item) => `${JSON.stringify({ method: "item/completed", params: { threadId, turnId: "turn-2", item, startedAtMs: 1, completedAtMs: 1 } })}\n`;
  writeFileSync(join(data, "profiles/codex-work/say.jsonl"), line(ran("move", "cd src")) + line(ran("test", "npm test")));
  await w.click(COMPOSER);
  await w.type("say");
  await w.key("Enter", "Enter", 13);
  await press("result");
  await w.click("[data-field=text]");
  await w.type("Готово");
  await press("save");
  if (await has("[data-do=cancel]")) await press("cancel");
  await appears("[data-is=conditions] .proof");
  check("the command that the condition names is seen there too", await conditions(), ["✓ Видяно: „npm test“ завърши без грешка (…)."]);
  await w.picture("4-codex");
  await leave().catch(() => {});
});
