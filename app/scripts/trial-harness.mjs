// Project Harness in a project: `npm run trial:harness -- <folder for the pictures>`. The question over a new
// project, the list, the press that writes, the text for a session, the way back and „Не сега“ over two restarts.
// The dialog of Windows for a folder cannot be pressed here, so the small file says which projects were just added.
// „Върни назад“ is pressed only after every file was changed: what it takes goes to the Recycle Bin of the user.
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { check, mayBeGone, open, place, prepare, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const LINE = "[data-what=harness]";
const BOX = "dialog[data-what=harness-message]";
const CYRILLIC = /[Ѐ-ӿ]/;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  // In the order of the seed: by their names.
  const [SHOP, COURSE, SITE] = ["1 Магазин", "2 Курс", "3 Сайт"];
  for (const name of [SHOP, COURSE, SITE]) mkdirSync(join(folders, name), { recursive: true });
  writeFileSync(join(folders, SHOP, "бележки.md"), "мои\n");
  writeFileSync(join(folders, SITE, "CLAUDE.md"), "# Мои правила\n");
  // The check of the harness would load this one in the place of the `json` of Python.
  mkdirSync(join(folders, COURSE, "checks"));
  for (const name of ["checks/json.py", "GEMINI.md"]) writeFileSync(join(folders, COURSE, name), "чуждо\n");
  prepare(data, folders, programs);
  writeFileSync(join(data, "profiles/claude-personal/received.txt"), "");
  const small = join(data, "project-harness.json");
  const kept = () => JSON.parse(readFileSync(small, "utf8"));
  writeFileSync(small, JSON.stringify({ form: 1, silent: false, asked: { 1: 2, 3: 2 }, made: {} }));
  const received = () => readFileSync(join(data, "profiles/claude-personal/received.txt"), "utf8");
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = (more = {}) => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, ...more });
  /** Every file of a project, from its folder. */
  const files = (name, all = folders) => readdirSync(join(all, name), { recursive: true, withFileTypes: true }).filter((one) => one.isFile()).map((one) => relative(join(all, name), join(one.parentPath, one.name)).replaceAll("\\", "/")).sort();

  let w = await begin();
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const has = (s) => w.js(`!!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const act = async (what) => w.click(`${LINE} [data-do=${what}]`);
  const project = async (id) => {
    await w.click(`[data-tab="${id}"] .name`);
    await appears(`[data-tab="${id}"].front`);
  };
  const stage = (what) => appears(`${LINE}[data-stage=${what}]`);
  const both = async (name) => (await w.picture(name), await w.picture(`${name}-dark`, true));
  const leave = async () => {
    w.cross();
    const closing = "dialog[aria-labelledby=closing] [data-do=close-all]";
    if ((await Promise.race([w.gone().then(() => "gone", () => "asks"), appears(closing).then(() => "asks", () => "gone")])) === "gone") return;
    await w.click(closing).catch(mayBeGone);
    await w.gone();
  };

  /** The right button of the mouse on a project at the left. */
  const menuOf = async (id) => {
    const [x, y] = await w.js(`(()=>{const b=document.querySelector('#edge [data-project="${id}"]').getBoundingClientRect();return [b.x+b.width/2,b.y+b.height/2]})()`);
    for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", buttons: type === "mousePressed" ? 2 : 0, clickCount: 1 });
  };

  console.log("1. The question over a new project");
  await project(1);
  await stage("asked");
  check("it names the project, and says what this is", (await words(LINE)).startsWith(`Да подредя ли „${SHOP}“ по Project Harness? Няколко файла`));
  await both("1-asked");
  await project(2);
  check("nothing over a project that was there before", await has(LINE), false);
  await project(1);
  await stage("asked");

  console.log("2. The list");
  await act("harness-see");
  await stage("offer");
  await appears(`${LINE} [data-do=harness-write]`);
  check("the small one is chosen, and has the keyboard", await w.js(`[document.activeElement.name, document.activeElement.value, document.activeElement.checked]`), ["harness-level", "1", true]);
  check("three levels with their files", (await words(`${LINE} fieldset`)).match(/\d+ файла/g), ["13 файла", "24 файла", "37 файла"]);
  check("the button says how many", await words(`${LINE} [data-do=harness-write]`), "Запиши 13 файла");
  check("there is no Python on the PATH of this window, and it says so", (await words(LINE)).includes("Python не е намерен"));
  check("what runs a command is said in its row", (await words(`${LINE} [data-file=".claude/settings.json"]`)).includes("пуска команда при всяко начало на сесия на Claude Code"));
  await w.click(`${LINE} input[name=harness-owner]`);
  await w.type("Мира");
  await w.click(`${LINE} [data-file="AGENTS.md"] [data-do=harness-text]`);
  await appears(`${LINE} [data-file="AGENTS.md"] pre`);
  const shown = await w.js(`document.querySelector(${q(`${LINE} [data-file="AGENTS.md"] pre`)}).textContent`);
  check("the text has the name in it, and not the path of the folder", [shown.includes("Owner: Мира."), shown.includes("{absolute path}"), shown.includes(folders)], [true, true, false]);
  await both("2-list");
  await w.click(`${LINE} [data-file="AGENTS.md"] [data-do=harness-text]`);
  await w.click(`${LINE} input[name=harness-level][value="2"]`);
  await w.until(`document.querySelector(${q(`${LINE} [data-do=harness-write]`)})?.innerText.includes("24")`);
  await w.click(`${LINE} input[name=harness-level][value="1"]`);
  await w.until(`document.querySelector(${q(`${LINE} [data-do=harness-write]`)})?.innerText.includes("13")`);
  check("so far nothing is written", [files(SHOP), kept().made], [["бележки.md"], {}]);

  console.log("3. The press");
  await act("harness-write");
  await stage("written");
  check("it says how many, and what waits", await words(`${LINE} [role=status]`), "Записани са 13 файла. 8 места в AGENTS.md чакат отговори, които програмата не знае.");
  const now = files(SHOP);
  check("thirteen files and his own", [now.length, now.includes(".claude/settings.json"), readFileSync(join(folders, SHOP, "бележки.md"), "utf8")], [14, true, "мои\n"]);
  check("the entry is what was shown", readFileSync(join(folders, SHOP, "AGENTS.md"), "utf8"), shown);
  check("the way back is kept, and the question is over", [kept().made[1].files.length, Object.keys(kept().asked)], [13, ["3"]]);
  await both("3-written");

  console.log("4. The text for a session");
  await act("harness-fill");
  await appears(BOX);
  check("nobody to give it to: it says so", [(await words(BOX)).includes("В този проект няма пусната сесия"), await w.js(`document.querySelector(${q(`${BOX} [data-do=harness-give]`)}).disabled`)], [true, true]);
  await w.click(`${BOX} [data-do=cancel]`);
  await goes(BOX);
  const one = await w.make("claude-personal", "terminal");
  await w.click("article [data-do=start]");
  await w.until(`${standing(one)}.startsWith("пусната")`);
  await w.until(`document.querySelector(".xterm-rows")?.innerText.includes("[takes a paste]")`);
  check("the line stays over the session", await has(`${LINE}[data-stage=written]`));
  await act("harness-fill");
  await appears(BOX);
  const message = await w.js(`document.querySelector(${q(`${BOX} blockquote`)}).textContent`);
  await both("4-for-a-session");
  await w.click(`${BOX} [data-do=harness-give]`);
  await goes(BOX);
  for (let i = 0; i < 100 && !received().includes("checks/check.py"); i++) await new Promise((r) => setTimeout(r, 50));
  const got = received().replace(/\x1b\[20[01]~/g, "");
  check("the session has the text, whole and once, and no Enter", [got.split(message).length - 1, /[\r\n]/.test(got)], [1, false]);

  console.log("5. The way back, when he has changed them all");
  // One is changed first, so it asks before it takes. Then all the others, so nothing goes to the real bin.
  writeFileSync(join(folders, SHOP, "AGENTS.md"), "мое\n");
  await act("harness-back");
  await stage("returning");
  check("what stays is said before anything goes", [(await words(`${LINE} [role=status]`)).startsWith("В Кошчето ще отидат 12 файла."), await words(`${LINE} [data-stayed]`), files(SHOP).length], [true, "AGENTS.md променен е след това", 14]);
  await both("5-before-back");
  for (const name of now.filter((name) => name !== "бележки.md")) writeFileSync(join(folders, SHOP, name), "мое\n");
  await act("harness-back-anyway");
  await stage("back");
  check("nothing goes to the bin, and each one that stays is named with why", [(await words(LINE)).startsWith("Нищо не е преместено в Кошчето."), await w.js(`document.querySelectorAll(${q(`${LINE} [data-stayed]`)}).length`), (await words(`${LINE} [data-stayed="NOW.md"]`))], [true, 13, "NOW.md променен е след това"]);
  check("they are as he left them", files(SHOP).filter((name) => name !== "бележки.md").every((name) => readFileSync(join(folders, SHOP, name), "utf8") === "мое\n"));
  await both("5-back");
  await act("harness-off");
  await goes(LINE);

  console.log("6. A project with its own instructions");
  await project(3);
  await stage("asked");
  check("it names them, and offers only a plan", [(await words(LINE)).startsWith(`„${SITE}“ вече има свои указания (CLAUDE.md).`), await has(`${LINE} [data-do=harness-see]`), await has(`${LINE} [data-do=harness-plan]`)], [true, false, true]);
  await act("harness-plan");
  await appears(BOX);
  const copy = join(data, "project-harness-0.4.0");
  check("the text leads to a copy that is there", [(await words(BOX)).includes(copy), existsSync(join(copy, "SKILL.md"))], [true, true]);
  await both("6-its-own");
  await w.click(`${BOX} [data-do=cancel]`);
  await goes(BOX);
  check("nothing is written there", files(SITE), ["CLAUDE.md"]);
  await act("harness-not-now");
  await goes(LINE);
  await leave();

  console.log("7. „Не сега“ over two starts");
  w = await begin();
  await project(3);
  await stage("asked");
  check("the next start asks once more", kept().asked, { 3: 1 });
  await act("harness-not-now");
  await goes(LINE);
  await leave();
  check("and then it is silent", kept().asked, {});

  console.log("8. From the menu, in English");
  w = await begin();
  await project(3);
  await project(2);
  check("no question over any of them", await has(LINE), false);
  if (!(await has("#edge"))) await w.click("nav [data-do=edge]");
  await appears(`#edge [data-project="2"]`);
  await menuOf(2);
  await appears("#edge [data-menu=harness]");
  await both("7-menu");
  await w.click("#edge [data-menu=harness]");
  await stage("menu");
  await appears(`${LINE} [data-do=harness-plan]`);
  const said = await words(LINE);
  check("where the check would run something foreign nothing is offered but a plan, and it says by what", [said.includes("checks/json.py"), said.includes("нищо не се записва"), await has(`${LINE} [data-do=harness-write]`)], [true, true, false]);
  await both("7-foreign");
  await act("harness-off");
  await goes(LINE);
  check("and nothing is written by looking", files(COURSE), ["GEMINI.md", "checks/json.py"]);
  // Not `rmSync`: in Node 24 it leaves a file whose path is not in Latin letters, without a word.
  unlinkSync(join(folders, COURSE, "checks/json.py"));
  await menuOf(2);
  await appears("#edge [data-menu=harness]");
  await w.click("#edge [data-menu=harness]");
  await appears(`${LINE} [data-do=harness-write]`);
  check("without it the list comes, although it was never asked about", await words(`${LINE} [data-do=harness-write]`), "Запиши 13 файла");
  check("the other instructions are named, and what .gitignore will keep out", [(await words(LINE)).includes("GEMINI.md"), (await words(`${LINE} [data-file=".gitignore"]`)).includes("inbox/")], [true, true]);
  await act("harness-off");
  await goes(LINE);
  check("nor by looking at the list", files(COURSE), ["GEMINI.md"]);
  await leave();

  console.log("9. In English");
  const other = join(place, "data-en"), english = join(place, "Projects");
  mkdirSync(join(english, "Shop"), { recursive: true });
  prepare(other, english, programs);
  // There is data already, so the language of a first start is not asked for.
  writeFileSync(join(other, "language.txt"), "en");
  writeFileSync(join(other, "project-harness.json"), JSON.stringify({ form: 1, silent: false, asked: { 1: 2 }, made: {} }));
  w = await open(other, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  await project(1);
  await stage("asked");
  const read = async (name) => {
    await both(name);
    check(`${name}: no Bulgarian letter`, CYRILLIC.test(await words(LINE)), false);
  };
  await read("8-asked-en");
  await act("harness-see");
  await appears(`${LINE} [data-do=harness-write]`);
  await w.click(`${LINE} details summary`);
  await read("9-list-en");
  await act("harness-write");
  await stage("written");
  await read("10-written-en");
  // check.py is as the harness has it: it knows how files are named in Bulgarian too.
  check("the files of a folder in English have no Bulgarian either", files("Shop", english).filter((name) => name !== "checks/check.py" && CYRILLIC.test(readFileSync(join(english, "Shop", name), "utf8"))), []);
  check("without a name it says „Owner“", readFileSync(join(english, "Shop/AGENTS.md"), "utf8").includes("Owner: Owner."));

  console.log("10. As if the computer had stopped after two files");
  await act("harness-off");
  await goes(LINE);
  for (const name of files("Shop", english)) if (!["AGENTS.md", "CLAUDE.md"].includes(name)) rmSync(join(english, "Shop", name));
  if (!(await has("#edge"))) await w.click("nav [data-do=edge]");
  await appears(`#edge [data-project="1"]`);
  await menuOf(1);
  await appears("#edge [data-menu=harness]");
  await w.click("#edge [data-menu=harness]");
  await stage("menu");
  await appears(`${LINE} [data-do=harness-back]`);
  // Not pressed: the two would go to the real bin.
  check("the way back is offered, and the files do not pass for his own", [(await words(LINE)).includes("2 files from the app are there"), await has(`${LINE} [data-do=harness-plan]`)], [true, false]);
  await read("11-unfinished-en");
  await leave();
});
