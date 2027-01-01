// A Codex other than the checked one, in the window: `npm run trial:other-codex`. Codex and Claude Code
// are played by the test client; which version its `codex.exe` says stands in `codex.version` beside it.
import { mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, family, left, open, place, prepare, sleep, standing, text, trial } from "./window.mjs";

const q = JSON.stringify;
const field = (name, value) => `input[name=${name}][value=${value}]`;
const LINE = "[data-what=other-codex]";
const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  mkdirSync(join(folders, "Проект 1"), { recursive: true });
  prepare(data, folders, programs);
  /** As an update does: the program is another file, and says another number. */
  const update = (version, day) => {
    writeFileSync(join(programs, "codex.version"), `${version}\n`);
    utimesSync(join(programs, "codex.exe"), day, day);
  };
  update("0.181.2", new Date("2026-12-01"));

  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const words = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const chosen = (way) => w.until(`document.querySelector(${q(field("way", way))})?.checked`);
  const agents = () => family(w.pid).filter((p) => /^(codex|claude|desk-codex-stand-in)\.exe$/.test(p.name));
  const updates = (client) => words(`[data-what=updates][data-client=${client}] [role=status]`);
  await w.click(`[data-tab="1"] .name`);

  console.log("A new session with another Codex");
  await w.click("[data-new=codex]");
  await appears(LINE);
  await chosen("terminal");
  check("it says which Codex it is and why a terminal", await words(`${LINE} span`), "Този Codex е 0.181.2. „Разговор“ е проверен само с 0.180, затова сесията е в терминал.");
  check("nothing runs", [agents(), await w.js(standing(1))], [[], "не е пусната · още няма разговор"]);
  await w.until(`document.querySelector("[data-what=updates]")?.innerText.includes("0.181.2")`);
  check("the line on the updates", await updates("codex"), "Codex 0.181.2. Тук не се обновява сам.");
  await w.picture("1-other-codex");

  console.log("A second one knows it at once");
  await w.click("[data-new=codex]");
  await w.until(`document.querySelector('[data-session="2"] [role=tab][aria-selected=true]')`);
  await appears(LINE);
  check("its way is the terminal", await w.js(`document.querySelector(${q(field("way", "terminal"))}).checked`));
  await w.click(`${LINE} [data-do=other-codex-read]`);
  await w.until(`!document.querySelector(${q(LINE)})`);
  await w.choose(1);
  check("the line of the other session stays", await has(LINE));

  console.log("„Разговор“ can still be chosen, and is refused as before");
  await w.click(field("way", "conversation"));
  await chosen("conversation");
  check("the line goes with the terminal", await has(LINE), false);
  // Longer than an answer for the version takes: his choice is not put right.
  await sleep(1500);
  check("his choice stays", await w.js(`document.querySelector(${q(field("way", "conversation"))}).checked`));

  console.log("Another client in the same tab, and back");
  await w.click(field("program", "claude-code"));
  await w.until(`document.querySelector("[data-what=updates]")?.dataset.client==="claude-code"`);
  check("of Claude Code no version is known, and it is not started for one", await updates("claude-code"), "Claude Code. Тук не се обновява сам.");
  await w.click(field("program", "codex"));
  await appears(LINE);
  await chosen("terminal");

  console.log("Updated while the window is open");
  update("0.180.3", new Date("2026-12-02"));
  await w.click("[data-new=codex]");
  await w.until(`document.querySelector('[data-session="3"] [role=tab][aria-selected=true]')`);
  await chosen("conversation");
  check("the next one is a conversation, without the line", await has(LINE), false);

  console.log("„Диагностика“");
  await w.click("#tab-overview");
  await w.click("#diagnostics");
  await w.until(`document.querySelectorAll("[data-what=updates]").length===2 && ![...document.querySelectorAll("[data-what=updates]")].some(p=>p.innerText.includes("пита се"))`);
  check("both programs with their versions", [await updates("claude-code"), await updates("codex")], ["Claude Code 9.8.7. Тук не се обновява сам.", "Codex 0.180.3. Тук не се обновява сам."]);
  await w.picture("2-diagnostics");
  const last = agents();
  await w.close();
  check("closed, and nothing is left", await left(last), []);
});
