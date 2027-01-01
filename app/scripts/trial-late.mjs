// Somebody presses, and does not wait for the answer of the program: `npm run trial:late`. The
// answers that matter are held back by name, for longer than anybody waits before the next press.
// Claude Code is a stand-in; the plain terminal is a real Windows PowerShell with a history of the
// trial, and it is given letters and no Enter. Everything in it is made up.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { began, check, named, open, place, prepare, screen, sleep, standing, trial } from "./window.mjs";

const HELD = 1500;
const CTRL = 2;
const CTRL_SHIFT = 10;
const row = (n) => `[data-path="файл ${n}.md"]`;
const doc = (n) => `.tab[data-doc="файл ${n}.md"]`;
const START = "article [data-do=start]";
/** Where the keyboard is, in one word. */
const keyboard = `(()=>{const e=document.activeElement;return e.matches(".cm-content")?"file":e.closest(".terminal")?"terminal":e.closest("[role=menu]")?"menu":e.closest(".tree, [role=tree]")?"tree":e===document.body?"nowhere":e.dataset.do??e.tagName})()`;
const inFile = `document.querySelector(".cm-content")?.innerText.trim()`;
const fileInFront = `document.querySelector(".tab[data-doc].front")?.dataset.doc`;
const read = (n) => `${fileInFront}==="файл ${n}.md" && document.querySelector("footer [data-record]")?.dataset.record==="saved"`;
/** What the plain terminal or the stand-in in front shows of the letters. */
const inTerminal = (letter) => `${screen}.join("").split("${letter}").length-1`;

