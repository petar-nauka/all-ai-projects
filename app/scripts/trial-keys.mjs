// The user's own keys in the main window: `npm run trial:keys`. The projects, their files and their
// repository are made here, and Claude Code and Codex are stand-ins. Each key is an event made by this
// script, by its place on the keyboard; most of them write a Bulgarian letter.
//   node scripts/trial-keys.mjs [folder for pictures]
// What the page does by itself, one refusal after another, is tried in panels/keys/scripts/trial.mjs.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { COMMANDS } from "../../panels/keys/src/commands.ts";
import { keysOf, words as wordsOf } from "../../panels/keys/src/keys.ts";
import { measureHere } from "./contrast.mjs";
import { call, check, family, front, left, mayBeGone, named, open, place, prepare, screen, sleep, tabs, text, trial } from "./window.mjs";

const q = JSON.stringify;
const FIRST = keysOf(COMMANDS, {});
/** The same in every program, so never changed. As in panels/keys/scripts/commands.test.mjs, and the
 * new line in the place for writing. */
const ALWAYS = ["Ctrl+C", "Ctrl+V", "Ctrl+Z", "F10", "F4", "Shift+Enter"];
/** The file has the commands by the alphabet, the list by their places. */
const sorted = (changes) => changes && Object.fromEntries(Object.entries(changes).sort(([a], [b]) => (a < b ? -1 : 1)));

// ---------------------------------------------------------------- a press

const BULGARIAN = Object.fromEntries([..."abcdefghijklmnopqrstuvwxyz"].map((latin, i) => [latin, "абцдефгхийклмнопярстужвьъз"[i]]));
const NUMBERS = { Tab: 9, Enter: 13, Escape: 27, Home: 36, PageUp: 33, PageDown: 34, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Delete: 46, Equal: 187, Minus: 189, BracketLeft: 219, Backslash: 220, BracketRight: 221 };
/** What a keyboard gives for a key as the program writes it: „Ctrl+Shift+KeyG“. */
function event(key, latin = false) {
  const held = key.split("+");
  const code = held.pop();
  const modifiers = held.reduce((sum, one) => sum + { Alt: 1, Ctrl: 2, Shift: 8 }[one], 0);
  const last = code.replace(/^(Key|Digit)/, "");
  if (code.startsWith("Key")) return [code, latin ? last.toLowerCase() : BULGARIAN[last.toLowerCase()], last.charCodeAt(0), modifiers];
  if (code.startsWith("Digit")) return [code, last, last.charCodeAt(0), modifiers];
  if (/^F\d+$/.test(code)) return [code, code, 111 + Number(code.slice(1)), modifiers];
  return [code, code, NUMBERS[code], modifiers];
}

/** Another key for every command, none of them the first key of any: with letters where that is
 * allowed, so that the Bulgarian layout is tried too. */
