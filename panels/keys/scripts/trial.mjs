// Works in the built trial window as a person would. The window stands beside the screens and does
// not take the keyboard; every key is an event made by this script, none comes from Windows.
//   npm run trial -- [--seen] [folder for pictures]
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { contrast, SEVEN_THEMES, wear } from "../../files/scripts/looks.mjs";
import { colours, THEMES } from "../../terminal/scripts/colours.mjs";
import { COMMANDS } from "../src/commands.ts";
import { SIGNS } from "./signs.mjs";
import { checks } from "../../terminal/scripts/wait.mjs";
import { leftOver, onScreen, open } from "./window.mjs";

const seen = process.argv.includes("--seen") && onScreen("the window in sight, asked for with --seen");
const pictures = process.argv.slice(2).find((a) => !a.startsWith("--"));
if (pictures) mkdirSync(pictures, { recursive: true });
const all = checks();
const { check, after } = all;
const part = (name) => console.log(`\n${name}`);
const q = JSON.stringify;

let w = await open(pictures && resolve(pictures), { seen });
const js = (what) => w.js(what);
const key = (...all) => w.key(...all);
const text = (selector) => js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim() ?? null`);
const has = (selector) => js(`!!document.querySelector(${q(selector)})`);
const row = (id, what = "") => `[data-command="${id}"] ${what}`.trim();
const press = (id, what) => w.click(row(id, `[data-do=${what}]`));
const keyAt = (id) => text(row(id, "[data-key]"));
const news = () => text("[data-news]");
const heard = () => js(`document.querySelector("#heard").innerText`);
const times = () => js(`Number(document.querySelector("#heard").dataset.times)`);
const kept = () => js(`made.read()`);
const rows = () => js(`[...document.querySelectorAll("[data-command]")].map(e=>e.dataset.command)`);
const box = (selector, on) => js(`(()=>{const e=document.querySelector(${q(selector)});if(e.checked!==${on})e.click()})()`);
const choose = (selector, value) => js(`(()=>{const e=document.querySelector(${q(selector)});e.value=${q(value)};e.dispatchEvent(new Event("change",{bubbles:true}))})()`).then(w.drawn);
/** What one press makes the window say, or nothing. `key` comes back after the page has heard it. */
async function says(which, letter) {
  const before = await times();
  await key(which, letter);
  return (await times()) > before ? heard() : null;
}
/** The same as a check: pressed once, then asked. */
async function hears(what, press, expected) {
  const before = await times();
  await key(...press);
  const said = async () => ((await times()) > before ? heard() : null);
  if (expected === null) await after(what, w.drawn, said, null);
  else await check(what, said, expected);
}
const use = (value) => js(`made.use(${value})`).then(w.drawn);
const fresh = () => js(`localStorage.removeItem("desk-trial-keys")`).then(() => use("{}"));
const change = async (id, which, letter) => {
  await press(id, "change");
  await key(which, letter);
};

try {
  // Whoever works on the computer keeps the keyboard.
  const front = () => execFileSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", join(import.meta.dirname, "real.ps1")], { input: `front ${w.pid}\n`, encoding: "utf8" });
  if (!seen) check("the window did not take the keyboard of Windows", front().startsWith("False"));
  part("The page");
  await check("every command of the program", () => rows(), COMMANDS.map((c) => c.id));
  await check("the groups", () => js(`[...document.querySelectorAll("h3")].map(e=>e.textContent)`), ["Прозорец", "Сесии", "Файлове", "Проекти", "Разговори"]);
  await check("a row has its name, its place, its key and two buttons", () => text(row("sessions.new")), "Нова сесия навсякъде Ctrl+Shift+N Смени Махни клавиша");
  await check("nothing to return yet", async () => [await js(`document.querySelector("[data-do=all]").disabled`), await has("[data-do=first]")], [true, false]);
  await check("its heading, and the way back to where he came from", async () => [await text(".keys h1"), await text("[data-do=back]")], ["Клавиши", "← Общ преглед"]);
  await w.click("[data-do=back]");
  await check("which the window takes", heard, "назад");
  await w.picture("01-page-light");

  part("Which command a press means");
  await hears("Ctrl+Shift+N", ["Ctrl+Shift+KeyN"], "Нова сесия (Ctrl+Shift+N)");
  await hears("the same place with a Bulgarian letter", ["Ctrl+Shift+KeyN", "Х"], "Нова сесия (Ctrl+Shift+N)");
  await hears("another place that writes N", ["Ctrl+Shift+KeyG", "N"], null);
  await hears("Ctrl+K", ["Ctrl+KeyK", "к"], "Бърз избор на проект или сесия (Ctrl+K)");
  await box("#terminal", true);
  await hears("Ctrl+K over a terminal is not for the window", ["Ctrl+KeyK"], null);
  await hears("Ctrl+Shift+N over a terminal is", ["Ctrl+Shift+KeyN"], "Нова сесия (Ctrl+Shift+N)");
  await box("#terminal", false);
  await hears("F2 with the keyboard nowhere", ["F2"], null);
  await choose("#panel", "tree");
  await hears("F2 in the tree", ["F2"], "Преименувай файл или папка (F2)");
  await choose("#panel", "projects");
  await hears("F2 in the list of projects", ["F2"], "Преименувай групата (F2)");
  await choose("#panel", "");
  await js(`document.querySelector("#line").focus()`);
  for (const letter of ["д", "е"]) await key("KeyD", letter);
  await check("writing in a line is writing", () => js(`document.querySelector("#line").value`), "де");

  part("A change and its use, as the user will try it");
  // One that came to the window after the page, as a panel that is opened later does.
  await js(`window.late=[];window.addEventListener("keydown",e=>late.push(e.code),true)`);
  await press("sessions.new", "change");
  await check("the page asks for the key", () => text(row("sessions.new", "[data-asks=key]")), "… Натисни новия клавиш. Esc отказва. Откажи");
  const before = await times();
  await w.send("Input.dispatchKeyEvent", { type: "rawKeyDown", modifiers: 2, code: "ControlLeft", key: "Control", windowsVirtualKeyCode: 17 });
  await w.send("Input.dispatchKeyEvent", { type: "rawKeyDown", modifiers: 10, code: "ShiftLeft", key: "Shift", windowsVirtualKeyCode: 16 });
  await check("what is held is shown while it is held", () => text("[data-held]"), "Ctrl+Shift+");
  await w.picture("02-change-light");
  await key("Ctrl+Shift+KeyG", "Г", 6, async () => {
    await check("the new key is shown and taken", async () => [await keyAt("sessions.new"), await news()], ["Ctrl+Shift+G", "„Нова сесия“ вече е на Ctrl+Shift+G."]);
  });
  await check("the press that gave the key, and its repeats, were no command", () => times(), before);
  await check("and nothing else on the page saw a key meanwhile", () => js(`late`), []);
  await hears("Ctrl+Shift+G now says it", ["Ctrl+Shift+KeyG"], "Нова сесия (Ctrl+Shift+G)");
  await hears("with a Bulgarian letter too", ["Ctrl+Shift+KeyG", "Г"], "Нова сесия (Ctrl+Shift+G)");
  await hears("Ctrl+Shift+N no longer does", ["Ctrl+Shift+KeyN"], null);
  await check("the title of a button follows", () => text("#title"), "Нова сесия (Ctrl+Shift+G)");
  await check("only the difference is kept", () => kept(), { "sessions.new": "Ctrl+Shift+KeyG" });
  await check("the keyboard is back on the button", () => js(`document.activeElement.dataset.do`), "change");

  part("Giving up");
  await press("sessions.new", "change");
  await hears("the old key says nothing while the page waits", ["Ctrl+Shift+KeyJ"], null);
  await w.click(row("sessions.new", "[data-do=cancel]"));
  await change("sessions.new", "Escape");
  await check("Esc leaves the old key", async () => [await keyAt("sessions.new"), await has("[data-asks]")], ["Ctrl+Shift+G", false]);
  await press("sessions.new", "change");
  await w.click("#title");
  await check("a press of the mouse elsewhere gives up", () => has("[data-asks]"), false);
  await hears("and the commands are heard again", ["Ctrl+Shift+KeyG"], "Нова сесия (Ctrl+Shift+G)");

  part("What is refused");
  await fresh();
  for (const [id, which, why] of [
    ["files.save", "KeyG", /нужен е за писане/],
    ["files.save", "Shift+KeyG", /нужен е за писане/],
    ["files.save", "Alt+F4", /затваря прозореца/],
    ["files.save", "Ctrl+KeyC", /навсякъде копира/],
    ["files.save", "Win+KeyE", /за самия Windows/],
    ["sessions.new", "Ctrl+KeyC", /копира/],
    ["sessions.new", "Ctrl+KeyV", /поставя/],
    ["sessions.new", "Ctrl+Shift+KeyV", /в терминала поставя/],
    ["sessions.new", "Ctrl+KeyD", /нужен е на програмите в терминала/],
    ["sessions.new", "Alt+KeyV", /за програмата в терминала/],
    ["sessions.new", "Alt+Period", /за програмата в терминала/],
  ]) {
    const old = await keyAt(id);
    await change(id, which);
    await w.until(`!!document.querySelector("[data-refused]")`);
    const said = await text("[data-refused]");
    await check(`${which} for „${id}“: ${said}`, async () => [why.test(said ?? ""), await keyAt(id), await has(row(id, "[data-asks=key]"))], [true, old, true]);
    if (which === "Alt+Period") await w.picture("04-refused-light");
    await key("Escape");
  }
  await press("sessions.new", "change");
  await js(`window.dispatchEvent(new KeyboardEvent("keydown",{code:"KeyE",key:"€",ctrlKey:true,altKey:true,modifierAltGraph:true,bubbles:true,cancelable:true}))`);
  await check("the right Alt that writes signs", () => text("[data-refused]"), "С десния Alt се пишат знаци. Ползвай левия.");
  await key("Ctrl+Shift+KeyG");
  await check("after a refusal the next key is taken", () => keyAt("sessions.new"), "Ctrl+Shift+G");
  await change("files.save", "Alt+KeyG");
  await check("Alt and a letter for a command that is not for a terminal", () => keyAt("files.save"), "Alt+G");
  await check("nothing refused was kept", () => kept(), { "sessions.new": "Ctrl+Shift+KeyG", "files.save": "Alt+KeyG" });

  part("A key that another command has");
  await fresh();
  await change("files.save", "Ctrl+KeyK");
  const QUESTION = "Ctrl+K е на „Бърз избор на проект или сесия“. Да го взема ли за „Запиши файла“? Другата остава без клавиш.";
  await check("it is named and nothing has changed", async () => [await text(row("files.save", "[data-asks=taken] p")), await keyAt("files.save"), await keyAt("window.quick"), await kept()], [QUESTION, "Ctrl+S", "Ctrl+K", {}]);
  await w.picture("03-taken-light");
  await key("Escape");
  await check("Esc gives up", async () => [await has("[data-asks]"), await keyAt("files.save")], [false, "Ctrl+S"]);
  await change("files.save", "Ctrl+KeyK");
  await w.click(row("files.save", "[data-do=take]"));
  await check("taken on a second word", async () => [await keyAt("files.save"), await keyAt("window.quick"), await news()], ["Ctrl+K", "няма клавиш", "„Запиши файла“ вече е на Ctrl+K. „Бърз избор на проект или сесия“ остана без клавиш."]);
  await hears("and heard as the new one", ["Ctrl+KeyK"], "Запиши файла (Ctrl+K)");
  await change("tree.delete", "F2");
  await check("two commands of one panel do not share", () => text("[data-asks=taken] p"), "F2 е на „Преименувай файл или папка“. Да го взема ли за „Изтрий файл или папка“? Другата остава без клавиш.");
  await key("Escape");
  await change("codex.earlier", "F2");
  await check("two panels may", async () => [await keyAt("codex.earlier"), await keyAt("tree.rename")], ["F2", "F2"]);

  part("The returns");
  await press("window.quick", "first");
  await check("the first key, when another has it, asks", () => text("[data-asks=taken] p"), "Ctrl+K е на „Запиши файла“. Да го взема ли за „Бърз избор на проект или сесия“? Другата остава без клавиш.");
  await w.click("[data-do=take]");
  await check("and comes back", async () => [await keyAt("window.quick"), await keyAt("files.save"), await has(row("window.quick", "[data-do=first]"))], ["Ctrl+K", "няма клавиш", false]);
  await press("files.save", "first");
  await check("a free one comes back at once", () => keyAt("files.save"), "Ctrl+S");
  await press("files.open", "remove");
  let said = await says("Ctrl+KeyP");
  await check("a key that is taken off", async () => [await keyAt("files.open"), said, await kept()], ["няма клавиш", null, { "codex.earlier": "F2", "files.open": null }]);
  await w.click("[data-do=all]");
  await check("the return of all asks, and says how many", () => text("dialog"), "Да върна ли всички първоначални клавиши? Ще се сменят 2 клавиша. Твоите промени се губят. Върни всички Откажи");
  await w.click("[data-do=cancel-all]");
  await check("giving up changes nothing", () => kept(), { "codex.earlier": "F2", "files.open": null });
  await w.click("[data-do=all]");
  await w.click("[data-do=all-now]");
  await check("all are the first again", async () => [await kept(), await keyAt("files.open"), await keyAt("codex.earlier"), await js(`document.querySelector("[data-do=all]").disabled`)], [{}, "Ctrl+P", "Ctrl+H", true]);

  part("The search");
  await w.type("[data-field=search]", "сесия");
  await check("by words", async () => [(await rows()).includes("sessions.new"), (await rows()).includes("files.save"), await news()], [true, false, `Намерени: ${(await rows()).length} от ${COMMANDS.length}`]);
  await w.type("[data-field=search]", "ctrl+shift+n");
  await check("by a key that is written", () => rows(), ["sessions.new"]);
  await change("sessions.new", "Ctrl+Shift+KeyG");
  await check("the changed row stays in sight", async () => [await rows(), await keyAt("sessions.new")], [["sessions.new"], "Ctrl+Shift+G"]);
  await w.click("[data-do=clear]");
  await check("cleared", async () => (await rows()).length, COMMANDS.length);
  await w.click("[data-do=by-key]");
  await key("F2");
  await check("by a key that is pressed", async () => [await rows(), await text("[data-by]")], [["tree.rename", "projects.rename"], "F2"]);
  await w.click("[data-do=by-key]");
  await key("F9");
  await check("a key of nobody", async () => [await rows(), await news()], [[], "Никоя команда не е на F9."]);
  await w.click("[data-do=clear]");
  await w.type("[data-field=search]", "няма такава");
  await check("words of nobody", () => news(), "Няма такава команда.");
  await w.click("[data-do=clear]");

  part("What was kept, with another list");
  await choose("#list", "newer");
  await check("a new command whose first key is taken has none, and says who has it", async () => [await keyAt("window.table"), await text(row("window.table", "[data-missing]")), await keyAt("sessions.new")], ["няма клавиш", "Първоначалният му клавиш Ctrl+Shift+G е на „Нова сесия“.", "Ctrl+Shift+G"]);
  await hears("the key is still the user's", ["Ctrl+Shift+KeyG"], "Нова сесия (Ctrl+Shift+G)");
  await press("sessions.new", "first");
  await check("the new command gets it when it is free", async () => [await keyAt("window.table"), await news()], ["Ctrl+Shift+G", "„Нова сесия“ вече е на Ctrl+Shift+N. „Обща маса (измислена нова команда)“ пак е на Ctrl+Shift+G."]);
  await choose("#list", "today");
  await change("sessions.menu", "F6");
  await choose("#list", "newer");
  await change("files.save", "F6");
  await check("the key of a command that is gone is free", async () => [await has(row("sessions.menu")), await keyAt("files.save")], [false, "F6"]);
  await check("its line stays in the value", () => kept(), { "sessions.menu": "F6", "files.save": "F6" });
  await choose("#list", "today");
  await check("in the older program again one of the two has it, and the other says who", async () => [await keyAt("sessions.menu"), await keyAt("files.save"), await text(row("files.save", "[data-missing]"))], ["F6", "няма клавиш", "Избраният клавиш F6 е на „Меню на сесията“."]);
  await use(`{"sessions.new":"Ctrl+KeyC","files.save":7}`);
  said = await says("Ctrl+KeyC");
  await check("a kept key that may not be used is not", async () => [await keyAt("sessions.new"), await keyAt("files.save"), said, /^Избраният преди/.test(await text(row("sessions.new", "[data-missing]")))], ["Ctrl+Shift+N", "Ctrl+S", null, true]);

  part("A record that does not succeed");
  await fresh();
  await box("#fails", true);
  await change("sessions.new", "Ctrl+Shift+KeyG");
  await check("it is said, and the old key stays", async () => [await text("[data-problem]"), await keyAt("sessions.new"), await news()], ["Промяната не е запазена: дискът не отговаря (нагласено в пробата)", "Ctrl+Shift+N", ""]);
  await box("#fails", false);

  part("What was kept cannot be read");
  await fresh();
  await change("files.preview", "F7");
  await box("#broken", true);
  await check("it is said, with the reason", () => text("[data-broken]"), "Запазените клавиши не могат да се прочетат, затова сега важат първоначалните. Краят му липсва (нагласено в пробата). Старият запис стои непроменен. Докато е така, клавиш не може да се смени. Остави го настрана и започни отначало");
  await check("no key can be changed over it", () => js(`[...document.querySelectorAll(".keys .list button, .keys [data-do=all]")].filter(e=>!e.disabled).length`), 0);
  await check("the page shows the first keys", async () => [await keyAt("files.preview"), await has("[data-do=first]")], ["Ctrl+Shift+V", false]);
  await hears("and they work", ["Ctrl+Shift+KeyN"], "Нова сесия (Ctrl+Shift+N)");
  await box("#fails", true);
  await w.click("[data-do=aside]");
  await check("a refusal is said, and nothing has changed", async () => [await text("[data-problem]"), await has("[data-broken]")], ["Старият запис не е преместен: дискът не отговаря (нагласено в пробата)", true]);
  await box("#fails", false);
  await w.click("[data-do=aside]");
  await check("put aside, and keys can be changed", async () => [await heard(), await has("[data-broken]"), await has("[data-problem]")], ["повреденото е настрана", false, false]);
  await change("sessions.new", "Ctrl+Shift+KeyG");
  await check("again", () => keyAt("sessions.new"), "Ctrl+Shift+G");
  await fresh();

  part("With the keyboard alone");
  await js(`document.querySelector(${q(row("sessions.new", "[data-do=change]"))}).focus()`);
  await key("Enter", undefined, 4);
  await check("Enter that is held only opens", () => has("[data-asks=key]"), true);
  await key("Ctrl+KeyJ");
  await key("Ctrl+Shift+KeyM", undefined, 3);
  await check("the keyboard goes to the answer", () => js(`document.activeElement.dataset.do`), "take");
  await key("Enter");
  await check("and Enter gives it", async () => [await keyAt("sessions.new"), await keyAt("sessions.menu")], ["Ctrl+Shift+M", "няма клавиш"]);
  await change("files.save", "Ctrl+Shift+Enter");
  await check("a key with Enter presses nothing on the way", async () => [await keyAt("files.save"), await has("[data-asks]")], ["Ctrl+Shift+Enter", false]);

  part("The look");
  const c = colours(w, check);
  for (const [look, theme] of THEMES) {
    await c.choose(look, theme);
    await c.have("the page", look, theme, [[".keys ul", "backgroundColor", "card"], [".keys", "color", "text"], ["small", "color", "soft"], ["kbd[data-key]", "backgroundColor", "field"], ["kbd[data-key]", "color", "on-field"]]);
  }
  const f = forms(w, check, c.choose, ".keys", SIGNS);
  await fresh();
  await f.place("the page with nothing changed");
  await w.type("[data-field=search]", "сесия");
  await f.place("the page with a search");
  await w.click("[data-do=clear]");
  await change("files.open", "Ctrl+KeyK");
  await f.place("a key that another has");
  await key("Escape");
  // With nothing changed the button is off and no question comes.
  await change("files.open", "Ctrl+Shift+KeyG");
  await w.click("[data-do=all]");
  await w.until(`!!document.querySelector("dialog[open]")`);
  await f.place("the return of all");
  await key("Escape");
  await w.until(`!document.querySelector("dialog[open]")`);
  console.log(`     ${f.told()}`);

  part("The seven other looks");
  /** Each state of the page once: what is written there, and where it stands. */
  const states = async (look) => {
    await fresh();
    await change("files.preview", "F7");
    await look("page");
    await w.click("[data-do=by-key]");
    await look("search");
    await key("Escape");
    await change("window.overview", "Ctrl+KeyC");
    await w.until(`!!document.querySelector("[data-refused]")`);
    await look("refused");
    await key("Escape");
    await change("files.save", "Ctrl+KeyK");
    await w.until(`!!document.querySelector("[data-asks=taken]")`);
    await look("taken");
    await key("Escape");
    await w.click("[data-do=all]");
    await w.until(`!!document.querySelector("dialog[open]")`);
    await look("all", "dialog");
    await key("Escape");
    await w.until(`!document.querySelector("dialog[open]")`);
    await box("#broken", true);
    await w.until(`!!document.querySelector("[data-broken]")`);
    await look("broken");
    await box("#broken", false);
  };
  /** What goes out of the page, or out of its own button or key. */
  const out = (inside) => js(`(()=>{const p=document.querySelector(${q(inside)}),b=p.getBoundingClientRect();return [...p.querySelectorAll("button,kbd,p,h1,h3,input,.name,ul")].filter(e=>e.checkVisibility()&&(e.getBoundingClientRect().right>b.right+0.5||e.getBoundingClientRect().left<b.left-0.5||e.matches("button,kbd")&&e.scrollWidth>e.clientWidth+1)).map(e=>e.innerText||e.tagName)})()`);
  const wrong = [];
  const narrow = [];
  let least = 99;
  let read = 0;
  const looked = (name) => async (state, inside = ".keys") => {
    const [[words, which], [signs, sign], seen] = await js(contrast(inside, "[data-control=sign]"));
    const goes = await out(inside);
    least = Math.min(least, words);
    read += seen;
    if (words < 4.5 || signs < 3 || goes.length) wrong.push([name, state, words, which, signs, sign, goes]);
    await w.picture(`look-${name}-${state}`);
  };
  const size = async (width, height) => {
    await w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
    await w.until(`innerWidth===${width}`);
  };
  await size(1280, 900);
  for (const [look, theme] of SEVEN_THEMES) {
    await wear(w, look, theme, { panels: ["keys"], around: "main{background:var(--page);color:var(--text)}" });
    await states(looked(`${look}-${theme}`));
  }
  check("light and dark: words at 4.5 to 1 or more, signs at 3 or more, and nothing goes out", wrong, []);
  console.log(`     the least of ${read} words: ${least} to 1`);
  // A look gives the forms, and not only the colours.
  const form = () => js(`(()=>{const s=(e)=>getComputedStyle(document.querySelector(e)).borderTopLeftRadius;return [s(".keys ul"),s(".keys kbd"),s(".keys input")]})()`);
  await wear(w, "thin-line", "light", { panels: ["keys"] });
  await check("„Тънка линия“ has its own corners", form, ["2px", "2px", "2px"]);
  await wear(w, "islands", "light", { panels: ["keys"] });
  await check("and „Острови“ its own", form, ["13px", "8px", "11px"]);
  await change("files.preview", "F7");
  const lefts = (e) => js(`[...new Set([...document.querySelectorAll(${q(e)})].map(e=>Math.round(e.getBoundingClientRect().left)))].length`);
  await check("a row with three buttons keeps its key and its buttons in line with the others", async () => [await has("[data-do=first]"), await lefts(".list [data-key]"), await lefts("[data-do=change]")], [true, 1, 1]);
  await size(640, 700);
  for (const [look, theme] of SEVEN_THEMES.filter(([, theme]) => theme === "light")) {
    await wear(w, look, theme, { panels: ["keys"], around: "main{background:var(--page);color:var(--text)}" });
    await states(async (state, inside = ".keys") => {
      const goes = await out(inside);
      if (goes.length) narrow.push([look, state, goes]);
    });
  }
  check("nor at 640 points", narrow, []);
  await w.send("Emulation.clearDeviceMetricsOverride");
  await wear(w, null, "light", { panels: [] });

  await fresh();
  await c.choose("modern", "dark");
  await w.picture("05-page-dark");
  await change("sessions.new", "Ctrl+KeyC");
  await w.picture("06-refused-dark");
  await key("Escape");
  await change("files.save", "Ctrl+KeyK");
  await w.picture("07-taken-dark");
  await key("Escape");
  await c.choose("modern", "system");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 640, height: 700, deviceScaleFactor: 1, mobile: false });
  await w.until("innerWidth===640");
  await check("at 640 points nothing goes out of the page", () => js(`document.querySelector(".list").scrollWidth<=document.querySelector(".list").clientWidth&&document.documentElement.scrollWidth<=innerWidth`));
  await w.send("Emulation.clearDeviceMetricsOverride");

  if (!seen) check("and has not taken it since", front().startsWith("False"));

  part("The next start");
  await change("sessions.new", "Ctrl+Shift+KeyG");
  const place = w.place;
  const folder = w.place;
  await w.close({ keep: true });
  w = await open(pictures && resolve(pictures), { seen, place });
  const both = [await says("Ctrl+Shift+KeyG", "Г"), await says("Ctrl+Shift+KeyN")];
  await check("the change is there", async () => [await keyAt("sessions.new"), ...both], ["Ctrl+Shift+G", "Нова сесия (Ctrl+Shift+G)", null]);
  check("no fault in the page", w.problems, []);
  console.log(`     the data folder of this run: ${folder}`);
} catch (why) {
  all.failed++;
  console.log(`FAIL ${why.stack ?? why}\n${w.problems.join("\n")}`);
} finally {
  await w.close().catch((why) => check("the window closes", `${why.message}`));
}
await check("nothing of the window is left", leftOver, []);
process.exitCode = all.finish(104);
