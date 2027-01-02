// Ctrl and +, - and 0 in a terminal and in a file: `npm run trial:letter-size`. The terminal is a real
// PowerShell, which is asked only how wide its window is. The keys are events made by this script.
//   node scripts/trial-letter-size.mjs [folder for pictures]
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, mayBeGone, open, place, prepare, screen, sleep, text, trial } from "./window.mjs";

const q = JSON.stringify;
const PLUS = ["Equal", ".", 187, 2];
const MINUS = ["Minus", "-", 189, 2];
const FIRST = ["Digit0", "0", 48, 2];

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const shop = join(folders, "Магазин");
  mkdirSync(shop, { recursive: true });
  const long = "Дълъг ред, който не се събира в редактора и минава на следващия. ".repeat(6);
  writeFileSync(join(shop, "бележка.md"), `# Бележка\n\n${long}\n\nКрай\n`);
  prepare(data, folders, programs);
  let w = await open(data);
  const size = (selector) => w.js(`parseFloat(getComputedStyle(document.querySelector(${q(selector)})).fontSize)`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const both = async () => [await size(".xterm-rows"), await size(".cm-content")];
  /** A number stands beside the beginning of its line, or how far from it. */
  const numbers = () => w.js(`(()=>{const n=[...document.querySelectorAll(".cm-lineNumbers .cm-gutterElement")].filter(e=>e.offsetHeight),l=[...document.querySelectorAll(".cm-line")];return [n.length===l.length,Math.max(...l.map((e,i)=>Math.abs(e.getBoundingClientRect().top-n[i].getBoundingClientRect().top)))<1.5]})()`);
  const begin = async () => {
    await w.click("nav [data-tab] .name");
    await appears('[data-path="бележка.md"]');
    await w.click('[data-path="бележка.md"]');
    await w.until(`document.querySelector(".cm-content")?.innerText.includes("Край")`);
    await w.click("[data-do=terminal]");
    await w.until(`${screen}.some(r=>r.startsWith("PS "))`);
  };

  /** PowerShell still runs, so the window asks. */
  const shut = async () => {
    w.cross();
    await w.until(`document.querySelector("dialog[aria-labelledby=closing]")`);
    await w.click("[data-do=close-all]").catch(mayBeGone);
    await w.gone();
  };

  check("the version stands at the foot of the menu", /^Версия \d+\.\d+\.\d+$/.test(await w.js(text("[data-what=program-version]"))));
  await begin();
  let asked = 0;
  const wide = async () => {
    await w.click(".terminal .xterm-screen");
    await w.line(`"wide=$($Host.UI.RawUI.WindowSize.Width) $(${++asked})"`);
    const row = `${screen}.find(r=>new RegExp("^wide=\\\\d+ ${asked}$").test(r))`;
    await w.until(row);
    return Number((await w.js(row)).match(/\d+/)[0]);
  };
  const [terminal, file] = await both();
  const before = await wide();
  for (let i = 0; i < 6; i++) await w.key(...PLUS);
  check("six presses in the terminal: three points, and the file is as it was", await both(), [terminal + 3, file]);
  await sleep(600);
  const now = await wide();
  check(`the program knows that there is room for fewer letters: ${before}, now ${now}`, now < before && now > before / 2);
  await w.picture("terminal-larger");

  await w.click(".cm-content");
  for (let i = 0; i < 4; i++) await w.key(...PLUS);
  await w.key("NumpadAdd", "+", 107, 2);
  check("five in the file: two points and a half, and the terminal stays", await both(), [terminal + 3, file + 2.5]);
  await sleep(200);
  check("the number of each line stands beside it", await numbers(), [true, true]);
  await w.picture("file-larger");
  await w.key("KeyV", "V", 86, 10);
  await appears(".page[role=document]");
  check("the page of the text has the same letters more", (await size(".page[role=document]")) > 15);
  await w.key("KeyV", "V", 86, 10);

  await shut();
  w = await open(data);
  await begin();
  check("both are so after the next start", await both(), [terminal + 3, file + 2.5]);
  check("the numbers of the lines too", await numbers(), [true, true]);

  await w.click(".cm-content");
  for (let i = 0; i < 60; i++) await w.key(...MINUS);
  check("there is a smallest size", (await both())[1], file - 4);
  await w.key(...FIRST);
  await w.click(".terminal .xterm-screen");
  await w.key(...FIRST);
  check("0 gives back the first size of each", await both(), [terminal, file]);
  await sleep(600);
  check("and the program its width", await wide(), before);
  await shut();
});
