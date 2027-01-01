// The list of the earlier conversations, in the built trial window: `npm run trial:past`. With a
// folder as an argument the pictures of the window are kept there. Codex is played by the
// stand-in. The clipboard of Windows is not touched and no browser is opened.
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { family, left, open, sleep } from "./window.mjs";

const pictures = process.argv[2] && resolve(process.argv[2]);
let failed = 0;
let checks = 0;
function check(what, seen, expected = true) {
  checks++;
  const ok = JSON.stringify(seen) === JSON.stringify(expected);
  if (!ok) failed++;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${ok ? "" : `\n     expected ${JSON.stringify(expected)}\n     seen     ${JSON.stringify(seen)}`}`);
}

let w;
const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const all = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const key = (name, number, modifiers) => w.key(name, name, number, modifiers);
const [enter, escape, down, up, home, end] = [["Enter", 13], ["Escape", 27], ["ArrowDown", 40], ["ArrowUp", 38], ["Home", 36], ["End", 35]].map((k) => () => key(...k));
const ctrlH = () => w.key("KeyH", "х", 72, 2);
const go = (n) => w.click(`[data-tab="${n}"] [data-do=front]`);
const servers = () => family(w.pid).filter((p) => p.name === "desk-codex-stand-in.exe").length;
async function noServers() {
  for (let i = 0; i < 40 && servers(); i++) await sleep(250);
  return servers();
}
const size = (width, height) => w.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
const seen = (selector) =>
  w.js(`(()=>{const e=document.querySelector(${q(selector)});if(!e)return false;const b=e.getBoundingClientRect();const o=document.elementFromPoint(b.x+b.width/2,b.y+b.height/2);return b.top>=0&&b.bottom<=innerHeight&&(e===o||e.contains(o))})()`);
/** What has the keyboard. */
const now = () => w.js(`(()=>{const e=document.activeElement;return e.dataset.past??e.dataset.do??e.dataset.is??e.tagName})()`);
const words = () => all("[data-past] .words");
const ids = () => w.js(`[...document.querySelectorAll("[data-past]")].map(e=>e.dataset.past)`);
const persons = () => all(".person .text");
const theme = (one) => w.js(`(()=>{const s=[...document.querySelectorAll(".look select")].find((e)=>[...e.options].some((o)=>o.value==="${one}"));s.value="${one}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
const listed = () => w.until(`document.querySelector("[data-is=past-rows][aria-busy=false]")`);

let tab = 0;
async function begin(play) {
  await w.js(`(()=>{const s=document.querySelector("#play");s.value="${play}";s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
  await w.click("#add");
  await appears(`[data-tab="${++tab}"].front`);
  await appears(".panel[data-ready=true]");
}
async function say(words) {
  await w.click(".write textarea");
  await w.insert(words);
  await enter();
}
async function turn(words) {
  const before = await w.js(`document.querySelectorAll(".person").length`);
  await say(words);
  await w.until(`document.querySelectorAll(".person").length>${before}&&document.querySelector(".panel[data-turn=none]")`);
}
async function list() {
  await w.click("[data-do=past]");
  await appears("[data-is=past]");
  await listed();
}
async function look(words) {
  await w.click("[data-is=past-find]");
  await w.key("KeyA", "a", 65, 2);
  if (words) await w.insert(words);
  else await key("Delete", 46);
  await listed();
  await sleep(100);
  await listed();
}

const homeOf = (n) => {
  const place = join(w.place, "homes");
  return readFileSync(join(place, readdirSync(place).sort((a, b) => a - b)[n - 1]), "utf8");
};
const lines = (n, other) => {
  const file = join(homeOf(n), other ? "other" : "", "record.jsonl");
  return existsSync(file) ? readFileSync(file, "utf8").split("\n").filter((l) => l.startsWith("client ")).map((l) => JSON.parse(l.slice(7))) : [];
};
const asked = (n, method, other) => lines(n, other).filter((m) => m.method === method).map((m) => m.params);
const onDisk = (n) => {
  const file = join(w.place, "kept", `codex-trial-${n}.kept`);
  return existsSync(file) ? readFileSync(file, "utf8") : "";
};
/** Everything that the bridge has written. */
const kept = () => readdirSync(join(w.place, "kept")).map((name) => readFileSync(join(w.place, "kept", name), "utf8")).join("\n");
async function reopen() {
  const these = family(w.pid);
  await w.close(false, true);
  check("the window is closed, and nothing of it runs", await left(these), []);
  w = await open(pictures, w.place, { DESK_CODEX_TRIAL_FRESH: "" });
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await size(1000, 820);
  await sleep(300);
}

try {
  w = await open(pictures);
  await w.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  await size(1000, 820);

  console.log("The list");
  await begin("past-words");
  await turn("подреди новите снимки");
  await sleep(500);
  check("nothing was asked before the press", [asked(1, "thread/list").length, await has("[data-is=past]")], [0, false]);
  check("the button has its words and says that nothing is open", await w.js(`(()=>{const e=document.querySelector("[data-do=past]");return [e.innerText,e.ariaExpanded,e.dataset.control]})()`), ["По-ранни разговори", "false", "quiet"]);
  await list();
  const project = join(homeOf(1), "Моят проект");
  check("Codex is asked once, for exactly this folder", asked(1, "thread/list").map((p) => [p.cwd, p.cursor ?? null, p.limit]), [[[project], null, 50]]);
  check("the newest is first, and there are fifty", [(await words()).slice(0, 6), (await ids()).length], [["подреди новите снимки", "Кои снимки от Рила са двойни? Покажи ги в таблица.", "План за пътуването до Рила", "Провери дали скриптът за подреждане работи", "Направи списък на снимките без дата", "Преименувай бележките за Пирин, част 1"], 50]);
  const about = await all("[data-past] small");
  check("a row has the day, the hour and the model", [/^● стои тук сега · днес, \d\d:\d\d( ч\.)? · stand-in$/.test(about[0]), /^днес, \d\d:\d\d( ч\.)? · stand-in$/.test(about[1]) || /^вчера/.test(about[1]), /^вчера, \d\d:\d\d( ч\.)? · stand-in$/.test(about[2])], [true, true, true]);
  check("one from a terminal and a copy say so", [about[3].endsWith("· от терминал"), about[4].endsWith("stand-in-max · копие на друг разговор")], [true, true]);
  check("the present one is marked with a sign and words, and it alone", await w.js(`[...document.querySelectorAll("[aria-current]")].map(e=>[e.dataset.past,e.querySelector(".here").innerText])`), [["conversation-1", "● стои тук сега"]]);
  check("nothing of another folder and no review is there", (await all("[data-is=past]"))[0].match(/подпапка|друга папка|преглед на/), null);
  check("the keyboard is in the field, and the page says what is searched", [await now(), await text("[data-is=past] .how")], ["past-find", "Търси се в това, което пише в редовете: името или първите думи, деня и модела. В целия текст на разговорите не се търси."]);
  const nodes = (await w.send("Accessibility.getFullAXTree")).nodes.map((n) => [n.role?.value, n.name?.value ?? "", n.ignored]).filter((n) => !n[2]);
  const named = (role) => nodes.filter((n) => n[0] === role).map((n) => n[1]);
  check("a screen reader hears the names of the window, the field, the list and a row", [named("dialog"), named("textbox"), named("list"), named("button").some((n) => n.startsWith("План за пътуването до Рила вчера"))], [["По-ранни разговори"], ["Търси в по-ранните разговори"], ["Разговори, най-новите първи"], true]);
  await theme("light");
  await sleep(200);
  await w.picture("1-list-light");
  await theme("dark");
  await sleep(200);
  await w.picture("2-list-dark");

  console.log("By keys");
  await enter();
  check("Enter in the field goes to the first row and opens nothing", [await now(), await has("[data-is=past]")], ["conversation-1", true]);
  await down();
  await down();
  check("the arrow goes down", await now(), "old-2");
  await end();
  const last = await now();
  await home();
  check("End is the last row and Home the first", [last, await now()], [(await ids()).at(-1), "conversation-1"]);
  await up();
  check("and up from it is the field", await now(), "past-find");
  await escape();
  check("Esc closes it, and the keyboard is on the button again", [await has("[data-is=past]"), await now()], [false, "past"]);
  await w.click(".write textarea");
  await w.insert("недописан ред");
  await ctrlH();
  await appears("[data-is=past]");
  await listed();
  check("Ctrl+H opens it, also with Bulgarian letters", await now(), "past-find");
  await ctrlH();
  check("and closes it, with the keyboard back in the line", [await has("[data-is=past]"), await now(), await w.js(`document.querySelector(".write textarea").value`)], [false, "TEXTAREA", "недописан ред"]);
  const count = asked(1, "thread/list").length;
  await w.js(`document.querySelector(".write textarea").select()`);
  await turn("и още нещо");
  await sleep(2500);
  check("while it is closed Codex is not asked", asked(1, "thread/list").length, count);

  console.log("A second part, and the field");
  await list();
  await w.click("[data-do=past-more]");
  await listed();
  await sleep(100);
  const whole = await ids();
  check("the older ones come below, and the keyboard is on the first of them", [whole.length, new Set(whole).size, asked(1, "thread/list").at(-1).cursor, whole.indexOf(await now()), await has("[data-do=past-more]")], [66, 66, "50", 50, false]);
  check("one of another year has its year", /\d\d\.\d\d\.\d{4}, \d\d:\d\d/.test((await all("[data-past='old-5'] small"))[0]));
  await escape();
  await list();
  const parts = asked(1, "thread/list").length;
  await look("рила");
  check("a word is looked for in the names and the first words, among the older ones too", [await words(), asked(1, "thread/list").length - parts], [["Кои снимки от Рила са двойни? Покажи ги в таблица.", "План за пътуването до Рила"], 1]);
  check("how many is said", await text("[data-is=past-says]"), "Намерени: 2 от 66.");
  await w.picture("3-search");
  await look("вчера РИЛА");
  check("two words narrow it, also the day and other letters", await ids(), ["old-2"]);
  await look("няматакова");
  check("no such row is said", [await ids(), await text("[data-is=past-says]")], [[], "Няма ред с тези думи."]);
  await look("");
  check("without a word all are there again", (await ids()).length, 66);

  console.log("One of the day before is opened and goes on");
  const former = await persons();
  await look("вчера");
  await down();
  check("the arrow is on it", await now(), "old-2");
  await enter();
  await goes("[data-is=past]");
  check("it stands in the place with its text", [(await persons()), (await all(".answer")).length, await has(".answer table")], [["План за пътуването до Рила", "А после по месеци?"], 2, true]);
  check("the page says what it is", /^↺ По-ранен разговор, последно писано в него на \d\d\.\d\d\.\d{4} г\. в \d\d:\d\d ч\. Сега тук нищо не работи\. Този, който стоеше тук, е в „По-ранни разговори“\.$/.test(await text("[data-is=from]")));
  check("and the head", [await text("[data-is=state]"), await now()], ["По-ранен разговор", "TEXTAREA"]);
  check("nothing runs, no turn was begun and nothing was opened in Codex", [await noServers(), asked(1, "turn/start").length, asked(1, "thread/resume").length], [0, 2, 0]);
  await sleep(400);
  check("the disk still has the one before, and no word of the list", [onDisk(1).includes("подреди новите снимки"), kept().includes("Рила"), kept().includes("Пирин")], [true, false, false]);
  await w.picture("4-opened");
  await w.click("[data-do=go-on]");
  await appears(".panel[data-ready=true]");
  check("„Продължи“ goes on in it", [asked(1, "thread/resume").map((p) => p.threadId), asked(1, "thread/start").length, await has("[data-is=from]")], [["old-2"], 1, false]);
  await turn("добави и хижите");
  check("the next message goes to it", asked(1, "turn/start").at(-1).threadId, "old-2");
  await sleep(500);
  check("and now it is the one on the disk", [onDisk(1).includes("добави и хижите"), onDisk(1).includes("подреди новите снимки")], [true, false]);
  await list();
  check("it is the newest and the present one; the one before is in the list", [(await ids()).slice(0, 2), await w.js(`document.querySelector("[aria-current]").dataset.past`)], [["old-2", "conversation-1"], "old-2"]);
  await w.click("[data-past=old-2]");
  await goes("[data-is=past]");
  check("a press on the present one only closes the list", [servers(), await has("[data-is=from]")], [1, false]);

  console.log("A turn that goes on");
  await say("wait");
  await appears(".panel[data-turn=works]");
  await list();
  const during = await persons();
  await w.click("[data-past=conversation-1]");
  await appears("[data-is=past-asks]");
  check("the page asks first", await text("[data-is=past-asks]"), "Codex още работи тук. Ако отвориш другия разговор, този ход се прекъсва и не се изпраща повторно. Сегашният разговор остава в Codex и в този списък. Другият: „подреди новите снимки“ Остани тук Прекъсни и отвори другия");
  check("nothing has changed meanwhile", [await persons(), await has(".panel[data-turn=works]"), asked(1, "turn/interrupt").length], [during, true, 0]);
  check("the keyboard is on the first answer", await now(), "past-stay");
  await w.picture("5-question-dark");
  await theme("light");
  await sleep(200);
  await w.picture("6-question-light");
  await size(480, 420);
  await sleep(200);
  check("in the smallest window both answers are in sight", [await seen("[data-do=past-stay]"), await seen("[data-do=past-leave]")], [true, true]);
  await size(1000, 820);
  await sleep(200);
  await enter();
  check("which changes nothing", [await has("[data-is=past-asks]"), await now(), await persons(), await has(".panel[data-turn=works]"), asked(1, "turn/interrupt").length], [false, "conversation-1", during, true, 0]);
  await enter();
  await appears("[data-is=past-asks]");
  await escape();
  check("Esc is the same answer, and the list stays", [await has("[data-is=past-asks]"), await has("[data-is=past]"), await has(".panel[data-turn=works]")], [false, true, true]);
  await enter();
  await appears("[data-is=past-asks]");
  await w.click("[data-do=past-leave]");
  await goes("[data-is=past]");
  check("the second answer stops the turn and opens the other one", [await persons(), await noServers(), asked(1, "turn/interrupt").map((p) => p.threadId)], [former, 0, ["old-2"]]);
  await w.click("[data-do=go-on]");
  await appears(".panel[data-ready=true]");
  await say("ask-command");
  await appears("[data-do=accept]");
  await list();
  await w.click("[data-past=old-2]");
  await appears("[data-is=past-asks]");
  check("a request that waits is told too", (await text("[data-is=past-asks] p")).includes("Без отговор остават искания: 1."));
  await w.click("[data-do=past-stay]");
  await escape();
  check("and still waits", [await has("[data-do=accept]"), lines(1).filter((m) => m.result?.decision).length], [true, 0]);
  await w.until(`document.querySelector("[data-do=decline]").disabled===false`);
  await w.click("[data-do=decline]");
  await appears(".panel[data-turn=none]");

  console.log("One that is gone");
  await list();
  const place = await persons();
  rmSync(join(homeOf(1), "old-4.json"));
  const held = JSON.parse(readFileSync(join(homeOf(1), "conversations.json"), "utf8"));
  writeFileSync(join(homeOf(1), "conversations.json"), JSON.stringify(held.filter((one) => one.id !== "old-4")));
  await w.click("[data-past=old-4]");
  await appears("[data-is=past-refused]");
  check("it is said in words and the place is as it was", [await text("[data-is=past-refused]"), await persons(), await now(), servers()], ["Този разговор вече го няма в Codex. Нищо не е сменено.", place, "old-4", 1]);
  await w.picture("7-gone");
  await escape();
  await turn("още съм тук");
  check("the conversation goes on", asked(1, "turn/start").at(-1).threadId, "conversation-1");

  console.log("Small windows, and a window with a line of its own");
  await list();
  await size(480, 420);
  await sleep(300);
  check("in the smallest one the field, a row and the closing are in sight", [await seen("[data-is=past-find]"), await seen("[data-past]"), await seen("[data-do=past-close]"), await seen("[data-do=past]")], [true, true, true, true]);
  check("the head is one line, with a shorter word on the button and its whole name for a screen reader", await w.js(`(()=>{const e=document.querySelector("[data-do=past]");return [document.querySelector(".panel header").offsetHeight<44,e.innerText,e.ariaLabel]})()`), [true, "По-ранни", "По-ранни разговори"]);
  check("nothing goes out to the side", await w.js(`[...document.querySelectorAll(".panel,.past,.rows")].every(e=>e.scrollWidth<=e.clientWidth)`));
  await w.picture("8-smallest");
  await w.click("[data-do=past-close]");
  check("the cross closes it", await has("[data-is=past]"), false);
  await size(1000, 820);
  await w.click("#own");
  await w.click("[data-own=past]");
  await appears("[data-past]");
  check("the window can open it from its own line", [await has("[data-do=past]"), await w.js(`document.querySelector("[data-own=past]").ariaExpanded`), await seen("[data-is=past-find]")], [false, "true", true]);
  await escape();
  await w.click("#own");

  console.log("Codex that gives none, and faults");
  await begin("past-none");
  await list();
  check("an empty list is said", [await ids(), await text("[data-is=past-says]")], [[], "Codex няма по-ранни разговори за този проект и този акаунт."]);
  await w.picture("9-empty");
  await escape();
  for (const [play, says] of [["past-old", "Тази версия на Codex не дава списък на разговорите. Сегашният разговор си остава."], ["past-fails", "Codex не можа да прочете списъка на разговорите (грешка -32603)."]]) {
    await begin(play);
    await turn("здравей");
    await list();
    check(`${play}: it is said in words`, [await text("[data-is=past-why]"), await ids(), await now()], [says, [], "past-find"]);
    if (play === "past-old") await w.picture("10-not-known");
    await w.click("[data-do=past-again]");
    await sleep(300);
    check("again is possible, by a press only", asked(tab, "thread/list").length, 2);
    await escape();
    await turn("продължавам");
    check("the conversation goes on", (await persons()).length, 2);
  }
  await begin("past-stray");
  await list();
  check("those of another folder are counted and not shown", [(await all("[data-is=past]"))[0].match(/разговор в/), await text("[data-is=past-strays]")], [null, "Codex даде и 2 разговора от друга папка. Не са показани."]);
  await escape();

  console.log("Codex is not started");
  // The first one goes on with the other account.
  await go(1);
  await w.click("#other");
  await begin("past-words");
  await turn("първи ред на втория");
  await reopen();
  await go(tab);
  await appears("[data-do=go-on]");
  check("nothing has started", servers(), 0);
  const before = lines(6).length;
  await w.click("[data-do=past]");
  await appears("[data-is=past]");
  await listed();
  check("the list comes from a server of its own", [servers(), (await ids()).length, await text("[data-is=past-only]")], [1, 50, "Codex е пуснат само за списъка и спира, когато го затвориш."]);
  check("that is asked for the list and for nothing else", lines(6).slice(before).map((m) => m.method), ["initialize", "initialized", "thread/list"]);
  await escape();
  check("and ends with it", [await noServers(), await has("[data-do=go-on]"), await persons()], [0, true, ["първи ред на втория"]]);
  await list();
  await w.click("[data-past=old-2]");
  await goes("[data-is=past]");
  check("one is opened to be read, and nothing runs", [(await persons())[0], await noServers(), asked(6, "thread/resume").length], ["План за пътуването до Рила", 0, 0]);
  await w.click("[data-do=go-on]");
  await appears(".panel[data-ready=true]");
  await turn("и хижите");
  check("it goes on", asked(6, "turn/start").at(-1).threadId, "old-2");

  console.log("Another account");
  await go(1);
  await list();
  check("has a list of its own", [await words(), asked(1, "thread/list", true).length], [["разговор с другия акаунт"], 1]);
  await escape();
  check("the page had no error", w.problems, []);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
} finally {
  if (w) {
    const these = family(w.pid);
    await w.close();
    check("nothing is left of the window", await left(these), []);
    check("nor of its folder", existsSync(w.place), false);
  }
}
console.log(`${checks - failed} of ${checks} checks passed`);
process.exit(failed ? 1 : 0);
