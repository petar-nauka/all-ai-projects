// Text that is not saved, and "Изпрати откъса": `npm run trial:drafts`. The folders are made
// here and the agent programs are stand-ins. The window is ended suddenly, as the Task Manager
// ends a program.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { check, desktop, family, front, left, middleOf, open, place, plains, prepare, screen, sleep, standing, tabs, text, trial } from "./window.mjs";

const CTRL = 2;
const CTRL_SHIFT = 10;
const row = (path) => `[data-path="${path}"]`;
const list = (selector) => `[...document.querySelectorAll(${JSON.stringify(selector)})].map(e=>e.innerText)`;
const written = `document.querySelector(".cm-content")?.innerText`;
const record = `document.querySelector("footer [data-record]")?.dataset.record`;
const docInFront = `document.querySelector(".tab[data-doc].front")?.dataset.doc`;
const question = `document.querySelector("dialog[aria-labelledby=closing]")`;
const box = `document.querySelector("dialog #excerpt")`;
const recipients = `[...document.querySelectorAll("dialog [data-recipient]")].map(e=>[e.querySelector("b").innerText, e.querySelector("input").checked])`;
const inTerminal = `document.activeElement===document.querySelector(".terminal textarea")`;
const NOTES = "Статии/бележки.md";
const FIRST = "# Бележки\r\n\r\nПърви ред.\r\n";
// With a sign in it that ends a paste, and an Enter after it.
const LETTER = "Каза ѝ: „Ела!“ № 5\nВтори ред\x1b[201~\r\n\nПоследен – с тире.";

