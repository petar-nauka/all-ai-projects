// The files of a project beside its sessions: `npm run trial:files`. The folders are made
// here, the agent program is a stand-in, and a link of the preview is written to a file of
// the trial and opens nothing.
import { chmodSync, existsSync, mkdirSync, readFileSync, rmdirSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { call, check, family, front, lettersOf, middleOf, open, place, prepare, screen, sleep, tabs, text, trial, widths } from "./window.mjs";

const CTRL = 2;
const CTRL_SHIFT = 10;
const row = (path) => `[data-path="${path}"]`;
const doc = (path) => `.tab[data-doc="${path}"]`;
const list = (selector) => `[...document.querySelectorAll(${JSON.stringify(selector)})].map(e=>e.innerText)`;
const written = `document.querySelector(".cm-content")?.innerText`;
const record = `document.querySelector("footer [data-record]")?.dataset.record`;
const docs = `[...document.querySelectorAll(".tab[data-doc]")].map(t=>t.dataset.doc)`;
const docInFront = `document.querySelector(".tab[data-doc].front")?.dataset.doc`;
const places = `[...document.querySelectorAll(".places > section")].map(s=>s.ariaLabel)`;
const question = `document.querySelector("dialog[aria-labelledby=closing]")`;
const named = `[...document.querySelectorAll("dialog [data-what=unsaved] li")].map(l=>l.innerText)`;
const ways = list("dialog .actions button");
const count = `Math.max(0,...${screen}.map(r=>Number(/^<count (\\d+)>$/.exec(r)?.[1]??0)))`;
const NOTES = "Статии/2026/бележки.md";
const POINT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const FIRST = "# Бележки\r\n\r\nПърви ред, на кирилица.\r\n\r\n![точка](точка.png)\r\n\r\n[сайт](https://example.org/страница)\r\n";

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  const inFolder = (project, path) => join(folders, project, path);
  const onDisk = (project, path) => readFileSync(inFolder(project, path), "utf8");
  for (const f of ["Проект 1/Статии/2026", "Проект 1/Празна", "Проект 2", "Проект 3 архив/стари"]) mkdirSync(join(folders, f), { recursive: true });
  writeFileSync(inFolder("Проект 1", NOTES), FIRST);
  writeFileSync(inFolder("Проект 1", "Статии/2026/точка.png"), Buffer.from(POINT, "base64"));
  writeFileSync(inFolder("Проект 1", "дълъг.md"), Array.from({ length: 400 }, (_, i) => `Ред ${i + 1}`).join("\n"));
  writeFileSync(inFolder("Проект 1", "код.txt"), "едно\n");
  writeFileSync(inFolder("Проект 2", "друг.md"), "Друг проект\n");
  // Ten thousand files, all in one folder: the longest list that a tree can get.
  for (let n = 1; n <= 10_000; n++) writeFileSync(inFolder("Проект 3 архив", `файл ${String(n).padStart(5, "0")}.md`), "");
  for (let n = 1; n <= 200; n++) writeFileSync(inFolder("Проект 3 архив", `стари/стар ${n}.md`), "");
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const project = async (w, n) => {
    await w.click(`[data-tab="${n}"] .name`);
    await w.until(`document.querySelector(".row[data-path]")`);
  };
  const openFile = async (w, path) => {
    await w.until(`document.querySelector(${JSON.stringify(row(path))})`);
    await w.click(row(path));
    await w.until(`${docInFront}===${JSON.stringify(path)} && document.querySelector("footer [data-record]") && ${record}!=="waiting"`);
  };
  /** At the end of the text in front. */
  const add = async (w, words) => {
    // The editor stands there empty for a moment before it has its text.
    await w.until(`${record} && ${record}!=="waiting"`);
    await w.js(`document.querySelector(".cm-content").focus()`);
    await w.key("End", "End", 35, CTRL);
    await w.type(words);
    await w.until(`${record}==="unsaved"`);
  };
  const cross = async (w) => {
    w.cross();
    await w.until(question);
  };
  // The window may be gone before the press that closes it is answered; `gone` looks at that.
  const answer = (w, what) => w.click(`dialog [data-do=${what}]`).catch((e) => { if (what !== "close-all") throw e; });
  const session = async (w, account) => {
    await w.make(account, account.startsWith("codex") ? "terminal" : undefined);
    await w.click("article [data-do=start]");
    await w.until(`${screen}.includes("[ready]")`);
  };
  const ask = (w, command, given) => w.js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(given)}).then(a=>a??"done",e=>e?.code??String(e))`);

  console.log("The tree of a project");
  let w = await openIt();
  await project(w, 1);
  check("its folders first, then its files", await w.js(list("#front [role=treeitem] .name")), ["Празна", "Статии", "дълъг.md", "код.txt"]);
  check("it says once that the folder is real", (await w.js(text("[data-what=files]"))).includes("се променя наистина"));
  check("no editor yet", await w.js(places), ["Файлове", "Сесии"]);
  await w.picture("1-tree");
  await w.click("[data-do=files-noted]");
  await w.click(row("Статии"));
  await w.until(`document.querySelector('${row("Статии/2026")}')`);
  await w.click(row("Статии/2026"));
  await w.until(`document.querySelector('${row(NOTES)}')`);
  await openFile(w, NOTES);
  check("a file opens on the right", [await w.js(places), (await w.js(written)).includes("Първи ред, на кирилица.")], [["Файлове", "Сесии", "Редактор"], true]);
  check("the bar says that it is saved", await w.js(text("footer [data-record]")), "„бележки.md“: записан");
  await w.picture("2-file");
  const [x, y] = await w.js(`(()=>{const b=document.querySelector(${JSON.stringify(row(NOTES))}).getBoundingClientRect();return [b.x+60,b.y+b.height/2]})()`);
  for (const type of ["mousePressed", "mouseReleased"]) await w.send("Input.dispatchMouseEvent", { type, x, y, button: "right", clickCount: 1 });
  await w.until(`document.querySelector("[role=menu]:popover-open [data-menu]")`);
  check("the right button on a file opens the menu of the tree, whole in the window", await w.js(`(()=>{const b=document.querySelector("[role=menu]:popover-open").getBoundingClientRect();return b.left>=0&&b.top>=0&&b.right<=innerWidth&&b.bottom<=innerHeight})()`));
  await w.picture("2-menu");
  check("first in it: the program of the file, its folder and its path", await w.js(`[...document.querySelectorAll("[role=menu]:popover-open [data-menu]")].slice(0,3).map(b=>b.dataset.menu)`), ["outside", "show", "copy-path"]);
  const outside = join(data, "links.txt");
  await w.click("[data-menu=show]");
  for (let i = 0; i < 200 && !existsSync(outside); i++) await sleep(50);
  check("shown in its folder, here in a file: nothing opens in a trial", readFileSync(outside, "utf8").trim(), `shown ${inFolder("Проект 1", NOTES)}`);
  unlinkSync(outside);
  await w.until(`!document.querySelector("[role=menu]:popover-open")`);

  console.log("Borders and hiding");
  const before = await w.js(widths);
  await w.drag(`[data-border="1"]`, -60);
  const after = await w.js(widths);
  check("the border of the editor is dragged", after.map((x, i) => Math.abs(x - before[i] - [0, -60, 60][i]) <= 2), [true, true, true]);
  await w.click(".places section:last-child > header button");
  check("the editor is hidden", (await w.js(widths))[2], 38);
  await w.click(row(NOTES));
  await w.until(`document.querySelector(".cm-content")`);
  check("a click on the open file shows it again", (await w.js(widths))[2], after[2]);
  await w.js(`document.activeElement.blur()`);
  await lettersOf(w)("the editor", ".cm-line");

  console.log("A visit to another project");
  await openFile(w, "дълъг.md");
  await w.js(`document.querySelector(".cm-scroller").scrollTop=3000`);
  await sleep(200);
  const scrolled = await w.js(`document.querySelector(".cm-scroller").scrollTop`);
  await openFile(w, NOTES);
  await add(w, "Нов ред, още незаписан.");
  check("the bar says that it is not saved", await w.js(text("footer [data-record]")), "„бележки.md“: не е записан");
  await project(w, 2);
  check("the other project has its own files and no editor", [await w.js(list("#front [role=treeitem] .name")), await w.js(places)], [["друг.md"], ["Файлове", "Сесии"]]);
  check("nor is it said again", await w.js(`!!document.querySelector("[data-what=files]")`), false);
  await project(w, 1);
  check("back: the text is there and not saved", [(await w.js(written)).includes("Нов ред, още незаписан."), await w.js(record)], [true, "unsaved"]);
  check("the same folders and files are open", [await w.js(`!!document.querySelector('${row(NOTES)}')`), await w.js(docs)], [true, [NOTES, "дълъг.md"]]);
  check("the disk has the old text", onDisk("Проект 1", NOTES), FIRST);
  await w.click(`${doc("дълъг.md")} .pick`);
  await sleep(200);
  check("the place in the other text is kept", Math.abs((await w.js(`document.querySelector(".cm-scroller").scrollTop`)) - scrolled) < 30);
  await w.click(`${doc(NOTES)} .pick`);

  console.log("A save, a refusal, a conflict");
  await w.key("KeyS", "с", 83, CTRL);
  await w.until(`${record}==="saved"`);
  check("Ctrl+S on a Bulgarian layout writes it, with the old line ends", onDisk("Проект 1", NOTES), `${FIRST}Нов ред, още незаписан.`);
  await openFile(w, "код.txt");
  await add(w, "две");
  chmodSync(inFolder("Проект 1", "код.txt"), 0o444);
  await w.key("KeyS", "s", 83, CTRL);
  await w.until(`document.querySelector(".editor footer [role=alert]")`);
  check("a file that may not be written: it says so and keeps the text", [(await w.js(text(".editor footer [role=alert]"))).includes("Текстът ти е тук и не е записан."), await w.js(record), onDisk("Проект 1", "код.txt")], [true, "unsaved", "едно\n"]);
  await w.picture("3-refused");
  chmodSync(inFolder("Проект 1", "код.txt"), 0o666);
  writeFileSync(inFolder("Проект 1", "код.txt"), "друга програма\n");
  await w.until(`${record}==="changed"`);
  check("changed on disk meanwhile: the bar says so", (await w.js(text("footer [data-record]"))).includes("променен на диска, текстът тук не е записан"));
  await w.key("KeyS", "s", 83, CTRL);
  await sleep(500);
  check("and a save does not go over it", onDisk("Проект 1", "код.txt"), "друга програма\n");
  await w.picture("4-conflict");

  console.log("Saving all stops at what cannot be saved");
  await cross(w);
  check("one file is named", await w.js(named), ["код.txt в „Проект 1“, променен е и на диска"]);
  await answer(w, "save-all");
  await w.until(`!${question}`);
  check("the window stays, with the reason", (await w.js(text("footer > [role=alert]"))), "„код.txt“ не е записан. Затова нищо не е затворено.");
  check("the disk is as the other program left it", onDisk("Проект 1", "код.txt"), "друга програма\n");
  await w.click(`${doc("код.txt")} .close`);
  await w.until(`document.querySelector("[data-answer=drop]")`);
  await w.click("[data-answer=drop]");
  await w.until(`!document.querySelector('${doc("код.txt")}')`);

  console.log("Keys");
  const pressed = (code, key, number, modifiers) =>
    w.js(`window.__seen=null;window.addEventListener("keydown",e=>setTimeout(()=>window.__seen=e.defaultPrevented),{capture:true,once:true})`).then(() => w.key(code, key, number, modifiers)).then(() => w.js(`window.__seen`));
  await w.click(`${doc(NOTES)} .pick`);
  await w.key("KeyV", "V", 86, CTRL_SHIFT);
  await w.until(`document.querySelector(".page [data-link]")`);
  await w.until(`document.querySelector(".page img")?.naturalWidth===1`);
  check("the preview shows a picture of the project", true);
  await w.click(".page [data-link]");
  const links = join(data, "links.txt");
  for (let i = 0; i < 40 && !existsSync(links); i++) await sleep(50);
  check("a link of the preview goes to the browser, here to a file", readFileSync(links, "utf8").startsWith("https://example.org/"));
  await w.picture("5-preview");
  await w.key("KeyV", "V", 86, CTRL_SHIFT);
  check("Ctrl+Shift+V shows and hides the preview", await w.js(`!!document.querySelector(".page")`), false);
  await w.js(`window.__same=true`);
  await w.key("F5", "F5", 116);
  await w.key("KeyR", "r", 82, CTRL);
  await w.js(`location.href="http://127.0.0.1:9/"`);
  await sleep(1000);
  check("neither F5 nor an address takes the page away", await w.js(`[window.__same, location.host]`), [true, "tauri.localhost"]);
  await w.click(".places section:first-child > header button");
  await w.key("KeyF", "F", 70, CTRL_SHIFT);
  await w.until(`document.querySelector("[data-inside]")`);
  check("Ctrl+Shift+F shows the tree and the search in it", (await w.js(widths))[0] > 38);
  await w.type("кирилица");
  await w.until(`document.querySelector(".places section:first-child").innerText.includes("Първи ред")`);
  await w.key("Escape", "Escape", 27);
  await project(w, 2);
  await w.key("KeyP", "п", 80, CTRL);
  await w.until(`document.querySelector("dialog input")`);
  await w.key("Tab", "Tab", 9, CTRL);
  check("behind an open box the window keeps its project", await w.js(front), "Проект 2");
  await w.type("друг");
  await w.until(`document.querySelector("#desk-hit-0")`);
  await w.key("Enter", "Enter", 13);
  await w.until(`${docInFront}==="друг.md"`);
  check("Ctrl+P opens a file where there was no editor", await w.js(places), ["Файлове", "Сесии", "Редактор"]);
  await w.key("KeyK", "k", 75, CTRL);
  await w.key("KeyP", "p", 80, CTRL);
  check("over the choice of a project Ctrl+P opens nothing", await w.js(`document.querySelectorAll("dialog").length`), 1);
  await w.key("Escape", "Escape", 27);
  await w.key("Tab", "Tab", 9, CTRL_SHIFT);
  check("Ctrl+Shift+Tab as before, also from the editor", await w.js(front), "Проект 1");

  console.log("A session beside the editor");
  await session(w, "claude-personal");
  await w.line("count 80");
  await w.until(`${count}>2`);
  await add(w, " Пиша, докато сесията работи.");
  const then = await w.js(count);
  await w.until(`${count}>${then + 5}`);
  check("it goes on while a file is edited", [(await w.js(written)).includes("Пиша, докато сесията работи."), await w.js(record)], [true, "unsaved"]);
  await w.picture("6-beside");
  await w.until(`${count}===80`);
  await w.size(720, 520);
  await sleep(500);
  check("in the smallest window all three places are there and nothing goes out of it", await w.js(`[${widths}.every(x=>x>=120), document.documentElement.scrollWidth, document.querySelector("footer [data-do=terminal]").getBoundingClientRect().right<=720]`), [true, 720, true]);
  await w.picture("6b-smallest");
  await w.size();
  await sleep(500);
  const terminal = `document.querySelector(".terminal textarea")`;
  const inTerminal = `document.activeElement===${terminal}`;
  await w.click(".terminal .xterm-screen");
  check("a click gives the terminal the keyboard", await w.js(inTerminal));
  check("Ctrl+Shift+V in it is left to the paste", [await pressed("KeyV", "V", 86, CTRL_SHIFT), await w.js(`!!document.querySelector(".page")`)], [false, false]);
  await w.key("KeyS", "s", 83, CTRL);
  await w.key("KeyP", "p", 80, CTRL);
  await w.key("KeyF", "F", 70, CTRL_SHIFT);
  await sleep(300);
  check("Ctrl+S, Ctrl+P and Ctrl+Shift+F in it do nothing to the files", await w.js(`[${record}, document.querySelectorAll("dialog").length, !!document.querySelector("[data-inside]")]`), ["unsaved", 0, false]);
  await w.key("Tab", "Tab", 9, CTRL);
  check("Ctrl+Tab in it is of the window", await w.js(front), "Проект 2");
  await w.key("Tab", "Tab", 9, CTRL_SHIFT);
  await sleep(200);
  check("back in the project the keyboard is where it was, in the terminal", await w.js(inTerminal));
  await w.key("KeyK", "k", 75, CTRL);
  check("Ctrl+K in it is of the terminal, as before", await w.js(`document.querySelectorAll("dialog").length`), 0);

  console.log("The three answers for a project");
  const now = `${FIRST}Нов ред, още незаписан.`;
  check("the disk has what was saved last", onDisk("Проект 1", NOTES), now);
  await w.click(`[data-tab="1"] .close`);
  check("the tab asks and names the file", [await w.js(text("#closing")), await w.js(named), await w.js(ways)], ["Да се затвори ли „Проект 1“?", [NOTES], ["Остани", "Запиши и затвори", "Затвори без запис"]]);
  await w.picture("7-close-project");
  await answer(w, "stay");
  check("Остани: the tab and the text stay", [(await w.js(tabs)).length, (await w.js(written)).includes("Пиша, докато")], [3, true]);
  await w.click(`[data-tab="1"] .close`);
  await answer(w, "close-all");
  check("Затвори без запис: the tab goes and the disk is as it was", [await w.js(tabs), onDisk("Проект 1", NOTES)], [["Проект 2", "Проект 3 архив"], now]);
  check("the page cannot read a project that was closed", [await ask(w, "plugin:desk-files|read", { root: 1, path: NOTES }), await ask(w, "open_files", { project: 1 })], ["unknownRoot", "Няма такъв проект."]);
  await w.click("#tab-overview");
  await w.click(`li[data-project="1"] .open`);
  await w.until(`document.querySelector(".cm-content")`);
  await w.until(`${record}==="unsaved"`);
  check("opened again: the same files, and what was not saved from its draft", [await w.js(docs), await w.js(docInFront), (await w.js(written)).includes("Пиша, докато")], [[NOTES, "дълъг.md"], NOTES, true]);
  check("its session went on without the tab", await w.js(`${screen}.includes("<count 80>")`));
  await add(w, " Записано при затваряне.");
  await w.click(`[data-tab="1"] .close`);
  await answer(w, "save-all");
  await w.until(`!${question}`);
  check("Запиши и затвори: saved, and the tab goes", [onDisk("Проект 1", NOTES), (await w.js(tabs)).length], [`${now} Пиша, докато сесията работи. Записано при затваряне.`, 2]);

  console.log("The three answers for the window");
  await w.click("#tab-overview");
  await w.click(`li[data-project="1"] .open`);
  await w.until(`document.querySelector(".cm-content")`);
  await add(w, " Първи.");
  await project(w, 2);
  await w.until(`document.querySelector(".cm-content")`);
  await add(w, "Втори.");
  await cross(w);
  check("both files are named, and the program that runs", [(await w.js(named)).sort(), await w.js(list("dialog [data-what=programs] li"))], [[NOTES + " в „Проект 1“", "друг.md в „Проект 2“"], ["Сесия 1 в „Проект 1“"]]);
  check("the ways", await w.js(ways), ["Остани", "Скрий в ъгъла", "Запиши всичко, спри програмите и затвори", "Спри програмите и затвори без запис"]);
  await w.picture("8-closing");
  await w.picture("9-closing-dark", true);
  await answer(w, "stay");
  check("Остани: the text stays", [(await w.js(written)).includes("Втори."), await w.js(record)], [true, "unsaved"]);
  await cross(w);
  await answer(w, "save-all");
  await w.gone();
  check("save and close: both are on the disk", [onDisk("Проект 1", NOTES).endsWith(" Първи."), onDisk("Проект 2", "друг.md")], [true, "Друг проект\nВтори."]);

  console.log("A restart");
  w = await openIt();
  await w.until(`${record}==="saved"`);
  check("the project in front has its file", [await w.js(front), await w.js(docs), await w.js(docInFront)], ["Проект 2", ["друг.md"], "друг.md"]);
  await project(w, 1);
  await w.until(`${record}==="saved"`);
  check("the other one its folders, its files and the one in front", [await w.js(`!!document.querySelector('${row(NOTES)}')`), await w.js(docs), await w.js(docInFront)], [true, [NOTES, "дълъг.md"], NOTES]);
  await openFile(w, "код.txt");
  await openFile(w, "дълъг.md");
  await add(w, "Само в черновата");
  await cross(w);
  check("only a text: three ways", [await w.js(named), await w.js(ways)], [["дълъг.md в „Проект 1“"], ["Остани", "Запиши и затвори", "Затвори без запис"]]);
  await answer(w, "close-all");
  await w.gone();
  check("close without saving: the disk is as it was", onDisk("Проект 1", "дълъг.md").endsWith("Ред 400"));
  unlinkSync(inFolder("Проект 1", "код.txt"));
  rmdirSync(inFolder("Проект 1", "Празна"));
  w = await openIt();
  await w.until(`document.querySelector("[data-what=lost]")`);
  check("a file that is gone is said to be gone", await w.js(list("[data-what=lost] li")).then((l) => [l.length, l[0].startsWith("код.txt: ")]), [1, true]);
  check("the others are open, the last one in front", [await w.js(docs), await w.js(docInFront), await w.js(record)], [[NOTES, "дълъг.md", "код.txt"], "дълъг.md", "unsaved"]);
  await w.picture("10-gone");
  await w.click("[data-do=close-lost]");
  check("and its tab goes", [await w.js(docs), await w.js(`!!document.querySelector("[data-what=lost]")`)], [[NOTES, "дълъг.md"], false]);

  console.log("Ten thousand files, measured");
  await w.click(`[data-tab="3"] .close`);
  const first = [];
  for (let i = 0; i < 3; i++) {
    await w.click("#tab-overview");
    await w.js(`performance.clearResourceTimings()`);
    first.push(
      await w.js(`(async()=>{
        const t=performance.now(); document.querySelector('li[data-project="3"] .open').click();
        while(!document.querySelector(".row[data-path]")) await new Promise(r=>requestAnimationFrame(r));
        await new Promise(r=>requestAnimationFrame(()=>setTimeout(r))); return performance.now()-t})()`),
    );
    if (i === 0) {
      await w.until(`document.querySelector("[role=tree] .all").offsetHeight===10001*26`);
      check("only the rows that are seen are on the page", (await w.js(`document.querySelectorAll("#front .row").length`)) < 80);
      check("one folder was read, not the one in it", await w.js(`performance.getEntriesByType("resource").filter(e=>decodeURIComponent(e.name).endsWith("desk-files|list")).length`), 1);
      check("and no file", await w.js(`performance.getEntriesByType("resource").filter(e=>/desk-files\\|(read|view|search)/.test(decodeURIComponent(e.name))).length`), 0);
      await w.picture("11-archive");
    }
    await w.click(`[data-tab="3"] .close`);
  }
  console.log(`     from a click on the project to its first rows: ${middleOf(first)}`);

  await project(w, 1);
  // Without this each closing below would ask about it.
  await w.click(`${doc("дълъг.md")} .pick`);
  await w.key("KeyS", "s", 83, CTRL);
  await w.until(`${record}==="saved"`);
  writeFileSync(inFolder("Проект 1", "трети.md"), "# Трети\n");
  await w.until(`document.querySelector('${row("трети.md")}')`);
  await openFile(w, "трети.md");
  await w.close();
  const starts = [];
  for (let i = 0; i < 5; i++) {
    w = await openIt();
    starts.push([w.usable, await w.since("files")]);
    if (i < 4) await w.close();
  }
  console.log(`     from the start to a usable window: ${middleOf(starts.map(([a]) => a))}`);
  console.log(`     from the start to the three files open again: ${middleOf(starts.map(([, b]) => b))}`);
  await w.click(`[data-session="1"] button`);
  await w.click("article [data-do=start]");
  await w.until(`${screen}.includes("[ready]")`);
  for (const account of ["claude-work", "codex-personal", "codex-work"]) await session(w, account);
  await sleep(3000);
  const all = family(w.pid);
  const sum = (what) => all.reduce((n, p) => n + p[what], 0);
  check("four stand-ins, three files", [all.filter((p) => /^(claude|codex)\.exe$/.test(p.name)).length, (await w.js(docs)).length], [4, 3]);
  await w.picture("12-four");
  console.log(`     one reading with them: ${sum("own")} MB of its own, ${sum("set")} MB working set, ${all.length} processes`);

  console.log("What the page may not do");
  const root = (await ask(w, "open_files", { project: 1 })).root;
  check("a project has one number", root, 1);
  for (const [what, command, given] of [
    ["open the files of a project that is not there", "open_files", { project: 99 }],
    ["name a folder", "open_files", { project: "C:\\" }],
    ["remember a file in front that is not open", "keep_open_files", { project: 1, open: { folders: [], files: [], front: "x" } }],
    ["read under a number that nobody gave", "plugin:desk-files|read", { root: 77, path: "x" }],
    ["go up out of the folder", "plugin:desk-files|read", { root, path: "../Проект 2/друг.md" }],
    ["read a whole path", "plugin:desk-files|read", { root, path: inFolder("Проект 2", "друг.md") }],
  ])
    check(what, await w.js(call(command, given)), "refused");

  console.log("Removing a project");
  await add(w, "не е записано");
  await w.click("#tab-overview");
  await w.click(`li[data-project="1"] [data-do=ask]`);
  await w.click(`li[data-project="1"] [data-do=remove]`);
  check("it asks for its text", [await w.js(text("#closing")), await w.js(ways)], ["Да се махне ли „Проект 1“?", ["Остани", "Запиши и махни", "Махни без запис"]]);
  await answer(w, "close-all");
  await w.until(`!document.querySelector('li[data-project="1"]')`);
  check("removed, and its folder is forgotten", [await ask(w, "plugin:desk-files|read", { root, path: NOTES }), existsSync(inFolder("Проект 1", NOTES))], ["unknownRoot", true]);

  await w.close();
});
