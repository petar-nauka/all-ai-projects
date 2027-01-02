// The one menu in the true window: each place opens its page and is marked, a second press closes each menu, the
// low and the narrow window and the hidden column: `npm run trial:menu`. No session is started.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { check, open, place, prepare, trial } from "./window.mjs";

const q = JSON.stringify;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const name of ["Проект 1", "Проект 2"]) mkdirSync(join(folders, name), { recursive: true });
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const COLUMN = "#edge [data-what=menu]";
  const marked = () => w.js(`document.querySelector(${q(`${COLUMN} [aria-current=page]`)})?.id ?? null`);
  const all = (where) => w.js(`[...document.querySelectorAll(${q(`${where} button`)})].map((b)=>b.id)`);
  const menus = `document.querySelectorAll("[role=menu]:popover-open").length`;
  const inside = (where) => w.js(`[...document.querySelectorAll(${q(`${where} button`)})].every((e)=>{const b=e.getBoundingClientRect();return b.width>0&&b.left>=0&&b.right<=innerWidth&&b.top>=0&&b.bottom<=innerHeight})`);
  const PLACES = ["overview", "ideas", "day", "messages", "accounts", "models", "secrets", "servers", "settings", "help"];

  console.log("Each place of the menu");
  await w.size(1280, 860);
  await w.click("#tab-overview");
  await w.until(`document.querySelector(${q(COLUMN)})`);
  check("the column has them in order", await all(COLUMN), PLACES);
  for (const id of [...PLACES.slice(1), "overview"]) {
    await w.click(`${COLUMN} #${id}`);
    await w.until(`document.querySelector(${q(`${COLUMN} #${id}[aria-current=page]`)})`);
  }
  check("each opens its page and is marked, and the menu stays where it is", [await marked(), await all(COLUMN)], ["overview", PLACES]);
  await w.picture("1-column");

  console.log("A second press closes, and a third opens again");
  const thrice = async (name, selector) => {
    const seen = [];
    for (let i = 0; i < 3; i++) {
      await w.click(selector);
      seen.push(await w.js(menus));
    }
    check(name, seen, [1, 0, 1]);
    await w.key("Escape", "Escape", 27);
    await w.until(`${menus}===0`);
  };
  await thrice("„⋯“ in the row of a project", 'li[data-project="1"] [data-do=more]');
  await w.click('[data-tab="1"] .name');
  await thrice("„Заедно“", ".wide [data-do=together]");
  await w.size(1000, 620);
  await w.until(`document.querySelector("#more")`);
  await w.picture("2-low");
  await thrice("„Още“ in a low window", "#more");
  check("with Esc the keyboard is on it again", await w.js("document.activeElement?.id"), "more");
  await w.click("#more");
  await w.click("#edge input");
  check("a press in a field leaves the keyboard there", await w.js(`[${menus},document.activeElement?.matches("#edge input")]`), [0, true]);

  console.log("The narrow window, with the column over the page");
  await w.size(720, 860);
  const turn = "[data-do=edge]";
  const closed = `!document.querySelector("#edge")`;
  await w.until(closed);
  for (const [name, first, then] of [["another page", "ideas", "day"], ["the page that is open", "day", "day"], ["the other part of the open page", "ending", "day"]]) {
    await w.click(turn);
    await w.until(`document.querySelector(${q(COLUMN)})`);
    if (first === "ending") {
      await w.click(turn);
      await w.until(closed);
      await w.page("#ending");
      await w.click(turn);
    } else if (first !== then) {
      await w.click(`${COLUMN} #${first}`);
      await w.until(closed);
      await w.click(turn);
    }
    await w.click(`${COLUMN} #${then}`);
    await w.until(closed);
    check(`it closes: ${name}`, await w.js(`!!document.querySelector(".day")`));
  }

  console.log("With the column hidden");
  await w.size(1280, 860);
  await w.until(`document.querySelector("#edge")`);
  await w.click(turn);
  await w.until(closed);
  await w.click("#tab-overview");
  const ROW = "#front [data-what=menu]";
  await w.until(`document.querySelector(${q(ROW)})`);
  check("the menu is a row over „Общ преглед“, without a way to itself", await all(ROW), PLACES.slice(1));
  for (const wide of [1280, 720]) {
    await w.size(wide, 620);
    check(`at ${wide} each of them is seen`, await inside(ROW), true);
  }
  await w.picture("3-row");
  await w.size();
  w.cross();
  await w.gone();
});