await trial(async () => {
  const data = join(place, "данни");
  const folders = join(place, "Моите проекти");
  const programs = join(place, "програми");
  const inFolder = (project, path) => join(folders, project, path);
  const onDisk = (project, path) => readFileSync(inFolder(project, path), "utf8");
  const draftsOf = (n) => {
    const folder = join(data, `drafts/project-${n}`);
    return existsSync(folder) ? readdirSync(folder).filter((f) => !f.endsWith(".tmp")).map((f) => join(folder, f)) : null;
  };
  const inDrafts = (n, words) =>
    (draftsOf(n) ?? []).filter((f) => {
      try {
        return readFileSync(f, "utf8").includes(words);
      } catch {
        return false; // just being replaced
      }
    }).length;
  for (const f of ["Проект 1/Статии", "Проект 2"]) mkdirSync(join(folders, f), { recursive: true });
  writeFileSync(inFolder("Проект 1", NOTES), FIRST);
  writeFileSync(inFolder("Проект 1", "писмо.txt"), LETTER);
  writeFileSync(inFolder("Проект 1", ".env"), "KEY=измислен\n");
  writeFileSync(inFolder("Проект 2", "друг.md"), "Друг проект\n");
  prepare(data, folders, programs);
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const openIt = () => open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32` });
  const project = async (w, n) => {
    if (!(await w.js(`!!document.querySelector('[data-tab="${n}"]')`))) {
      await w.click("#tab-overview");
      await w.click(`li[data-project="${n}"] .open`);
    } else await w.click(`[data-tab="${n}"] .name`);
    await w.until(`document.querySelector(".row[data-path]")`);
  };
  const openFile = async (w, path) => {
    await w.until(`document.querySelector(${JSON.stringify(row(path))})`);
    await w.click(row(path));
    await w.until(`${docInFront}===${JSON.stringify(path)} && ${record} && ${record}!=="waiting"`);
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
  const drafted = `document.querySelector("[data-draft]")?.innerText`;
  const cross = async (w) => {
    w.cross();
    await w.until(question);
  };
  // The window may be gone before the press that closes it is answered; `gone` looks at that.
  const answer = (w, what) => w.click(`dialog [data-do=${what}]`).catch((e) => { if (what !== "close-all") throw e; });
  /** From now on the removal of a draft comes late to the Rust side. */
  const slowDisk = (w) =>
    w.js(`(()=>{const now=window.fetch; window.fetch=async(to,...more)=>{
      if (String(to).includes("remove_draft")) await new Promise(r=>setTimeout(r,700));
      return now(to,...more)}})()`);
  const suddenly = async (w) => {
    const all = family(w.pid);
    w.stop();
    await w.gone();
    // WebView2 sees by itself that its window is gone, on a busy computer after a while.
    return left(all, 60_000);
  };
  const ask = (w, command, given) => w.js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)},${JSON.stringify(given)}).then(a=>a??"done",e=>e?.code??String(e))`);

  console.log("From the last key to the draft on the disk");
  let w = await openIt();
  await project(w, 1);
  await w.click(row("Статии"));
  await w.until(`document.querySelector('${row(NOTES)}')`);
  await openFile(w, NOTES);
  const times = [];
  for (let n = 1; n <= 5; n++) {
    await add(w, ` дума ${n}`);
    const at = Date.now();
    await w.type("!");
    const has = () => inDrafts(1, `дума ${n}!`);
    for (let i = 0; i < 400 && !has(); i++) await sleep(10);
    times.push(statSync(draftsOf(1)[0]).mtimeMs - at);
  }
  console.log(`     ${middleOf(times)}`);
  check("one draft for the file, and it says so", [draftsOf(1).length, (await w.js(drafted)).startsWith("Чернова от ")], [1, true]);
  check("the file is as it was", onDisk("Проект 1", NOTES), FIRST);

  console.log("A sudden end");
  await openFile(w, ".env");
  await add(w, "ТАЙНА=1");
  await w.until(`document.querySelector("[data-undrafted]")`);
  check("a file with keys gets no draft, and is told", [(await w.js(text("[data-undrafted]"))).includes("Файл с ключове"), inDrafts(1, "ТАЙНА"), draftsOf(1).length], [true, 0, 1]);
  await openFile(w, NOTES);
  await add(w, "\nѝ „незаписано“ № 7");
  await sleep(1500);
  check("nothing of it is left running", await suddenly(w), []);
  check("the disk has the old text", onDisk("Проект 1", NOTES), FIRST);
  w = await openIt();
  await w.until(`${record}==="unsaved"`);
  check("after the start the text is there, not saved", [await w.js(front), await w.js(docInFront), (await w.js(written)).includes("ѝ „незаписано“ № 7"), (await w.js(drafted)).startsWith("Върнат от чернова от ")], ["Проект 1", NOTES, true, true]);
  await w.picture("1-back");
  await sleep(1500);
  check("nothing went to the disk by itself", onDisk("Проект 1", NOTES), FIRST);
  await openFile(w, ".env");
  check("the file with keys has the text of the disk", [(await w.js(written)).trim(), await w.js(record)], ["KEY=измислен", "saved"]);
  await openFile(w, NOTES);
  await w.key("KeyS", "с", 83, CTRL);
  await w.until(`${record}==="saved"`);
  for (let i = 0; i < 100 && draftsOf(1).length; i++) await sleep(20);
  check("saved: with the line ends of the file, and no draft is left", [onDisk("Проект 1", NOTES), draftsOf(1)], [`${FIRST} дума 1! дума 2! дума 3! дума 4! дума 5!\r\nѝ „незаписано“ № 7`, []]);
  const saved = onDisk("Проект 1", NOTES);

  console.log("The end of the Windows session, and another program writes the file before the start");
  await add(w, " Мое.");
  await sleep(1500);
  check("Windows may end it, without a question", desktop(w.pid, "EndSession"), "True");
  await w.gone();
  writeFileSync(inFolder("Проект 1", NOTES), "Чуждо\r\n");
  w = await openIt();
  await w.until(`${record}==="changed"`);
  check("my text is there and the other one is not written over", [(await w.js(written)).endsWith(" Мое."), onDisk("Проект 1", NOTES)], [true, "Чуждо\r\n"]);
  writeFileSync(inFolder("Проект 1", NOTES), saved);
  await w.until(`${record}==="unsaved"`);

  console.log("Closing with text that is not saved");
  await openFile(w, ".env");
  await add(w, "ТАЙНА=2");
  await openFile(w, NOTES);
  await add(w, " Веднага");
  // At once: the draft is still to be written.
  await cross(w);
  await w.until(`document.querySelector("dialog [data-what=drafted]") && document.querySelector("dialog [data-what=no-draft]")`);
  check("it asks as before, and says what stays and what does not", [(await w.js(list("dialog [data-what=unsaved] li"))).sort(), await w.js(text("dialog [data-what=no-draft]"))], [[".env в „Проект 1“", `${NOTES} в „Проект 1“`], "Няма чернова и без запис ще се загуби: „.env“."]);
  await w.picture("2-closing");
  await answer(w, "close-all");
  await w.gone();
  check("closed without saving: the disk is as it was, the draft has the last word", [onDisk("Проект 1", NOTES), onDisk("Проект 1", ".env"), inDrafts(1, "Мое. Веднага"), inDrafts(1, "ТАЙНА")], [saved, "KEY=измислен\n", 1, 0]);
  w = await openIt();
  await w.until(`${record}==="unsaved"`);
  check("and it is there at the next start", (await w.js(written)).endsWith(" Мое. Веднага"));

  console.log("Closing the tab of a project");
  await add(w, " И таб");
  await w.click(`[data-tab="1"] .close`);
  await w.until(`document.querySelector("dialog [data-what=drafted]")`);
  await answer(w, "close-all");
  await w.until(`!${question}`);
  check("the tab goes", await w.js(tabs), ["Проект 2"]);
  await sleep(300);
  check("the draft has the last word, and the page can write no other", [inDrafts(1, "Веднага И таб"), await ask(w, "plugin:desk-files|list_drafts", { root: 1 })], [1, "unknownRoot"]);
  await project(w, 1);
  await w.until(`${record}==="unsaved"`);
  check("opened again: the text is there", (await w.js(written)).endsWith(" Веднага И таб"));
  await slowDisk(w);
  await w.click(`[data-tab="1"] .close`);
  await answer(w, "save-all");
  await w.until(`!${question}`);
  await sleep(1500);
  check("saved when it was closed: on the disk, and no draft", [onDisk("Проект 1", NOTES), draftsOf(1)], [`${saved} Мое. Веднага И таб`, []]);

  await project(w, 1);
  await w.until(`${record}==="saved"`);
  await openFile(w, NOTES);
  await add(w, " Край");
  await sleep(1500);
  await cross(w);
  await answer(w, "save-all");
  await w.gone();
  check("the same for the window", [onDisk("Проект 1", NOTES), draftsOf(1)], [`${saved} Мое. Веднага И таб Край`, []]);
  w = await openIt();

  console.log("Изпрати откъса: who can get it");
  writeFileSync(join(data, "profiles/codex-personal/stand-in.txt"), "record");
  writeFileSync(join(data, "profiles/claude-personal/received.txt"), "");
  writeFileSync(join(data, "profiles/codex-work/received.txt"), "");
  const received = (account) => readFileSync(join(data, `profiles/${account}/received.txt`), "utf8");
  const session = async (w, account, way = "terminal") => {
    await w.make(account, account.startsWith("codex") ? way : undefined);
    await w.click("article [data-do=start]");
    await w.until(way === "terminal" ? `${screen}.some(l=>l.startsWith("[updates off"))` : `document.querySelector(".talk textarea")`);
  };
  /** Marks the whole text in front and opens the box. */
  const offer = async (w) => {
    await w.js(`document.querySelector(".cm-content").focus()`);
    await w.key("KeyA", "a", 65, CTRL);
    await w.key("KeyE", "е", 69, CTRL_SHIFT);
    await w.until(box);
  };
  const choose = (w, name) => w.js(`[...document.querySelectorAll("dialog [data-recipient]")].find(e=>e.querySelector("b").innerText===${JSON.stringify(name)}).querySelector("input").click()`);
  await project(w, 2);
  await session(w, "claude-work"); // Сесия 1 of project 2
  await project(w, 1);
  await openFile(w, "писмо.txt");
  check("without a mark the button does nothing", await w.js(`document.querySelector("[data-do=send]").disabled`));
  await offer(w);
  check("nobody runs in this project: nobody is offered", [await w.js(recipients), await w.js(`!!document.querySelector("dialog [data-note=nobody]")`), await w.js(`document.querySelector("dialog [data-do=hand]").disabled`)], [[], true, true]);
  await w.click("dialog [data-do=cancel]");
  await session(w, "claude-personal"); // Сесия 1, takes a paste
  await session(w, "claude-work"); // Сесия 2, does not
  await session(w, "codex-work"); // Сесия 3, takes a paste
  await session(w, "codex-personal", "conversation"); // Сесия 4
  await w.until(`${standing(5)}.startsWith("пуснат ")`);
  await w.make("claude-personal"); // Сесия 5, not started
  await w.until(`document.querySelector("[data-session='6']")`);
  await w.click("[data-session='3'] button");
  await w.until(`${screen}.length`);
  await offer(w);
  check("those of this project that run, the one in front first", await w.js(recipients), [["Сесия 2", true], ["Сесия 1", false], ["Сесия 3", false], ["Сесия 4", false]]);
  const offered = await w.js(`${box}.value`);
  check("the exact text, without the hidden signs", offered, "Файл: писмо.txt\nРедове: 1–4\n\nКаза ѝ: „Ела!“ № 5\nВтори ред[201~\n\nПоследен – с тире.");
  check("and says that it waits there for an Enter", (await w.js(text("dialog"))).includes("Точно този текст се поставя в сесията и не се изпраща. Ти натискаш Enter там."));
  await w.picture("3-box");
  await w.picture("4-box-dark", true);

  console.log("A program that does not take a paste");
  const quiet = await w.js(screen);
  await w.click("dialog [data-do=hand]");
  await w.until(`document.querySelector("dialog [role=alert]")`);
  check("it is refused in words, without the text, and nothing is typed", [await w.js(text("dialog p[role=alert]")), await w.js(screen)], ["Не е предаден: Програмата в тази сесия не приема поставен текст. В терминала не е написано нищо.", quiet]);
  await w.picture("5-refused");

  console.log("A program that does");
  await choose(w, "Сесия 1");
  await w.js(`${box}.value.length`);
  await w.click("dialog [data-do=hand]");
  await w.until(`!${box}`);
  await w.until(`${screen}.some(l=>l.includes("Не е изпратено"))`);
  const pasted = `\x1b[200~${offered.replaceAll("\n", "\r")}\x1b[201~`;
  check("whole, as one paste, and no Enter", received("claude-personal"), pasted);
  check("its session is in front, with the keyboard in it", [await w.js(`document.querySelector("[data-session] [aria-selected=true] .name").innerText`), await w.js(inTerminal)], ["Сесия 1", true]);
  await sleep(300);
  check("and the keyboard stays there", await w.js(inTerminal));
  await w.picture("6-handed");
  await w.key("KeyE", "E", 69, CTRL_SHIFT);
  await sleep(200);
  check("Ctrl+Shift+E in a terminal opens no box", await w.js(`!!${box}`), false);
  const before = received("claude-personal").length;
  await w.key("Enter", "Enter", 13);
  await w.until(`${screen}.some(l=>l==="[изпратено]")`);
  check("the Enter of the user sends it", received("claude-personal").slice(before).endsWith("\r"));

  console.log("The place of the sessions is hidden, and the next one gets the text");
  await w.click(".places > section:nth-of-type(2) .line > button:last-child");
  await offer(w);
  check("offered to the same as the last time", (await w.js(recipients)).find(([, on]) => on)[0], "Сесия 1");
  await choose(w, "Сесия 3");
  await w.click("dialog [data-do=hand]");
  await w.until(`!${box} && ${screen}.some(l=>l.includes("Не е изпратено"))`);
  await w.until(inTerminal);
  check("it is shown, and Codex in a terminal has it too", [received("codex-work"), await w.js(inTerminal)], [pasted, true]);

  console.log("A conversation with Codex");
  const line = `document.querySelector(".talk textarea")`;
  const turns = () => readFileSync(join(data, "profiles/codex-personal/record.jsonl"), "utf8").split("\n").filter((l) => l.startsWith("client ") && l.includes('"turn/start"')).length;
  await w.click("[data-session='5'] button");
  await w.until(line);
  await w.js(`${line}.focus()`);
  await w.type("Моя дума");
  await w.click("[data-session='2'] button");
  await offer(w);
  await choose(w, "Сесия 4");
  await w.click("dialog [data-do=hand]");
  await w.until(`!${box} && ${line}`);
  await w.until(`document.activeElement===${line}`);
  check("the text is in its line, below what was typed there, and the keyboard is at its end", [await w.js(`${line}.value`), await w.js(`${line}.selectionStart===${line}.value.length`)], [`Моя дума\n${offered}`, true]);
  await sleep(500);
  check("and nothing is sent", [turns(), await w.js(`${line}.value.length>0`), await w.js(`document.querySelector(".panel").dataset.turn`)], [0, true, "none"]);
  await w.picture("8-conversation");
  await w.key("Enter", "Enter", 13);
  await w.until(`${line}.value===""`);
  await sleep(500);
  check("the Enter of the user sends it", turns(), 1);

  console.log("A session that ends while the box is open");
  await offer(w);
  await choose(w, "Сесия 1");
  const one = family(w.pid).filter((p) => p.name === "claude.exe");
  const length = received("claude-personal").length;
  for (const p of one) execFileSync("taskkill", ["/F", "/PID", `${p.id}`], { stdio: "ignore" });
  await w.until(`${recipients}.length===2`);
  check("it is not among them any more, and no other is chosen in its place", [await w.js(recipients), await w.js(`document.querySelector("dialog [data-do=hand]").disabled`), received("claude-personal").length], [[["Сесия 4", false], ["Сесия 3", false]], true, length]);
  await w.click("dialog [data-do=cancel]");

  console.log("The text is written nowhere");
  const all = (folder) => readdirSync(folder, { withFileTypes: true, recursive: true }).filter((f) => f.isFile()).map((f) => join(f.parentPath, f.name));
  const holds = (file) => {
    let bytes;
    try {
      bytes = readFileSync(file);
    } catch {
      return "held"; // by the open window
    }
    return ["Последен – с тире", "Каза ѝ"].some((s) => bytes.includes(Buffer.from(s)) || bytes.includes(Buffer.from(s, "utf16le")));
  };
  await w.click("article [data-do=end]").catch(() => {});
  await w.cross();
  await w.until(question);
  await answer(w, "close-all");
  await w.gone();
  // Without the folders of the accounts: there the stand-ins keep what they got.
  const found = all(data).filter((f) => !f.startsWith(join(data, "profiles"))).map((f) => [f.slice(data.length), holds(f)]).filter(([, h]) => h);
  const kept = ([file]) => /^\\kept\\.*\.kept$/.test(file);
  check("not in the database, not in a draft, not in what WebView2 keeps", found.filter((f) => !kept(f)), []);
  check("only in the kept texts of the sessions that got it", found.filter(kept).length > 0);

  console.log("What is written in a file while a session starts");
  w = await openIt();
  await project(w, 1);
  await openFile(w, NOTES);
  // The start comes late, as on a computer that has work.
  await w.js(`(()=>{const now=window.fetch; window.fetch=async(to,...more)=>{
    if (/(plan_session|desk-terminal\\|open)$/.test(decodeURIComponent(String(to)))) await new Promise(r=>setTimeout(r,1500));
    return now(to,...more)}})()`);
  /** Letter after letter until the program is there, and twenty more. Says how many came before it. With
   * TRIAL_LATE each look between two letters waits for the late answers, so only a few come before it. */
  const writes = async (letter, ready) => {
    let early = 0;
    for (; early < 400 && !(await w.js(`!!(${ready})`)); early++) await w.type(letter);
    for (let i = 0; i < 20; i++) await w.type(letter);
    return early;
  };
  // Letters that the file did not have.
  const inFile = async (letter) => (await w.js(written)).split(letter).length - 1;
  const inEditor = `!!document.activeElement?.closest(".cm-content")`;

  const turnsBefore = turns();
  await w.make("codex-personal", "conversation");
  await w.click("article [data-do=start]");
  await w.click(".cm-content");
  let early = await writes("щ", line);
  check("a conversation: every letter is in the file, none in its line, and nothing is sent", [early > (process.env.TRIAL_LATE ? 0 : 5), await inFile("щ"), await w.js(`${line}.value`), await w.js(inEditor), turns()], [true, early + 20, "", true, turnsBefore]);

  await w.make("claude-personal");
  await w.click("article [data-do=start]");
  await w.click(".cm-content");
  early = await writes("ц", `${screen}.some(l=>l.startsWith("[updates off"))`);
  await sleep(500);
  check("a terminal: every letter is in the file, and the program got none", [early > (process.env.TRIAL_LATE ? 0 : 5), await inFile("ц"), received("claude-personal").includes("ц"), await w.js(inEditor)], [true, early + 20, false, true]);

  const started = `${text("[data-place] .second")}?.includes("пуснат")`;
  await w.click("[data-new=terminal]");
  await w.until(`${plains}.length===1 && ${started}`);
  await w.click(".cm-content");
  await w.key("KeyN", "т", 78, CTRL_SHIFT);
  await w.until(`${plains}.length===2`);
  await w.until(`${screen}.some(l=>l.startsWith("PS "))`);
  await sleep(500);
  await w.type("юю");
  await w.until(`${screen}.some(l=>l.includes("юю"))`).catch(() => {});
  check("a new terminal asked for from the file has the keyboard, and the file gets nothing", [await w.js(inTerminal), await w.js(`${screen}.some(l=>l.includes("юю"))`), await inFile("ю")], [true, true, 0]);
  await w.js(`document.querySelector(".cm-content").focus()`);
  await w.key("KeyS", "с", 83, CTRL);
  await w.until(`${record}==="saved"`);

  console.log("The folder of a project is gone, and comes back");
  await project(w, 2);
  await openFile(w, "друг.md");
  await add(w, "чака папката");
  await w.make("codex-personal", "conversation");
  for (let i = 0; i < 400 && !inDrafts(2, "чака папката"); i++) await sleep(10);
  await cross(w);
  await answer(w, "close-all");
  await w.gone();
  const away = inFolder("Няма го", "");
  renameSync(inFolder("Проект 2", ""), away);
  w = await openIt();
  await w.click(`[data-tab="2"] .name`);
  await w.until(`document.querySelector("[data-do=files-again]")`);
  /** What the session, the bar and the place of the files say. */
  const stands = `[document.querySelector("article [role=alert]")?.innerText??"",!!document.querySelector("article [data-do=start]"),[...document.querySelectorAll("footer .bad")].some(e=>e.innerText==="Папката не е намерена."),document.querySelector("section .kept")?.innerText??""]`;
  const seen = async (what, expected) => {
    await w.until(`JSON.stringify(${stands})===${JSON.stringify(JSON.stringify(expected))}`).catch(() => {});
    check(what, await w.js(stands), expected);
  };
  await seen("the session, the bar and the files say it, and that a text is kept", ["Папката не съществува.", false, true, "Незаписани текстове, пазени като чернови: 1. Ще ги видиш в редактора, щом папката се отвори."]);
  await w.picture("9-folder-gone");
  renameSync(away, inFolder("Проект 2", ""));
  await w.click("[data-do=files-again]");
  await w.until(`${record}==="unsaved"`);
  check("back: the text is there", (await w.js(written)).includes("чака папката"));
  await seen("and the session can start, without going to another project", ["", true, false, ""]);
  // The same while the window is open: the tree follows the folder, and nothing is pressed.
  renameSync(inFolder("Проект 2", ""), away);
  await seen("it goes while the window is open: the session and the bar say it", ["Папката не съществува.", false, true, ""]);
  await project(w, 1);
  await w.click(`[data-tab="2"] .name`);
  await seen("another project and back: they still do", ["Папката не съществува.", false, true, ""]);
  renameSync(away, inFolder("Проект 2", ""));
  await seen("it is back: the session can start, with nothing pressed", ["", true, false, ""]);
  /** The file in front is there again, with its text that is not saved. */
  const whole = async (what) => {
    await w.until(`${record}==="unsaved"`).catch(() => {});
    check(what, [await w.js(record), (await w.js(written)).includes("чака папката")], ["unsaved", true]);
  };
  await whole("and nothing says that the file is gone, and its text is there");
  // With the files folded away nobody follows it: then it is asked when the user is back in the window.
  await w.click(".places > section:nth-of-type(1) [data-do=fold]");
  renameSync(inFolder("Проект 2", ""), away);
  await project(w, 1);
  await w.click(`[data-tab="2"] .name`);
  await seen("gone with the files folded away: they say it after another project", ["Папката не съществува.", false, true, ""]);
  renameSync(away, inFolder("Проект 2", ""));
  await w.js(`void window.dispatchEvent(new Event("focus"))`);
  await seen("back, and the user comes back to the window", ["", true, false, ""]);
  await whole("and the file is there again too");
  await w.click(".places > section:nth-of-type(1) [data-unfold]");
  renameSync(inFolder("Проект 2", ""), away);
  await w.until(`${record}==="gone"`);
  await project(w, 1);
  renameSync(away, inFolder("Проект 2", ""));
  await w.click(`[data-tab="2"] .name`);
  await whole("back while another project was in front: the file is there, when one comes to it");
  await seen("and the session can start", ["", true, false, ""]);
  // Pressed before the window knows that the folder has gone: then the check before the start says it.
  // Away for less than two looks of the files, which do not see that, and for longer; and while
  // nobody follows the folder, because the files are folded away.
  await w.make("claude-personal");
  for (const [time, words] of [[600, "for a moment"], [4000, "for longer"], [4000, "for longer, the files folded away"]]) {
    if (words.endsWith("folded away")) await w.click(".places > section:nth-of-type(1) [data-do=fold]");
    await w.until(`document.querySelector("article [data-do=start]")?.disabled===false`);
    renameSync(inFolder("Проект 2", ""), away);
    await w.click("article [data-do=start]");
    await seen(`„Пусни“ pressed as the folder goes ${words}: the session says it`, ["Папката не съществува.", false, true, ""]);
    await sleep(time);
    check("and says it once", await w.js(`[...document.querySelectorAll("article [role=alert]")].map(e=>e.innerText)`), ["Папката не съществува."]);
    renameSync(away, inFolder("Проект 2", ""));
    await seen("it is back: the words go by themselves, and it can be pressed again", ["", true, false, ""]);
    await whole("and the file is there");
  }
  await w.click(".places > section:nth-of-type(1) [data-unfold]");

  console.log("Removing a project");
  await project(w, 2);
  await openFile(w, "друг.md");
  await add(w, "остава");
  await project(w, 1);
  await openFile(w, NOTES);
  await add(w, "отива си");
  await w.click(`[data-tab="1"] .close`);
  await answer(w, "close-all");
  await w.until(`!${question}`);
  await w.until(`!document.querySelector('[data-tab="1"]')`);
  await sleep(300);
  await w.click("#tab-overview");
  await w.click(`li[data-project="1"] [data-do=ask]`);
  await w.until(`document.querySelector("li[data-project='1'] [data-what=drafts]")`);
  check("it says that a text goes too, also when the tab is closed", await w.js(text("li[data-project='1'] [data-what=drafts]")), "Незаписани текстове, пазени като чернови: 1. Те ще се изтрият.");
  await w.picture("7-remove");
  await w.click(`li[data-project="1"] [data-do=remove]`);
  await w.until(`!document.querySelector('li[data-project="1"]')`);
  check("its drafts are gone, those of the other are not", [draftsOf(1), inDrafts(2, "остава"), onDisk("Проект 1", NOTES).includes("отива си")], [null, 1, false]);
  await w.click(`li[data-project="2"] [data-do=ask]`);
  await w.click(`li[data-project="2"] [data-do=remove]`);
  await w.until(question);
  check("an open one: it asks, and does not promise a draft", [await w.js(`!!document.querySelector("dialog [data-what=drafted]")`), (await w.js(text("dialog"))).includes("написаното след последния запис се губи")], [false, true]);
  await answer(w, "close-all");
  await w.until(`!document.querySelector('li[data-project="2"]')`);
  check("and its drafts are gone", draftsOf(2), null);
  check("the page can name no folder and no other number", [await ask(w, "count_drafts", { project: "C:\\" }).then((a) => typeof a), await ask(w, "plugin:desk-files|list_drafts", { root: 9 })], ["string", "unknownRoot"]);
  await w.close();
});
