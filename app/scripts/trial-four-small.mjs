// „←“ leads where one came from, the way of a new session is kept over a restart, and Ctrl+K finds pages,
// settings and commands: `npm run trial:four-small`. No session is started.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { check, open, place, prepare, text, trial } from "./window.mjs";

const q = JSON.stringify;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const name of ["Проект 1", "Проект 2"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const begin = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  let w = await begin();
  const appears = (s) => w.until(`document.querySelector(${q(s)})`);
  const goes = (s) => w.until(`!document.querySelector(${q(s)})`);
  const words = async (s) => (await w.js(text(s)))?.replace(/\s+/g, " ").trim();
  const keyboardOn = (s) => w.until(`document.activeElement?.matches(${q(s)})`);
  const project = (n) => w.until(`document.querySelector('[data-tab="${n}"] [role=tab]')?.ariaSelected==="true"`);
  const BACK = "#front [data-do=back]";
  /** By Ctrl+K and a word, as by hand: the first thing that it finds. */
  const find = async (word, first) => {
    await w.key("KeyK", "k", 75, 2);
    await appears("dialog [role=combobox]");
    await w.type(word);
    await w.until(`document.querySelector("#found [aria-selected=true] span")?.innerText.trim()===${q(first)}`);
    await w.key("Enter", "Enter", 13);
    // What was chosen may open a box of its own at once.
    await goes("dialog[open] [role=combobox]");
  };

  console.log("The way back");
  await w.click('[data-tab="2"] .name');
  for (const [word, name] of [["акаунти", "Акаунти"], ["диагностика", "Диагностика"], ["клавиши", "Клавиши"], ["лимити", "Лимити"]]) {
    await find(word, name);
    await appears(BACK);
    check(`„${name}“ says where it leads`, await words(BACK), "← Проект 2");
    if (word === "диагностика") await w.picture("1-back");
    await w.click(BACK);
    await project(2);
  }
  await find("тайни", "Тайни");
  await w.click(".secrets [data-do=servers]");
  await appears(".servers");
  check("from a page to a page", await words(BACK), "← Тайни");
  await w.click(BACK);
  await keyboardOn(".secrets [data-do=servers]");
  check("and the keyboard is on the button that led there", await words(BACK), "← Проект 2");
  await w.click(BACK);
  await project(2);

  await find("настройки проект 1", "Настройки на проекта");
  await appears('[data-project="1"] form');
  check("the settings too", await words('[data-project="1"] form [data-do=back]'), "← Проект 2");
  await w.picture("2-settings");
  await w.key("Escape", "Escape", 27);
  await project(2);
  check("Esc leads back from them", true);

  console.log("A command by its name");
  await find("нова идея", "Нова идея");
  await appears("dialog[open]");
  check("the box for an idea is there, and not the one of the choice", await w.js(`!!document.querySelector("dialog[open] [role=combobox]")`), false);
  await w.key("Escape", "Escape", 27);
  await goes("dialog[open]");
  const seen = `document.querySelectorAll(".sessions-row [data-session]").length`;
  const before = await w.js(seen);
  await find("нова сесия", "Нова сесия");
  await w.until(`${seen}===${before + 1}`);
  check("a new session from there", true);

  console.log("The way of a new session");
  const way = `document.querySelector("input[name=way]:checked")?.value`;
  await w.make("claude-personal", "conversation");
  await w.click("[data-new=claude-code]");
  await w.until(`${seen}===${before + 3}&&${way}`);
  check("the next one begins as the last was chosen", await w.js(way), "conversation");
  await w.picture("3-way");
  w.cross();
  await w.gone();
  w = await begin();
  await project(2);
  const now = await w.js(seen);
  await w.click("[data-new=claude-code]");
  await w.until(`${seen}===${now + 1}&&${way}`);
  check("also after a restart", await w.js(way), "conversation");
  w.cross();
  await w.gone();
});