await trial(async () => {
  const [data, folders, programs] = ["данни", "Моите проекти", "програми"].map((n) => join(place, n));
  for (const p of [1, 2]) mkdirSync(join(folders, `Проект ${p}`), { recursive: true });
  for (let n = 1; n <= 6; n++) writeFileSync(join(folders, "Проект 1", `файл ${n}.md`), `Ред ${n}\n`);
  const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
  writeFileSync(join(folders, "Проект 1", "снимка.png"), Buffer.from(DOT, "base64"));
  prepare(data, folders, programs);
  // The stand-in writes there all that it is given.
  const received = join(data, "profiles", "claude-work", "received.txt");
  writeFileSync(received, "");
  const pastes = () => readFileSync(received, "utf8").split("\x1b[200~").length - 1;
  const nameOfPath = Object.keys(process.env).find((k) => k.toUpperCase() === "PATH");
  const w = await open(data, { [nameOfPath]: `${programs};${process.env.SystemRoot}\\System32`, APPDATA: join(place, "история") });
  await w.js(`(()=>{const now=window.fetch;window.held=[];window.stuck=null;window.refused=null;window.fetch=async(to,...more)=>{const name=decodeURIComponent(String(to?.url??to));window.opened=(window.opened??0)+name.endsWith("desk-terminal|open");if(window.refused&&name.endsWith(window.refused.name)){window.refused.times++;if(window.refused.times<=window.refused.first)return new Response(JSON.stringify("Отказано за проба."),{status:200,headers:{"Content-Type":"application/json","Tauri-Response":"error"}})}const answer=await now(to,...more);if(window.stuck&&name.endsWith(window.stuck.name))await window.stuck.freed;if(window.held.some((n)=>name.endsWith(n)))await new Promise((r)=>setTimeout(r,${HELD}));return answer}})()`);
  const hold = (...names) => w.js(`void(window.held=${JSON.stringify(names)})`);
  /** An answer that does not come at all, as from a disk that hangs, until `free`. */
  const stuck = (name) => w.js(`void(window.stuck={name:${JSON.stringify(name)}},window.stuck.freed=new Promise(r=>window.stuck.free=r))`);
  const free = () => w.js("void(window.stuck.free(),window.stuck=null)");
  /** As from the keyboard, as fast as somebody writes. */
  const letters = async (letter, times) => {
    for (let i = 0; i < times; i++) {
      const k = { key: letter, code: "KeyF", windowsVirtualKeyCode: 70 };
      await w.send("Input.dispatchKeyEvent", { type: "keyDown", text: letter, ...k });
      await w.send("Input.dispatchKeyEvent", { type: "keyUp", ...k });
      await sleep(80);
    }
  };
  // With TRIAL_LATE each of the questions that follow one another comes later still.
  const later = () => sleep(HELD + 400 + 4 * Number(process.env.TRIAL_LATE ?? 0));
  const openFile = async (n) => {
    await w.click(row(n));
    await w.until(read(n));
  };
  const startIt = async () => {
    await w.until(`document.querySelector("${START}")?.disabled===false`);
    await w.click(START);
    await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  };

  await w.click(`[data-tab="1"] .name`);
  await w.until(`document.querySelector('${row(1)}')`);
  await w.make("claude-personal");
  await startIt();

  console.log("A file is pressed, and one goes on in the terminal");
  await hold("|read");
  await w.click(row(1));
  await sleep(200);
  await w.click(".terminal");
  await letters("а", 25);
  await later();
  check("the file is there", await w.js(fileInFront), "файл 1.md");
  check("the letters are in the terminal, and none in the file", [await w.js(inTerminal("а")), await w.js(inFile), await w.js(keyboard)], [25, "Ред 1", "terminal"]);

  console.log("A file is pressed, and one waits for it");
  await w.click(row(2));
  await later();
  check("after one press the file has the keyboard", [await w.js(fileInFront), await w.js(keyboard)], ["файл 2.md", "file"]);
  await w.click(row(3));
  await sleep(150);
  await w.click(row(3));
  await later();
  check("and after two presses", [await w.js(fileInFront), await w.js(keyboard)], ["файл 3.md", "file"]);
  await w.key("KeyP", "p", 80, CTRL);
  await w.until(`document.querySelector("dialog input")`);
  await w.type("файл 4");
  await w.until(`document.querySelector("dialog #desk-hit-0")?.innerText.includes("файл 4")`);
  await w.key("Enter", "Enter", 13);
  await later();
  check("and chosen by its name", [await w.js(fileInFront), await w.js(keyboard)], ["файл 4.md", "file"]);

  console.log("One writes before the file has come");
  await w.click(row(5));
  await sleep(150);
  await letters("б", 5);
  await later();
  await w.click(`${doc(4)} [role=tab], ${doc(4)}`);
  await sleep(300);
  check("nothing of it is in the file that was there before", await w.js(inFile), "Ред 4");
  await hold();

  console.log("A new session is asked for, and one goes on in a file");
  await openFile(6);
  await hold("add_session");
  await w.click("[data-new=claude-code]");
  await sleep(150);
  await w.click(".cm-content");
  await w.key("End", "End", 35, CTRL);
  await letters("в", 25);
  await later();
  check("the session is there", (await w.js(named)).length, 2);
  check("the letters are in the file, all of them", [await w.js(`${inFile}.split("в").length-1`), await w.js(keyboard)], [25, "file"]);
  await w.key("Enter", "Enter", 13);
  await sleep(500);
  check("Enter is of the file, and starts nothing", await w.js(standing(2)), "не е пусната · още няма разговор");

  console.log("A new session is asked for, and one waits for it");
  await w.click("[data-new=claude-code]");
  await later();
  check("its button has the keyboard", [(await w.js(named)).length, await w.js(keyboard)], [3, "start"]);

  console.log("A terminal is asked for, and one goes on in a file");
  await hold("check_terminal");
  await w.click("[data-new=terminal]");
  await sleep(150);
  await w.click(".cm-content");
  await w.key("End", "End", 35, CTRL);
  await letters("г", 30);
  await later();
  await w.until(`${screen}.some(r=>r.startsWith("PS "))`);
  check("the letters are in the file, and none in PowerShell", [await w.js(`${inFile}.split("г").length-1`), await w.js(inTerminal("г")), await w.js(keyboard)], [30, 0, "file"]);
  await w.click("[data-new=terminal]");
  await later();
  await w.until(`${screen}.some(r=>r.startsWith("PS "))`);
  check("one that is waited for has the keyboard", await w.js(keyboard), "terminal");
  await hold();

  console.log("A tab is pressed, and then its menu by the key");
  await hold("plan_session");
  await w.choose(3);
  await w.key("KeyM", "m", 77, CTRL_SHIFT);
  await w.until(`document.querySelector("[role=menu]")`);
  await later();
  check("the menu keeps the keyboard when the button comes", [await w.js(`!!document.querySelector("${START}")`), await w.js(keyboard)], [true, "menu"]);
  await w.key("Enter", "Enter", 13);
  await sleep(500);
  check("Enter is of the menu, and starts nothing", await w.js(`[!!document.querySelector(".sessions-row input"),${standing(3)}]`), [true, "не е пусната · още няма разговор"]);
  await w.key("Escape", "Escape", 27);
  await w.choose(2);
  await w.choose(3);
  await later();
  check("a tab that is waited for has the keyboard on its button", await w.js(keyboard), "start");
  await hold();

  console.log("Another tab, and one writes at once");
  await hold("choose_session", "project_sessions", "plan_session", "seen_accounts");
  await w.click(`[data-at="session-1"] [role=tab]`);
  await letters("д", 5);
  await later();
  check("the letters are in the session that was pressed", await w.js(inTerminal("д")), 5);
  await hold();

  const LETTERS = 25;
  const goesOn = async (letter) => {
    await sleep(150);
    await w.click(".terminal");
    await letters(letter, LETTERS);
    await later();
  };
  console.log("A name is given, and one goes on in the terminal");
  await hold("rename_session");
  await w.menu("rename");
  await w.type("Друго име");
  await w.key("Enter", "Enter", 13);
  await goesOn("ж");
  check("the session has its name, and the letters are in the terminal", [(await w.js(named))[0], await w.js(inTerminal("ж"))], ["Друго име", LETTERS]);
  await hold("|rename");
  await openFile(1);
  await w.js(`document.querySelector(".tree [role=tree]").focus()`);
  await w.key("F2", "F2", 113);
  await w.until(`document.querySelector("#desk-files-name")`);
  await w.type("файл 7.md");
  await w.key("Enter", "Enter", 13);
  await goesOn("з");
  check("the file has its name, and the letters are in the terminal", [await w.js(`!!document.querySelector('${row(7)}')`), await w.js(inTerminal("з"))], [true, LETTERS]);
  await hold("|create_folder");
  await w.click(".tree [data-do=folder]");
  await w.until(`document.querySelector("#desk-files-name")`);
  await w.type("нова");
  await w.key("Enter", "Enter", 13);
  await sleep(500);
  check("a second Enter is not a second folder: the first one is seen to be heard", await w.js(`document.querySelector(".tree form [data-control=main]").disabled`));
  await w.key("Enter", "Enter", 13);
  await sleep(2 * HELD);
  check("and there is one, with no complaint", await w.js(`[!!document.querySelector('[data-path="нова"]'),document.querySelector(".tree [role=alert]")?.innerText??""]`), [true, ""]);
  await hold();

  console.log("A session is closed, and one goes on in another project, or in another session");
  const row1 = `[...document.querySelectorAll(".sessions-row [data-at]")].map(t=>t.dataset.at)`;
  const front = `document.querySelector(".sessions-row [role=tab][aria-selected=true]")?.closest("[data-at]").dataset.at`;
  const toProject = (n) => w.click(`[data-tab="${n}"] .name`);
  const terminals = await w.js(`${row1}.filter(t=>t.startsWith("terminal"))`);
  await toProject(2);
  await w.make("claude-personal");
  await w.make("claude-personal");
  const second = [["session-4", "session-5"], "session-5"];
  check("the other project has two", [await w.js(row1), await w.js(front)], second);
  await toProject(1);
  await w.choose(2);
  await hold("close_session");
  await w.menu("close");
  await sleep(200);
  await toProject(2);
  await later();
  check("it keeps its own sessions, and its own one in front", [await w.js(row1), await w.js(front)], second);
  await hold();
  await toProject(1);
  check("and the first one has the rest of its own", await w.js(row1), ["session-1", "session-3", ...terminals]);
  await w.choose(3);
  await hold("close_session");
  await w.menu("close");
  await sleep(200);
  await w.click(`[data-at="session-1"] [role=tab]`);
  await sleep(100);
  await w.click(".terminal");
  await letters("и", LETTERS);
  await later();
  check("the one that was pressed stays in front, with the letters", [await w.js(row1), await w.js(front), await w.js(inTerminal("и"))], [["session-1", ...terminals], "session-1", LETTERS]);
  await hold();

  console.log("A session is stopped, and one goes on in a file");
  await openFile(2);
  await hold("|end");
  await w.click("article [data-do=end]");
  await sleep(300);
  if (await w.js(`!!document.querySelector("article [data-do=yes]")`)) await w.click("article [data-do=yes]");
  await sleep(100);
  await w.click(".cm-content");
  await w.key("End", "End", 35, CTRL);
  await letters("к", LETTERS);
  await later();
  check("all letters are in the file", [await w.js(`${inFile}.split("к").length-1`), await w.js(keyboard)], [LETTERS, "file"]);
  await hold();

  console.log("What would be started is refused once, and nobody goes away and back");
  // A project that comes to the front asks once. A press on the tab of a session asks twice.
  await w.js(`void(window.refused={name:"plan_session",first:1,times:0})`);
  await toProject(2);
  await w.until(`document.querySelector("article [role=alert]")?.innerText==="Отказано за проба."`);
  check("it says why, and there is no „Пусни“", await w.js(`!!document.querySelector("${START}")`), false);
  await sleep(8000);
  check("then „Пусни“ comes by itself, and the reason goes", await w.js(`[document.querySelector("${START}")?.disabled,!!document.querySelector("article [role=alert]")]`), [false, false]);
  await sleep(6000);
  check("and it is not asked any more", await w.js("window.refused.times"), 2);
  await w.js("void(window.refused=null)");

  console.log("Another account is pressed in a new session, and its start at once");
  const markers = ["claude-personal", "claude-work"].map((a) => readFileSync(join(data, "profiles", a, "project-desk-marker.txt"), "utf8").trim());
  await toProject(2);
  await hold("choose_session");
  await w.click(`[data-at="session-4"] [role=tab]`);
  await w.until(`document.querySelector("input[name=account][value=claude-work]") && document.querySelector("${START}")?.disabled===false`);
  await w.click("input[name=account][value=claude-work]");
  await w.click(START);
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  const said = await w.js(`${screen}.join("")`);
  check("it starts with the account that was pressed", [markers.map((m) => said.includes(`[${m}]`)), await w.js(`document.querySelector('[data-at="session-4"] .account').innerText`)], [[false, true], "Служебен"]);
  await hold();

  console.log("The same, and the choice cannot be written at all");
  await stuck("choose_session");
  await w.click(`[data-at="session-5"] [role=tab]`);
  await w.until(`document.querySelector("input[name=account][value=claude-work]") && document.querySelector("${START}")?.disabled===false`);
  await w.click("input[name=account][value=claude-work]");
  await w.click(START);
  await sleep(7000);
  check("the window says it, starts nothing, and one can press again", [await w.js(`document.querySelector("article [role=alert]")?.innerText??""`), await w.js(`document.querySelector("${START}")?.disabled`), await w.js(standing(5))], ["Изборът още не е записан: дискът не отговаря. Нищо не е пуснато, опитай пак след малко.", false, "не е пусната · още няма разговор"]);
  await free();
  await w.until(`document.querySelector('[data-at="session-5"] .account')?.innerText==="Служебен"`);
  await w.click(START);
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  const then = await w.js(`${screen}.join("")`);
  check("and then it starts with that account", markers.map((m) => then.includes(`[${m}]`)), [false, true]);

  console.log("The account is asked about and no answer comes; „Опитай пак“, and then both come");
  await w.make("claude-work");
  await w.until(`document.querySelector("${START}")?.disabled===false`);
  await stuck("check_account");
  const opened = await w.js("window.opened");
  await w.click(START);
  await sleep(13000);
  check("for a while nothing is said of it", await w.js(`!!document.querySelector("[data-what=late]")`), false);
  const again = `document.querySelector("article [data-what=late] [data-do=try-again]")`;
  await w.until(again);
  await sleep(3000);
  check("then there are words and a button, and nothing has started", [await w.js(`${again}.innerText`), await w.js("window.opened")], ["Опитай пак", opened]);
  await w.js(`${again}.click()`);
  await sleep(2000);
  await free();
  await w.until(`${began} && ${screen}.some(r=>r.startsWith("[events:"))`);
  await sleep(2000);
  check("one program was started, not two", await w.js("window.opened"), opened + 1);
  await w.menu("close");

  console.log("A turn of the table is given, and one goes on in another session, or in another project");
  const press = async (selector) => {
    await w.until(`document.querySelector(${JSON.stringify(selector)})?.disabled===false`);
    await w.click(selector);
  };
  await w.size(1700, 1250);
  await press(".wide [data-do=table]");
  await press(".tables [data-do=new]");
  await w.click("[data-field=question]");
  await w.type("Откъде да започнем?");
  for (const n of [4, 5]) await w.click(`.tables [data-seat="${n}"]`);
  await press(".tables [data-do=begin]");
  /** To the first seat, session 4: the press, and at once away from the question. */
  const turn = async (button) => {
    await press(button);
    await w.until(`document.querySelector("dialog [data-is=text]")`);
    await press("dialog [data-do=act]");
    await sleep(200);
    await w.key("Escape", "Escape", 27);
  };
  const isPut = `document.querySelector(".table [data-is=turn] [role=status]")?.innerText.startsWith("Текстът е поставен в сесията")`;
  await w.choose(5);
  await hold("desk-table|give");
  await turn(`.table [data-seat="0"] [data-do=give]`);
  // No word of the text has this letter.
  await goesOn("ы");
  check("the text is put, and the session that he writes in stays in front with all letters", [pastes(), await w.js(isPut), await w.js(front), await w.js(inTerminal("ы"))], [1, true, "session-5", LETTERS]);
  await turn(".table [data-is=turn] [data-do=again]");
  await toProject(1);
  await w.click(".cm-content");
  await letters("м", LETTERS);
  await later();
  check("also from another project, which stays as it is", [pastes(), await w.js(front), await w.js(`${inFile}.split("м").length-1`)], [2, "session-1", LETTERS]);
  await hold();
  await toProject(2);
  await w.until(`document.querySelector(".table [data-is=turn]")`);
  check("and the table says it", await w.js(isPut));

  // Session 5 is in front, and one writes in it while session 4 gets the text of a task.
  console.log("A task is handed over, and one goes on in another session");
  await w.choose(4);
  await w.menu("lead");
  await press(".wide [data-do=tasks]");
  await press("[data-view=create]");
  await w.click("[data-field=proposal]");
  await w.type(readFileSync(join(import.meta.dirname, "../../panels/tasks/trial/example.txt"), "utf8").replaceAll("\r", ""));
  await press("[data-do=read]");
  await w.until(`document.querySelector('[data-draft="3"] [data-field=session]')`);
  for (const n of [0, 1, 2, 3])
    await w.js(`(()=>{const e=document.querySelector('[data-draft="${n}"] [data-field=session]');e.value=[...e.options].find(o=>o.value==="4").value;e.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await press("[data-do=approve]");
  await w.click('[data-task="1"]');
  await press("[data-do=hand-over]");
  await w.choose(5);
  await w.until(`document.querySelector("[data-do=give]")`);
  await hold("desk-tasks|take", "session_rests");
  await press("[data-do=give]");
  await goesOn("э");
  await later();
  check("the text is put, and the session that he writes in stays in front with all letters", [pastes(), await w.js(front), await w.js(inTerminal("э"))], [3, "session-5", LETTERS]);
  check("and the task says it", (await w.js(`document.querySelector("[data-task-open]")?.innerText`))?.includes("Текстът е поставен в сесията"));
  await hold();

  // The detail of a task comes after its row: what is pressed between the two is for how it stands now.
  console.log("A task is sent and stopped, before its newest detail has come");
  const standsSo = `document.querySelector("[data-task-open]")?.innerText`;
  await w.choose(4);
  await w.click(".xterm-screen");
  await hold("desk-tasks|task");
  await w.key("Enter", "Enter", 13);
  await w.until(`document.querySelector('[data-task="1"]')?.dataset.group==="works"`);
  const sent = readFileSync(received, "utf8").length;
  await press("[data-do=stop]");
  await press("[data-do=stop-now]");
  await w.until(`${standsSo}?.includes("Спряна от теб")`);
  await later();
  check("its session is interrupted too, once", readFileSync(received, "utf8").slice(sent), "\x03");
  await press("[data-do=again]");
  await w.click("[data-field=note]");
  await w.type("Бележка щъркел-88");
  await press("[data-do=again-now]");
  await press("[data-do=hand-over]");
  const now = readFileSync(received, "utf8").length;
  await press("[data-do=give]");
  await later();
  check("and the text of the new attempt has the note that he has just written", readFileSync(received, "utf8").slice(now).includes("щъркел-88"));
  await hold();

  console.log("An excerpt and a picture are given to a conversation, and one goes on in a terminal");
  await toProject(1);
  await w.make("codex-personal", "conversation");
  await press(START);
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  const talks = await w.js(front);
  const plain = `[data-at="${terminals[0]}"] [role=tab]`;
  const line = `document.querySelector(".panel .write textarea").value`;
  const escape = async () => {
    await sleep(200);
    await w.key("Escape", "Escape", 27);
    await goesOn("ъ");
  };
  await openFile(3);
  await w.click(plain);
  await w.click(".cm-content");
  await w.key("KeyA", "a", 65, CTRL);
  await press("[data-do=send]");
  await hold("|typed");
  await press("dialog [data-do=hand]");
  await escape();
  const stayed = [await w.js(front), await w.js(inTerminal("ъ"))];
  check("he stays in the terminal, with all letters", stayed, [terminals[0], LETTERS]);
  check("and the editor says where the excerpt is", (await w.js(`document.querySelector("[data-handed=true]")?.innerText`))?.startsWith("Откъсът е поставен в „"));
  await hold("|project_picture", "|typed");
  await w.click('[data-path="снимка.png"]');
  await w.js(`document.querySelector(".tree [role=tree]").focus()`);
  await w.key("F10", "F10", 121, 8);
  await press("[data-menu=give]");
  await press("dialog[data-give] [data-do=give]");
  await escape();
  check("the same with a picture", [await w.js(front), await w.js(inTerminal("ъ"))], [terminals[0], 2 * LETTERS]);
  check("and the tree says it", await w.js(`document.querySelector(".tree .given")?.innerText.endsWith("Съобщението не е изпратено.")`));
  await hold();
  await w.click(`[data-at="${talks}"] [role=tab]`);
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  check("both are in the line of the conversation, once", [(await w.js(line)).split("Файл: файл 3.md").length - 1, await w.js(`document.querySelectorAll(".panel .pictures img").length`)], [1, 1]);

  // What was opened between the closing and the answer would keep its text, and write it again.
  console.log("The texts are kept no more, and one goes to a conversation before the answer");
  const inKept = (word) => {
    const all = existsSync(join(data, "kept")) ? readdirSync(join(data, "kept"), { recursive: true, withFileTypes: true }) : [];
    return all.filter((e) => e.isFile() && readFileSync(join(e.parentPath, e.name)).includes(word)).map((e) => e.name);
  };
  const says = async (word) => {
    await w.click(".panel .write textarea");
    await w.key("End", "End", 35, CTRL);
    await w.type(` ${word}`);
    await w.key("Enter", "Enter", 13);
    await w.until(`document.querySelector(".panel .list")?.innerText.includes("${word}") && !document.querySelector(".panel [data-do=stop]")`);
  };
  await says("бухал-31");
  for (let i = 0; i < 100 && !inKept("бухал-31").length; i++) await sleep(100);
  check("until then it is kept", inKept("бухал-31"), [`codex-${talks}.kept`]);
  await w.click(plain);
  await hold("|close");
  await press("[data-do=look]");
  await press("#look-choice input[name=keep-texts]");
  await press("#look-choice [data-do=texts-off]");
  await sleep(200);
  await w.key("Escape", "Escape", 27);
  await w.click(`[data-at="${talks}"] [role=tab]`);
  await w.until(`document.querySelector("#look-choice input[name=keep-texts]").checked===false`);
  await hold();
  await later();
  check("at the answer the text is gone, from the disk and from the page", [inKept("бухал-31"), await w.js(`document.querySelector("article .panel")?.innerText.includes("бухал-31")`)], [[], false]);
  await press(".panel [data-do=go-on]");
  await w.until(`document.querySelector(".panel[data-ready=true]")`);
  await says("след това-41");
  await later();
  check("and it does not come back, nor is anything more kept", [inKept("бухал-31"), inKept("след това-41")], [[], []]);

  console.log("A session is started, and one goes to another page before the account is known");
  const runsNow = {
    "claude-personal": `${began} && ${screen}.some(r=>r.startsWith("[events:"))`,
    "codex-personal": `document.querySelector(".panel[data-ready=true]")`,
  };
  const comesBack = async (id) => {
    await toProject(1);
    await w.click(`[data-at="session-${id}"] [role=tab]`);
  };
  const away = { "„Общ преглед“": () => w.click("#tab-overview"), "another project": () => toProject(2) };
  for (const [where, goes] of Object.entries(away)) {
    for (const [account, way, name] of [["claude-personal", undefined, "check_account"], ["codex-personal", "conversation", "plan_session"]]) {
      await toProject(1);
      const id = await w.make(account, way);
      await hold(name);
      await w.click(START);
      await goes();
      await later();
      await hold();
      // Longer than a conversation is waited for that was not let open.
      await sleep(4000);
      await comesBack(id);
      await w.until(runsNow[account]).catch(() => {});
      check(`${account}, to ${where}: it has started, and no button is left that cannot be pressed`, await w.js(`[!!(${runsNow[account]}),!!document.querySelector("${START}:disabled")]`), [true, false]);
    }
  }

  console.log("The same, but one is back at once and presses again");
  await toProject(1);
  const twice = await w.make("claude-personal");
  const before = await w.js("window.opened");
  await hold("check_account");
  await w.click(START);
  await w.click("#tab-overview");
  await comesBack(twice);
  check("the button cannot be pressed until the answer", await w.js(`document.querySelector("${START}")?.disabled`), true);
  await w.click(START);
  await w.click(START);
  await later();
  await hold();
  await w.until(runsNow["claude-personal"]);
  await sleep(2000);
  check("one program was started", (await w.js("window.opened")) - before, 1);

  console.log("The same, but the session is closed before the account is known");
  const gone = await w.make("claude-personal");
  const until = await w.js("window.opened");
  await hold("check_account");
  await w.click(START);
  await w.menu("close");
  await w.until(`!document.querySelector('[data-at="session-${gone}"]')`);
  await later();
  await hold();
  await sleep(1500);
  check("nothing has started", (await w.js("window.opened")) - until, 0);
});