function others() {
  const first = new Set(COMMANDS.map((c) => c.first));
  const letters = [..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"].map((letter) => `Key${letter}`);
  const functions = Array.from({ length: 12 }, (_, i) => `F${i + 1}`);
  const shapes = { everywhere: "Ctrl+Shift+", "outside-terminal": "Ctrl+" };
  let changes = {};
  for (const c of COMMANDS) {
    const all = [...letters.map((l) => (shapes[c.where] ?? "Alt+") + l), ...functions.map((f) => `Ctrl+${f}`), ...functions];
    const now = keysOf(COMMANDS, changes);
    const free = all.find((key) => !first.has(key) && !Object.values(changes).includes(key) && !now.try(c.id, key).refused && !now.try(c.id, key).taken);
    changes = now.give(c.id, free);
  }
  return changes;
}
const OTHERS = others();
const OTHER = keysOf(COMMANDS, OTHERS);

await trial(async () => {
  check("before the trial: each command has another key, and no key is there twice", [COMMANDS.filter((c) => !OTHER.key(c.id) || !OTHER.changed(c.id)).map((c) => c.id), new Set(COMMANDS.map((c) => OTHER.key(c.id))).size], [[], COMMANDS.length]);

  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  const [one, two] = ["Магазин", "Списание"].map((n) => join(folders, n));
  const realGit = execFileSync("where.exe", ["git"], { encoding: "utf8" }).trim().split(/\r?\n/)[0];
  const own = { GIT_CONFIG_GLOBAL: join(place, "празни настройки"), GIT_CONFIG_NOSYSTEM: "1" };
  writeFileSync(own.GIT_CONFIG_GLOBAL, "");
  const git = (...what) => execFileSync(realGit, ["-C", one, "-c", "user.name=Проба", "-c", "user.email=proba@example.invalid", ...what], { env: { ...process.env, ...own } });
  for (const folder of [one, two]) {
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "бележка.md"), "# Бележка\n\nПърви ред\n");
    writeFileSync(join(folder, "код.txt"), "едно\n");
  }
  git("init", "-q");
  git("add", "-A");
  git("commit", "-q", "-m", "Начало");
  const home = join(data, "profiles", "codex-work");
  mkdirSync(home, { recursive: true });
  writeFileSync(join(home, "account.json"), JSON.stringify({ account: { type: "chatgpt", email: "proba@example.com", planType: "plus", workspaceName: "Проба" }, requiresOpenaiAuth: true }));
  writeFileSync(join(home, "stand-in.txt"), "record started ");
  prepare(data, folders, programs);

  const file = join(data, "keys.json");
  const kept = () => sorted(existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : null);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const start = () => open(data, { ...own, [nameOfPath]: `${programs};${dirname(realGit)};${process.env.SystemRoot}\\System32` });
  let w = await start();
  /** With the programs that still run, after the question of the window. */
  const closeAll = async () => {
    w.cross();
    await w.until(`document.querySelector("dialog[aria-labelledby=closing]")`);
    await w.click("[data-do=close-all]").catch(mayBeGone);
    await w.gone();
  };
  /** Which keys are in force: the trial presses a command by its name. */
  let now = FIRST;

  const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
  const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
  const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
  const said = async (selector) => (await w.js(text(selector)))?.replace(/\s+/g, " ").trim();
  const title = (selector) => w.js(`document.querySelector(${q(selector)})?.title`);
  const becomes = async (what, expression, expected = true) => {
    // The last look says what was there, when it never came.
    await w.until(`JSON.stringify(${expression})===${q(q(expected))}`).catch(() => {});
    check(what, await w.js(expression), expected);
  };
  const press = (key, latin) => w.key(...event(key, latin));
  const project = async (n) => {
    await w.click(`[data-tab="${n}"] .name`);
    await w.until(`document.querySelector('[data-tab="${n}"].front, [data-tab="${n}"] [aria-selected=true]')`);
  };
  const focus = (selector) => w.js(`document.querySelector(${q(selector)}).focus()`);
  const page = async () => {
    await w.click("#tab-overview");
    await sleep(100);
    if (!(await has("section.keys"))) await w.page("#keys");
    await appears("section.keys");
  };
  const row = (id, what = "") => `section.keys [data-command="${id}"] ${what}`.trim();
  const keyAt = (id) => said(row(id, "[data-key]"));
  const change = async (id, key, latin) => {
    await w.click(row(id, "[data-do=change]"));
    await appears(row(id, "[data-asks=key]"));
    await press(key, latin);
  };
  /** Every key that the page tells now, in words, in a tip or to a reader of the screen, and that no
   * command has: the old ones after a change. */
  const old = () => {
    const known = [...ALWAYS, ...COMMANDS.map((c) => now.shown(c.id)).filter(Boolean)];
    return w.js(`(()=>{const known=new Set(${q(known)});
      const all=[document.body.innerText,...[...document.querySelectorAll("*")].flatMap(e=>[e.title,e.ariaLabel,e.placeholder,...(e.getAttribute("aria-keyshortcuts")??"").split(" ")])];
      const found=all.filter(Boolean).flatMap(t=>[...String(t).matchAll(/(?:\\b(?:Ctrl|Control|Alt|Shift)\\+)+(?:[A-Za-z0-9]+|[↑↓←→\\\\[\\]])|\\bF\\d{1,2}\\b/g)].map(([k])=>k.replace("Control","Ctrl").replace(/Arrow(Left|Up|Right|Down)/,(_,d)=>({Left:"←",Up:"↑",Right:"→",Down:"↓"})[d]).replace("PageUp","PgUp").replace("PageDown","PgDn")));
      return [...new Set(found)].filter(k=>!known.has(k))})()`);
  };
  const made = `${named}.length`;

  console.log("The page");
  check("nothing is kept yet", kept(), null);
  await page();
  check("„Клавиши“ opens from the overview, with every command and its key", await w.js(`[...document.querySelectorAll("section.keys [data-command]")].map(e=>[e.dataset.command,e.querySelector("[data-key]").innerText])`), COMMANDS.map((c) => [c.id, wordsOf(c.first)]));
  check("nothing is to be returned, and nothing is broken", [await w.js(`document.querySelector("section.keys [data-do=all]").disabled`), await has("[data-broken]")], [true, false]);
  await w.picture("1-page");
  const { least, window: weak, panels } = await measureHere(w, "the page");
  check(`it can be read, ${least.toFixed(2)} to 1 at the least`, [...weak, ...panels], []);
  await w.size(720, 520);
  await w.picture("1-page-smallest");
  check("in the smallest window nothing goes out of it", await w.js(`(p=>[p.scrollWidth<=p.clientWidth+1,document.documentElement.scrollWidth])(document.querySelector("section.keys"))`), [true, 720]);
  await w.click("section.keys [data-do=back]");
  await appears("#keys");
  await w.picture("1-overview-smallest");
  check("its button is whole there too", await w.js(`(b=>b.left>=0&&b.right<=innerWidth)(document.querySelector("#keys").getBoundingClientRect())`));
  await w.size();
  await w.picture("1-overview");

  console.log("A changed key works at once");
  await project(1);
  check("before the change the tip has the first key", await title("[data-new=claude-code]"), "Нова сесия с Claude Code (Ctrl+Shift+N)");
  await page();
  await change("sessions.new", "Ctrl+Shift+KeyU");
  await becomes("the page shows the new one", `document.querySelector(${q(row("sessions.new", "[data-key]"))}).innerText`, "Ctrl+Shift+U");
  check("and it is on the disk, alone", kept(), { "sessions.new": "Ctrl+Shift+KeyU" });
  now = keysOf(COMMANDS, kept());
  // Back is „Настройки“, where the page was opened.
  await w.click("section.keys [data-do=back]");
  await w.click("#tab-overview");
  await appears("footer kbd");
  check("the line under the projects has it, and no old one", [(await w.js(`[...document.querySelectorAll("footer kbd")].map(e=>e.innerText)`)).includes("Ctrl+Shift+U"), await old()], [true, []]);
  await project(1);
  check("so has the button for a new session", [await title("[data-new=claude-code]"), await old()], ["Нова сесия с Claude Code (Ctrl+Shift+U)", []]);
  await press("Ctrl+Shift+KeyU");
  await becomes("with a Bulgarian letter it makes a session", made, 1);
  await press("Ctrl+Shift+KeyU", true);
  await becomes("with a Latin one too", made, 2);
  await press("Ctrl+Shift+KeyN");
  await press("Ctrl+Shift+KeyN", true);
  await sleep(400);
  check("the old key makes none", await w.js(made), 2);

  console.log("While the page waits");
  await page();
  await w.click(row("files.save", "[data-do=change]"));
  await appears(row("files.save", "[data-asks=key]"));
  await press("Ctrl+Shift+KeyT");
  await becomes("the key of another command is asked about, and is no command", `[!!document.querySelector(".secrets"),document.querySelector("[data-asks=taken] p")?.innerText.startsWith("Ctrl+Shift+T е на „Тайни“")]`, [false, true]);
  await press("Escape");
  for (const [id, key, why] of [["sessions.new", "Ctrl+KeyC", "копира"], ["sessions.new", "Ctrl+KeyK", "нужен е на програмите в терминала"], ["files.save", "Ctrl+KeyF", "в редактора търси"], ["files.save", "KeyG", "нужен е за писане"]]) {
    await change(id, key);
    await appears("[data-refused]");
    const words = await said("[data-refused]");
    check(`refused: ${words}`, words.includes(why));
    await press("Escape");
  }
  await change("sessions.new", "Ctrl+Shift+KeyA");
  await becomes("what was pressed for the page made no session meanwhile", `document.querySelector(${q(row("sessions.new", "[data-key]"))}).innerText`, "Ctrl+Shift+A");
  await project(1);
  check("the project has the same two", await w.js(made), 2);
  check("only what differs is kept", kept(), { "sessions.new": "Ctrl+Shift+KeyA" });

  console.log("Every command by another key, after a restart");
  check("the window keeps them, as the page does it", await w.js(call("keep_keys", { changes: OTHERS })), "allowed");
  await w.close();
  w = await start();
  now = OTHER;
  const done = new Set();
  /** Presses the other key of a command, and waits for what it does. */
  const does = async (id, what, expression, expected = true) => {
    await press(now.key(id));
    await becomes(`${now.shown(id)}: ${what}`, expression, expected);
    done.add(id);
  };
  const clean = async (where) => check(`no old key is told ${where}`, await old(), []);
  /** The first keys of all commands, one after another: nothing on the page may move. */
  const dead = async (where) => {
    const look = `[${front},${tabs},document.querySelectorAll("dialog[open]").length,!!document.querySelector("#edge"),!!document.querySelector(".secrets"),!!document.querySelector(".changes"),[...document.querySelectorAll(".sessions-row [data-at]")].length,!!document.querySelector("[data-inside]"),!!document.querySelector(".tree form"),!!document.querySelector(".page")]`;
    const before = await w.js(look);
    for (const c of COMMANDS) await press(c.first);
    await sleep(300);
    check(`none of the ${COMMANDS.length} first keys does anything ${where}`, await w.js(look), before);
  };

  await page();
  check("the page has the other ones", await w.js(`[...document.querySelectorAll("section.keys [data-key]")].map(e=>e.innerText)`), COMMANDS.map((c) => OTHER.shown(c.id)));
  // Back is „Настройки“, where the page was opened.
  await w.click("section.keys [data-do=back]");
  await w.click("#tab-overview");
  await appears("footer kbd");
  await clean("in „Общ преглед“");
  await dead("in „Общ преглед“");

  console.log("  the window");
  await project(1);
  await does("tabs.next", "the next tab", front, "Списание");
  await does("tabs.previous", "the one before", front, "Магазин");
  await does("window.quick", "the quick choice", `document.querySelectorAll("dialog[open]").length`, 1);
  await clean("in the quick choice");
  await does("window.quick", "and away", `document.querySelectorAll("dialog[open]").length`, 0);
  const edge = await has("#edge");
  await does("window.edge", "the left edge comes or goes", `!!document.querySelector("#edge")`, !edge);
  await does("window.edge", "and back", `!!document.querySelector("#edge")`, edge);
  await does("window.idea", "the field for a new idea", `!!document.querySelector("dialog[data-ideas=new]")`);
  await clean("in the field for a new idea");
  await does("window.idea", "and away", `!!document.querySelector("dialog[data-ideas=new]")`, false);
  await does("window.secrets", "„Тайни“", `!!document.querySelector(".secrets")`);
  await does("window.secrets", "and back in the project", `[!!document.querySelector(".secrets"),${front}]`, [false, "Магазин"]);
  // With a question that waits, and with another key, it is tried in trial-secret-use.mjs.
  const keyboard = `document.activeElement?.closest(".corner")===null`;
  await does("window.question", "no question for a secret waits, so the keyboard stays where it is", keyboard);
  await does("window.overview", "„Общ преглед“", `!!document.querySelector("section.overview")`);
  await project(1);
  await does("window.changes", "what is changed", `!!document.querySelector(".changes")`);
  await w.until(`document.querySelector(".changes").innerText.includes("Няма промени")`);
  writeFileSync(join(one, "нов.md"), "нов\n");
  await sleep(300);
  check("a new file is not there by itself", await has('[data-change="нов.md"]'), false);
  await w.js(`(document.querySelector(".changes [role=listbox]")??document.querySelector(".changes [data-do=refresh]")).focus()`);
  await does("changes.refresh", "asks Git again", `!!document.querySelector('[data-change="нов.md"]')`);
  await clean("in the changes");
  await does("window.changes", "and away", `!!document.querySelector(".changes")`, false);
  await focus('[data-tab="1"] [role=tab]');
  await does("tabs.right", "the tab goes to the right", tabs, ["Списание", "Магазин"]);
  await becomes("and the keyboard stays on it, for the next press", `document.activeElement?.closest("[data-tab]")?.dataset.tab??null`, "1");
  await focus('[data-tab="1"] [role=tab]');
  await does("tabs.left", "and back", tabs, ["Магазин", "Списание"]);

  console.log("  the sessions");
  check("two from before", await w.js(made), 2);
  for (let i = 3; i <= 9; i++) await does("sessions.new", `session ${i}`, made, i);
  const inFront = `[...document.querySelectorAll(".sessions-row [data-at]")].findIndex(t=>t.querySelector("[role=tab][aria-selected=true]"))+1`;
  for (let i = 1; i <= 9; i++) await does(`sessions.${i}`, `number ${i}`, inFront, i);
  await does("sessions.previous", "the one before", inFront, 8);
  await does("sessions.next", "the next", inFront, 9);
  await does("sessions.menu", "the menu", `!!document.querySelector("[role=menu] button")`);
  check("in it „Покажи отдясно“ has the other key", (await said("[role=menu]")).includes(OTHER.shown("sessions.split")));
  await clean("in the menu of a session");
  await press("Escape");
  await does("messages.menu", "the ready messages", `!!document.querySelector("dialog[data-what=messages]")`);
  await clean("in the ready messages");
  await does("messages.menu", "and away", `!!document.querySelector("dialog[data-what=messages]")`, false);
  await does("sessions.split", "two beside each other", `document.querySelectorAll("[data-half]").length`, 2);
  const half = `document.querySelector("[data-half][data-front]")?.dataset.half`;
  await does("sessions.right", "to the right one", half, "right");
  await does("sessions.left", "to the left one", half, "left");
  await does("sessions.split", "one again", `document.querySelectorAll("[data-half]").length`, 1);

  console.log("  a terminal");
  await does("sessions.1", "the first session", inFront, 1);
  await w.click("article [data-do=start]");
  await w.until(`${screen}.some(r=>r.startsWith("[events:"))`);
  await w.click(".terminal .xterm-screen");
  const inTerminal = `!!document.activeElement.closest(".terminal")`;
  const given = (key) => w.js(`window.__seen=null;window.addEventListener("keydown",e=>setTimeout(()=>window.__seen=e.defaultPrevented),{capture:true,once:true})`).then(() => press(key)).then(() => w.js(`[window.__seen,document.querySelectorAll("dialog[open]").length]`));
  check("the keyboard is in it", await w.js(inTerminal));
  await press(now.key("window.quick"));
  await press(now.key("files.open"));
  await sleep(300);
  check(`${now.shown("window.quick")} and ${now.shown("files.open")} are of the program in it`, [await w.js(`document.querySelectorAll("dialog[open]").length`), await w.js(inTerminal)], [0, true]);
  const size = (place, more) => `parseFloat(getComputedStyle(document.querySelector(${q(place)})).fontSize)${more}`;
  const ofTerminal = await w.js(size(".xterm-rows", ""));
  await does("letters.larger", "half a point more in the terminal", size(".xterm-rows", ""), ofTerminal + 0.5);
  await does("letters.smaller", "and less", size(".xterm-rows", ""), ofTerminal);
  await press(now.key("letters.smaller"));
  await does("letters.first", "and as at first", size(".xterm-rows", ""), ofTerminal);
  check("Ctrl+Shift+V in it is left to the paste", await given("Ctrl+Shift+KeyV"), [false, 0]);
  // The two keys above stand in its line by now.
  await w.line("");
  await w.line("ask");
  await w.until(`document.querySelector('[data-tab="1"] [data-waits="1"]')`);
  await does("tabs.next", "out of it to the next project", front, "Списание");
  await does("window.waiting", "to the decision that waits", `[!!document.querySelector("section.overview"),!!document.activeElement?.closest("[data-row]")]`, [true, true]);

  console.log("  the files");
  await project(2);
  await appears('.row[data-path="бележка.md"]');
  check("the empty place of the editor and the tree tell no old key", await old(), []);
  await does("files.open", "a file by its name", `document.querySelectorAll("dialog[open] input").length`, 1);
  await w.type("бележка");
  await appears("#desk-hit-0");
  await press("Enter");
  await w.until(`document.querySelector(".tab[data-doc].front")?.dataset.doc==="бележка.md" && document.querySelector(".cm-content")?.innerText.includes("Първи ред")`);
  await clean("over an open file");
  const record = `document.querySelector("footer [data-record]")?.dataset.record`;
  await focus(".cm-content");
  await w.key("End", "End", 35, 2);
  const ofFile = await w.js(size(".cm-content", ""));
  await does("letters.larger", "half a point more in the file, and the keyboard stays there", `[${size(".cm-content", "")},!!document.activeElement.closest(".cm-content")]`, [ofFile + 0.5, true]);
  await press(now.key("letters.first"));
  await w.type("Нов ред");
  await w.until(`${record}==="unsaved"`);
  await press(FIRST.key("files.save"));
  await sleep(400);
  check("the first key of „Запиши файла“ writes nothing", [await w.js(record), readFileSync(join(two, "бележка.md"), "utf8").includes("Нов ред")], ["unsaved", false]);
  const written = `document.querySelector(".cm-content")?.innerText`;
  const before = await w.js(written);
  await does("files.save", "the file is written", record, "saved");
  check("on the disk too, and the text is the same", [readFileSync(join(two, "бележка.md"), "utf8").includes("Нов ред"), (await w.js(written)) === before], [true, true]);
  await does("files.preview", "the page of the text", `!!document.querySelector(".page")`);
  await clean("over the preview");
  await does("files.preview", "and the text again", `!!document.querySelector(".page")`, false);
  await focus(".cm-content");
  await w.key("KeyA", "a", 65, 2);
  await sleep(200);
  await clean("over a marked text");
  await does("files.send", "the box for the passage", `document.querySelector("dialog[open]")?.ariaLabel`, "Изпрати откъса");
  await press("Escape");
  await goes("dialog[open]");
  await does("files.inside", "the search in the files", `!!document.querySelector("[data-inside]")`);
  await clean("over the search");
  await press("Escape");
  await w.click('.row[data-path="код.txt"]');
  await focus(".tree [role=tree]");
  await does("tree.rename", "a name for the file", `!!document.querySelector(".tree form input")`);
  await press("Escape");
  await focus(".tree [role=tree]");
  await does("tree.delete", "the question before it goes to the Recycle Bin", `document.querySelectorAll("dialog[open]").length`, 1);
  await press("Escape");
  await goes("dialog[open]");
  check("which was not answered: the file is there", existsSync(join(two, "код.txt")));
  await focus(".tree [role=tree]");
  await press("Home");
  await w.key("F10", "F10", 121, 8);
  await appears("[data-menu]");
  const menu = await w.js(`[...document.querySelectorAll("[role=menu]")].map(m=>m.innerText).join(" ")`);
  check("the menu of a file has the other keys, each beside its command", ["tree.rename", "tree.delete"].filter((id) => !menu.includes(OTHER.shown(id))), []);
  await clean("in the menu of a file");
  await press("Escape");
  await goes("[data-menu]");
  // The button stands only over a narrow tree. The menu is the same.
  await w.js(`document.querySelector(".tree [data-do=more]").click()`);
  await appears("[data-menu]");
  const wider = await w.js(`[...document.querySelectorAll("[role=menu]")].map(m=>m.innerText).join(" ")`);
  check("and so has the menu of the tree", ["tree.rename", "tree.delete", "files.inside"].filter((id) => !wider.includes(OTHER.shown(id))), []);
  await clean("in it");
  await press("Escape");
  await focus(".tree [role=tree]");
  await dead("in the tree");

  console.log("  the list of projects");
  if (!(await has("#edge"))) await does("window.edge", "the left edge", `!!document.querySelector("#edge")`);
  const menuOf = async (selector, what) => {
    await sleep(450);
    await focus(selector);
    await w.key("F10", "F10", 121, 8);
    await appears("#edge [data-menu]");
    await clean("in the menu of a project");
    await w.click(`#edge [data-menu=${what}]`);
  };
  const favourites = `[...document.querySelectorAll("#edge [data-part=favourites] [data-project]")].map(r=>Number(r.dataset.project))`;
  for (const id of [1, 2]) await menuOf(`#edge [data-part=rest] [data-project="${id}"], #edge [data-part^="group:"] [data-project="${id}"]`, "favourite");
  await becomes("two favourites", favourites, [1, 2]);
  await sleep(450);
  await focus('#edge [data-row="favourites/2"]');
  await does("projects.up", "a favourite goes up", favourites, [2, 1]);
  await does("projects.down", "and down", favourites, [1, 2]);
  await w.js(`(async()=>{const a=await window.__TAURI_INTERNALS__.invoke("arrangement");const p=a.projects.find(p=>p.id===2);await window.__TAURI_INTERNALS__.invoke("change_project",{id:2,name:p.name,group:"Наука",profile:p.profile,allowed:p.allowed})})()`);
  await closeAll();
  w = await start();
  if (!(await has("#edge"))) await press(now.key("window.edge"));
  await appears('#edge [data-row="group:Наука"]');
  await focus('#edge [data-row="group:Наука"]');
  await does("projects.rename", "another name for the group", `!!document.querySelector("#edge dialog[open]")`);
  await press("Escape");
  await goes("#edge dialog[open]");
  await clean("in the left edge");

  console.log("  a conversation");
  await project(2);
  await w.make("codex-work", "conversation");
  await w.click("article [data-do=start]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await clean("in a conversation");
  const line = ".panel .write textarea";
  const value = `document.querySelector(${q(line)}).value`;
  const say = async (words) => {
    await w.click(line);
    await w.type(words);
    await press("Enter");
  };
  await say("здравей");
  await w.until(`document.querySelectorAll(".answer[data-over=true] .under").length===1 && document.querySelector(".panel[data-ready=true]")`);
  await w.js(`(()=>{const at=[...document.querySelectorAll(".panel .answer p")].at(-1);const r=document.createRange();r.selectNodeContents(at);getSelection().removeAllRanges();getSelection().addRange(r)})()`);
  await appears("[data-do=quote]");
  await clean("over a marked answer");
  await does("talk.quote", "the marked words go into the line", `${value}.startsWith("> ")`);
  await focus(line);
  await w.key("KeyA", "a", 65, 2);
  await press("Delete");
  await does("codex.earlier", "the earlier conversations", `document.querySelector("[data-do=past]").ariaExpanded`, "true");
  await does("codex.earlier", "and away", `document.querySelector("[data-do=past]").ariaExpanded`, "false");
  await say("wait");
  await appears("[data-do=queue]");
  await clean("while a turn works");
  await w.click(line);
  await w.type("после и това");
  const queued = `document.querySelectorAll("[data-is=queue] li").length`;
  await press("Ctrl+Enter");
  await sleep(300);
  check("the first key of „На опашка“ neither queues nor sends", [await w.js(queued), await w.js(value)], [0, "после и това"]);
  await does("talk.queue", "the message waits for the end of the turn", `[${queued},${value}]`, [1, ""]);

  check("every command of the list was tried and did what it says", COMMANDS.filter((c) => !done.has(c.id)).map((c) => c.id), []);
  check("and the file is as it was", kept(), sorted(OTHERS));

  console.log("„Върни всички първоначални“");
  await page();
  await w.click("section.keys [data-do=all]");
  await appears("dialog[open]");
  check("it asks first, with the number", (await said("dialog[open]")).includes(`Ще се сменят ${COMMANDS.length} клавиша`));
  await w.picture("2-all");
  await w.click("[data-do=cancel-all]");
  await goes("dialog[open]");
  check("„Откажи“ changes nothing", [kept(), await keyAt("sessions.new")], [sorted(OTHERS), OTHER.shown("sessions.new")]);
  await w.click("section.keys [data-do=all]");
  await w.click("[data-do=all-now]");
  await becomes("they are the first ones", `[...document.querySelectorAll("section.keys [data-key]")].map(e=>e.innerText)`, COMMANDS.map((c) => wordsOf(c.first)));
  now = FIRST;
  check("on the disk too", kept(), {});
  await clean("on the page");
  await press("Ctrl+Shift+KeyT");
  await appears(".secrets");
  check("and they work at once", true);
  await press("Ctrl+Shift+KeyT");
  await goes(".secrets");
  await closeAll();

  console.log("A damaged file");
  const DAMAGED = '{"sessions.new":"Ctrl+Shi';
  writeFileSync(file, DAMAGED);
  w = await start();
  const NOTE = "[data-what=lost-keys]";
  await w.click("#tab-overview");
  await appears(NOTE);
  check("„Общ преглед“ says it, without opening the page", (await said(NOTE)).includes("Твоите клавиши не могат да се прочетат. Сега важат първоначалните."));
  await clean("beside it");
  await w.picture("3-lost");
  await w.click(`${NOTE} button`);
  await appears("section.keys [data-broken]");
  check("the page says why, and changes nothing", [(await said("[data-broken]")).includes("Файлът „keys.json“ е повреден."), await w.js(`[...document.querySelectorAll("section.keys :is([data-do=change],[data-do=remove],[data-do=all])")].every(b=>b.disabled)`)], [true, true]);
  await w.picture("3-broken");
  await press("Ctrl+Shift+KeyT");
  await appears(".secrets");
  check("the first keys work", true);
  await press("Ctrl+Shift+KeyT");
  await goes(".secrets");
  check("nobody writes over it", [await w.js(call("keep_keys", { changes: { "files.save": "Ctrl+KeyB" } })), readFileSync(file, "utf8")], ["refused", DAMAGED]);
  await page();
  await w.click("[data-do=aside]");
  await goes("[data-broken]");
  const aside = () => readdirSync(data).filter((name) => name.startsWith("keys"));
  check("„Остави го настрана“ keeps it whole under another name", [aside(), readFileSync(join(data, "keys.damaged-1.json"), "utf8")], [["keys.damaged-1.json"], DAMAGED]);
  await change("files.save", "Ctrl+KeyB");
  await becomes("and a key can be changed again", `document.querySelector(${q(row("files.save", "[data-key]"))}).innerText`, "Ctrl+B");
  check("which is kept", kept(), { "files.save": "Ctrl+KeyB" });
  await w.click("section.keys [data-do=back]");
  await appears("#keys");
  await w.click("#tab-overview");
  check("„Общ преглед“ says nothing more", await has(NOTE), false);

  const all = family(w.pid);
  await w.close();
  check("nothing of the window is left", await left(all, 60_000), []);
});
