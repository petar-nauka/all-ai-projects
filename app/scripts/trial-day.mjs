// What the sessions did on a day: `npm run trial:day`. The stand-in of Claude Code runs the real small program
// for each event; the repository, the tasks and the days before today are made up here.
//   node scripts/trial-day.mjs [folder for pictures]
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { began, check, front, open, place, prepare, screen, sleep, text, trial } from "./window.mjs";
import { NAME } from "../../words/both.ts";

const q = JSON.stringify;
const START = "article [data-do=start]";
const MINUTE = 60_000;
const NAMES = ["Магазин", "Списание", "Класиране", "Служебен", "Личен", "claude", "codex"];
const two = (n) => String(n).padStart(2, "0");
const dateOf = (at) => `${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}`;
/** So many days ago, at this hour of the clock on the wall. */
const before = (days, hour = 12, minute = 0) => {
  const now = new Date();
  return new Date(now.getFullYear(), now.getMonth(), now.getDate() - days, hour, minute);
};

await trial(async () => {
  // At midnight „today“ would become another day in the middle of it.
  const left = before(-1, 0) - Date.now();
  if (left < 10 * MINUTE) throw new Error("it is almost midnight: nothing was tried");
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [shop, magazine] = ["Магазин", "Списание"].map((n) => join(folders, n));
  for (const folder of [shop, magazine]) mkdirSync(folder, { recursive: true });
  const realGit = execFileSync("where.exe", ["git"], { encoding: "utf8" }).trim().split(/\r?\n/)[0];
  const git = (when, ...given) =>
    execFileSync(realGit, ["-C", shop, "-c", "user.name=Проба", "-c", "user.email=trial@example.com", ...given], {
      stdio: "ignore",
      env: { ...process.env, GIT_CONFIG_GLOBAL: "NUL", GIT_CONFIG_NOSYSTEM: "1", GIT_COMMITTER_DATE: `@${Math.floor(when / 1000)} +0000` },
    });
  const now = Date.now();
  git(now, "init", "-q");
  for (const name of ["цени.js", "търсене.js", "стар.js"]) writeFileSync(join(shop, name), "// 1\n");
  git(now, "add", ".");
  git(before(2), "commit", "-q", "-m", "преди два дни");
  git(before(1), "commit", "-q", "--allow-empty", "-m", "вчера");
  git(now, "commit", "-q", "--allow-empty", "-m", "днес");
  git(now, "commit", "-q", "--allow-empty", "-m", "и пак днес");
  for (const name of ["цени.js", "търсене.js", "стар.js"]) writeFileSync(join(shop, name), "// 2\n");
  // Changed too, and not today.
  utimesSync(join(shop, "стар.js"), before(1), before(1));
  prepare(data, folders, programs);
  // With this file the stand-in of Claude Code takes a paste.
  const received = join(data, "profiles/claude-work/received.txt");
  writeFileSync(received, "");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { [nameOfPath]: `${programs};${dirname(realGit)};${process.env.SystemRoot}\\System32`, GIT_CONFIG_GLOBAL: "NUL", GIT_CONFIG_NOSYSTEM: "1" });
  const days = join(data, "days");
  const record = () => (existsSync(days) ? readdirSync(days).sort() : []);
  const today = join(days, `${dateOf(new Date())}.jsonl`);
  const lines = () => readFileSync(today, "utf8").trim().split("\n").map((line) => JSON.parse(line));
  let w = await start();

  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const said = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const page = async () => {
    await w.click("#tab-overview");
    if (await has(".day")) await w.click(".day [data-do=back]");
    await w.click("#day");
    await appears(".day [data-what=record]");
  };
  const project = async (n) => {
    if (await has(`[data-tab="${n}"]`)) await w.click(`[data-tab="${n}"] .name`);
    else {
      await w.click("#tab-overview");
      if (await has(".day")) await w.click(".day [data-do=back]");
      await w.click(`li[data-project="${n}"] .open`);
    }
  };
  /** Its sessions still work, so the window asks. */
  const closeAll = async () => {
    w.cross();
    await appears("dialog[aria-labelledby=closing]");
    await w.click("[data-do=close-all]").catch(() => {});
    await w.gone();
  };
  const says = (id, what) => w.until(`document.querySelector('[data-session="${id}"] [data-mark="${id}"] span')?.innerText===${q(what)}`);
  const row = (id) => `.day li[data-session="${id}"] .what`;
  const begin = async () => {
    await w.click(START);
    await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  };
  /** One whole turn of the session in front, with this end. */
  const turn = async (id, end, mark) => {
    await w.line("work");
    await says(id, "Работи");
    await sleep(300);
    await w.line(end);
    await says(id, mark);
  };

  console.log("A day with nothing in it");
  await page();
  check("it says that it saw no work, and whose the hours are", [await said(".day [data-what=empty]"), (await said(".day [data-what=whose]")).startsWith("Часовете са на сесиите, не твои")], [`През този ден ${NAME} не е видял работа.`, true]);
  check("only the start is written", [record(), lines().map((l) => l.w)], [[`${dateOf(new Date())}.jsonl`], ["start"]]);
  await w.picture("1-empty");

  console.log("Turns of a session, and one that tells nothing");
  await project(1);
  const one = await w.make("claude-work", "terminal");
  await begin();
  await w.line("open");
  await says(one, "Отворена");
  await turn(one, "done", "Готово");
  await turn(one, "stop", "Спряна от теб");
  await w.line("work");
  await says(one, "Работи");
  await w.line("ask");
  await says(one, "Чака те: разрешение за Bash");
  await sleep(500);
  await w.line("answer");
  await says(one, "Работи");
  await w.line("done");
  await says(one, "Готово");
  await project(2);
  const silent = await w.make("codex-work", "terminal");
  await w.click(START);
  await w.until(began);
  await sleep(500);
  await page();
  await appears(row(silent));
  check("the turns and their ends", /^под минута, 3 хода, 1 спрян от теб, чака те под минута$/.test(await said(row(one))) || (await said(row(one))));
  check("a terminal with Codex: only that it was open", await said(row(silent)), "отворена под минута; какво е правила, не се знае");
  await w.until(`document.querySelector('[data-project="2"] [data-git=noRepository]')`);
  const ofGit = await said('.day [data-project="1"] [data-what=git] .what');
  check("Git: two files of today, two commits of today, and nobody is named", ofGit, "Git: 2 променени файла, пипнати днес и незаписани; 2 записвания днес. Кой ги е направил, не се знае.");
  check("a project without Git says so", await said('.day [data-project="2"] [data-what=git]'), "Не е в Git, затова не се знае кои файлове са променени.");
  await w.picture("2-day");
  await w.picture("2-day-dark", true);
  check("no name, no text and no path is in the record", NAMES.filter((name) => readFileSync(today, "utf8").includes(name)), []);
  check("each line has only the hour, the numbers and the state", [...new Set(lines().map((l) => Object.keys(l).join()))].sort(), ["t,s,p,is", "t,w"]);
  await w.click('.day [data-project="1"] [data-do=changes]');
  await appears(".changes");
  check("„Промени“ leads to the project", await w.js(front), "Магазин");
  await page();
  await w.click(`.day li[data-session="${one}"] [data-do=session]`);
  await w.until(`document.querySelector(".sessions-row [aria-selected=true]")?.closest("[data-session]")?.dataset.session===${q(String(one))}`);
  check("a session leads to itself", await w.js(front), "Магазин");

  console.log("The text for an account");
  await page();
  await w.until(`document.querySelectorAll(".day [data-git]:not([data-git=asking])").length===2`);
  await w.click(".day [data-do=story]");
  await appears("dialog[data-day=story]");
  const whole = await said("dialog [data-what=text]");
  check("only the project of the session is in it", [whole.includes("Магазин"), whole.includes("Списание"), whole.includes("Не променяй файлове.")], [true, false, true]);
  await w.click("dialog [data-field=all]");
  check("and the others at his tick", (await said("dialog [data-what=text]")).includes("Списание"));
  await w.picture("3-story");
  await w.click("dialog [data-field=all]");
  writeFileSync(received, "");
  await w.click("dialog [data-do=put]");
  await goes("dialog[data-day=story]");
  for (let i = 0; i < 100 && !readFileSync(received, "utf8"); i++) await sleep(50);
  const given = readFileSync(received, "utf8");
  check("it is in the field as a paste, and no Enter after it", [given.startsWith("\x1b[200~Направи кратък разказ"), given.endsWith("\x1b[201~")], [true, true]);
  // What was put there is taken out again, so that it is not in the way of the next words.
  await w.key("KeyC", "c", 67, 2);
  await sleep(300);

  console.log("Another day, a removed session, and a task that was accepted");
  await project(1);
  await w.click(".xterm-screen");
  await w.line("work");
  await says(one, "Работи");
  await sleep(300);
  await closeAll();
  check("the end is written, and nothing after it", lines().at(-1).w, "end");
  const yesterday = join(days, `${dateOf(before(1))}.jsonl`);
  const at = (hour, minute = 0) => before(1, hour, minute).getTime();
  const signs = (from, to) => Array.from({ length: (to - from) / MINUTE }, (_, n) => ({ t: from + (n + 1) * MINUTE, w: "alive" }));
  writeFileSync(
    yesterday,
    [
      { t: at(9), w: "start" },
      { t: at(9), s: one, p: 1, is: "works" },
      ...signs(at(9), at(10, 30)),
      { t: at(10, 30), s: one, p: 1, is: "done" },
      { t: at(10, 30), w: "end" },
      { t: at(12), w: "start" },
      { t: at(12), s: 987_654, p: 1, is: "works" },
      ...signs(at(12), at(12, 5)),
      { t: at(12, 5), s: 987_654, p: 1, is: "failed" },
    ]
      .map(q)
      .join("\n") + "\n{\"t\":17",
  );
  const [kept, old] = [13, 14].map((n) => join(days, `${dateOf(before(n))}.jsonl`));
  for (const file of [kept, old]) writeFileSync(file, "");
  const db = new DatabaseSync(join(data, "tasks.sqlite"));
  db.prepare("INSERT INTO approvals (id, key) VALUES (900, 'trial')").run();
  if (!db.prepare("SELECT 1 FROM projects WHERE id = 1").get()) db.prepare("INSERT INTO projects (id, folder) VALUES (1, ?)").run(shop);
  const task = db.prepare("INSERT INTO tasks (id, project, approval, name, goal, expected, files, accept, session, account, own_copy, position, state, attempt, outcome, checked_by, changed_at) VALUES (?, 1, 900, ?, 'x', 'x', '[]', '[\"x\"]', ?, 'claude-work', 0, ?, ?, 1, ?, ?, ?)");
  const outcome = q({ text: "x", files: [], proofs: [{ accept: 0, text: "x" }] });
  task.run(901, "Класиране", one, 1, "done", outcome, "person", Date.now() - 1000);
  task.run(902, "Вчерашна", one, 2, "done", outcome, "person", at(11));
  db.close();
  w = await start();
  check("the fifteenth day is deleted, and the fourteenth is kept", [existsSync(old), existsSync(kept)], [false, true]);
  await page();
  await appears('.day [data-project="1"]');
  check("the turn that the closing cut is counted as cut", (await said(row(one))).includes("4 хода, 1 спрян от теб, 1 прекъснат") || (await said(row(one))));
  check("the task of today is there, and that of yesterday is not", [await said(".day [data-task='901']"), await has(".day [data-task='902']")], ["задача 901 „Класиране“", false]);
  await w.picture("4-accepted");
  await w.click(".day [data-do=earlier]");
  await w.until(`document.querySelector(".day [data-date]")?.dataset.date===${q(dateOf(before(1)))}`);
  await appears(row(987_654));
  check("yesterday", [await said(row(one)), await said(row(987_654)), await said('.day [data-project="1"] [data-what=project]')], ["1 ч 30 мин, 1 ход", "5 мин, 1 ход, 1 с грешка", "поне една сесия работи 1 ч 35 мин"]);
  check("a session that is gone has no name", (await said('.day li[data-session="987654"]')).startsWith("премахната сесия"));
  const about = await said(".day [data-what=record]");
  check("the closed hours, and the damaged line", ["Записвано от 09:00 до 12:05.", "Между 10:30 и 12:00 програмата беше затворена.", "Част от записа за деня не се чете."].filter((one) => !about.includes(one)), []);
  await w.until(`document.querySelector(".day [data-git=seen]")`);
  check("of Git only the commits of that day", await said(".day [data-git=seen]"), "Git: 1 записване този ден.");
  check("its task", await said(".day [data-task='902']"), "задача 902 „Вчерашна“");
  await w.picture("5-yesterday");
  await w.click(".day [data-do=later]");
  await w.until(`document.querySelector(".day [data-date]")?.dataset.date===${q(dateOf(new Date()))}`);

  console.log("The switch, and the erasing");
  await project(1);
  await w.choose(one);
  await w.click("article [data-do=start], article [data-do=resume], article [data-do=continue]");
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  await w.line("work");
  await says(one, "Работи");
  await page();
  await w.click(".day [data-do=record-off]");
  await appears(".day [data-do=record-on]");
  const stopped = readFileSync(today, "utf8");
  check("it stops at once, in the middle of a turn", JSON.parse(stopped.trim().split("\n").at(-1)).w, "off");
  await project(1);
  await w.line("done");
  await says(one, "Готово");
  await turn(one, "done", "Готово");
  await sleep(300);
  check("and nothing is written while it is off", readFileSync(today, "utf8") === stopped);
  await page();
  check("the page says that the days are not recorded, and still has the rest", [await said(".day [data-off]"), await has(".day [data-task='901']")], ["Дните не се записват.", true]);
  await w.picture("6-off");
  await w.click(".day [data-do=erase]");
  await w.click(".day [data-do=erase-no]");
  check("his no erases nothing", record().length, 4);
  await w.click(".day [data-do=erase]");
  await w.picture("7-erase");
  await w.click(".day [data-do=erase-yes]");
  await w.until(`document.querySelector(".day [data-said]")?.innerText==="Записаното е изтрито."`);
  check("nothing of any day is left, only the switch", record(), ["off"]);
  await w.click(".day [data-do=record-on]");
  await appears(".day [data-do=record-off]");
  await project(1);
  await turn(one, "done", "Готово");
  await page();
  await appears(row(one));
  check("from then on it is recorded again", await said(row(one)), "под минута, 1 ход");
  await w.size(720, 520);
  await w.picture("8-smallest");
  check("in the smallest window nothing goes out of it", await w.js(`document.documentElement.scrollWidth`), 720);
  await w.size();
  await closeAll();
});
