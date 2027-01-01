// Works in the built trial window as a person would, and measures. Its sessions are made up:
// no Claude Code and no Codex is started. Leave the window alone meanwhile.
//   npm run trial -- [folder for pictures] [--no-times] [--kept] [--changed]
// With --kept only the part about what is typed and not pressed; with --changed only the one about
// files that are changed after a check.
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { forms } from "../../files/scripts/forms.mjs";
import { checks, pause, until } from "../../terminal/scripts/wait.mjs";
import { family, left, open } from "./window.mjs";

const given = process.argv.slice(2).find((a) => !a.startsWith("--"));
const pictures = given && resolve(given);
if (pictures) mkdirSync(pictures, { recursive: true });
/** With everything in it. */
const NUMBER = 238;
const counted = checks();
const { check } = counted;
let w;

const q = JSON.stringify;
const has = (selector) => w.js(`!!document.querySelector(${q(selector)})`);
const count = (selector) => w.js(`document.querySelectorAll(${q(selector)}).length`);
const text = (selector) => w.js(`document.querySelector(${q(selector)})?.innerText.replace(/\\s+/g," ").trim()`);
const texts = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].map(e=>e.innerText.replace(/\\s+/g," ").trim())`);
const raw = (selector) => w.js(`document.querySelector(${q(selector)}).textContent`);
const value = (selector) => w.js(`document.querySelector(${q(selector)}).value`);
const off = (selector) => w.js(`document.querySelector(${q(selector)}).disabled`);
const appears = (selector) => w.until(`document.querySelector(${q(selector)})`);
const becomes = (selector, part) => w.until(`document.querySelector(${q(selector)})?.innerText.includes(${q(part)})`);
const goes = (selector) => w.until(`!document.querySelector(${q(selector)})`);
const choose = (selector, one) => w.js(`(()=>{const s=document.querySelector(${q(selector)});s.value=${q(String(one))};s.dispatchEvent(new Event("change",{bubbles:true}))})()`);
// The window is opened again on the way: always the present one.
const present = { js: (...a) => w.js(...a), send: (...a) => w.send(...a) };
const looked = forms(present, check, async (look, theme) => {
  await choose("[data-do=look]", look);
  await choose("[data-do=theme]", theme);
  await pause(150, "one colour goes over into another");
}, ".tasks", {});
/** Every button of the panel as it stands now, and which one is the main one: by its `data-do`. */
async function buttons(what, main) {
  await check(`${what}: the main button`, () => w.js(`[...document.querySelectorAll(".tasks [data-control=main]")].map(e=>e.dataset.do)`), main ? [main] : []);
  await looked.place(what);
}
const field = (draft, name) => `[data-draft="${draft}"] [data-field="${name}"]`;
const row = (n) => `[data-task="${n}"]`;
const part = (n) => w.js(`document.querySelector('[data-task="${n}"]')?.dataset.group`);
const line = (session) => raw(`[data-line="${session}"]`);
const middle = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

async function ends(what, processes) {
  const from = performance.now();
  const still = await left(processes);
  check(what, still, []);
  console.log(`     the last process ended ${((performance.now() - from) / 1000).toFixed(1)} s after the window`);
}
async function say(session, what) {
  // Those of the large project have no buttons.
  if (session > 4) await w.js(`window.__TAURI_INTERNALS__.invoke("say",{session:${session},what:"${what}"})`);
  else await w.click(`[data-session="${session}"] [data-say="${what}"]`);
  await pause(150, "a word that changes nothing has no sign; what it changes is waited for");
}
async function select(n) {
  if (!(await has(row(n)))) await w.click('[data-part="done"] summary');
  await w.click(row(n));
  await appears(`[data-task-open="${n}"] [data-is="goal"]`);
}
async function press(name) {
  await appears(`[data-do="${name}"]:not(:disabled)`);
  await w.click(`[data-do="${name}"]`);
}
/** The fields that Tab goes to from this one and that something covers. */
async function covered(from, keys) {
  await w.js(`document.querySelector(${q(from)}).focus()`);
  const all = [];
  for (let i = 0; i < keys; i++) {
    await w.key("Tab", "Tab", 9);
    await pause(40, "the page scrolls to the field");
    all.push(await w.js(`(()=>{const e=document.activeElement,b=e.getBoundingClientRect();const seen=y=>{const t=document.elementFromPoint(b.x+8,y);return t===e||e.contains(t)};
      return !e.closest(".tasks")||!e.dataset.field||(seen(b.y+8)&&seen(b.bottom-3))?null:e.dataset.field})()`));
  }
  return all.filter(Boolean);
}
/** What is marked in the text that is shown: in it, under it and on the button. */
const marked = async () => [
  await w.js(`[...document.querySelectorAll("[data-is=text] mark")].map(e=>e.textContent+(e.classList.contains("known")?"":"?"))`),
  await w.js(`[...document.querySelectorAll("[data-is=marks] li")].map(e=>e.dataset.kind+" "+e.innerText.match(/\\((ред.*?)\\)/)[1])`),
  await text("[data-do=give]"),
];
/** From „Предай…“ to the working session. */
async function handOver(n, session) {
  await select(n);
  await press("hand-over");
  await press("give");
  await becomes(`${row(n)} .words`, "Подадена");
  await say(session, "works");
  await becomes(`${row(n)} .words`, "Работи");
}

async function all() {
  w = await open(pictures);
  console.log("The answer of the lead session");
  await appears(".tasks");
  await becomes(".list", "Още няма задачи");
  await check("nothing is there yet, and what to do is said", () => text(".list"), "Още няма задачи. Поискай предложение от водещата сесия и го постави в „От предложение“.");
  await check("the names of the pane and of its two places", async () => [await w.js(`document.querySelector(".tasks").getAttribute("aria-label")`), await texts(".tasks header button")], ["Задачи", ["Опашка", "От предложение"]]);
  await check("the switch has the three variants and starts at the second", () => w.js(`[[...document.querySelector("#forms").options].map(o=>o.text),document.querySelector("#forms").value,document.documentElement.dataset.forms??"none"]`), [["1: с тънка линия", "2: само думи", "3: като във VS Code"], "plain", "none"]);
  await buttons("nothing is there yet", null);
  await w.click('[data-view="create"]');
  await buttons("no text of the lead session yet", "read");
  await w.click("[data-event=example]");
  await appears('[data-draft="3"]');
  await check("four tasks stand in the preview", () => w.js(`[...document.querySelectorAll("[data-draft] [data-field=name]")].map(e=>e.value)`), ["Каталог", "Класиране", "Проверка", "Решение"]);
  await check("Bulgarian is whole", async () => (await value(field(0, "goal"))).includes("„№ 40-17 ѝ липсва тире“"));
  await check("no fault", () => has("[data-is=wrong]"), false);
  await check("without sessions it cannot be approved, and why is said", async () => [await off("[data-do=approve]"), await text("[data-is=nobody]")], [true, "Избери сесия за: Каталог, Класиране, Проверка, Решение"]);
  await check("only the sessions of this project, each with its program and account", () => w.js(`[...document.querySelector('${field(0, "session")}').options].map(o=>o.text)`), [
    "Избери сесия",
    "Водеща · Claude Code · Claude, служебен (водеща)",
    "Каталог · Claude Code · Claude, служебен",
    "Класиране · Codex · Codex, служебен",
    "Проверка · Codex · Codex, служебен",
  ]);
  await w.picture("1-preview");
  await buttons("the preview, with no session chosen", "approve");

  console.log("The user changes the drafts");
  await w.type(field(1, "accept"), "");
  await appears(`[data-draft="1"] [data-fault="accept"]`);
  await check("a condition that goes is missed at once, at its task", () => text(`[data-draft="1"] [data-fault="accept"]`), "✕ условие за приемане: липсва");
  await w.type(field(1, "accept"), "Точният номер е пръв");
  await goes("[data-fault]");
  await w.type(field(1, "files"), "../друг проект");
  await appears(`[data-draft="1"] [data-fault="files"]`);
  await check("a file outside the project is refused, and nothing can be approved", () => off("[data-do=approve]"));
  await w.type(field(1, "files"), "src/search");
  await goes("[data-fault]");
  await w.type(field(1, "name"), "Подреждане");
  await w.js(`document.activeElement.blur()`);
  await check("a new name is followed by the one that depends on it", async () => [await value(field(2, "depends")), await has("[data-fault]")], ["Каталог\nПодреждане", false]);
  await w.click(`[data-draft="0"] [data-do="remove"]`);
  await appears("[data-is=wrong]");
  await check("one is removed: those that need it say so", () => texts("[data-is=wrong] li"), ["„Подреждане“ · зависи от: няма такава задача", "„Проверка“ · зависи от: няма такава задача"]);
  await check("that a new reading loses the changes is said", async () => (await text(".create")).includes("Промените ти в задачите долу ще се изгубят."));
  await w.click("[data-do=read]");
  await appears('[data-draft="3"]');
  await goes("[data-is=wrong]");
  await check("read again it is as at first", () => value(field(1, "name")), "Класиране");
  await w.type(field(0, "expected"), "Списък с номера за всяка заявка, по 1 на ред");
  await w.click('[data-view="queue"]');
  await check("nothing is stored yet", async () => [await has("[data-task]"), await text(".list")], [false, "Още няма задачи. Поискай предложение от водещата сесия и го постави в „От предложение“."]);
  await w.click('[data-view="create"]');
  await check("the changes are still there", () => value(field(0, "expected")), "Списък с номера за всяка заявка, по 1 на ред");

  console.log("The approval and the queue");
  await w.type(field(1, "files"), "src/search\nsrc/ranking");
  await w.type(field(1, "goal"), "Промени само класирането, по $ranking-rules.\n/review и @src/search тук са думи.");
  for (const [draft, session] of [[0, 2], [1, 3], [2, 4], [3, 1]]) await choose(field(draft, "session"), session);
  await check("the button says how many", async () => [await off("[data-do=approve]"), await text("[data-do=approve]")], [false, "Одобри 4 задачи"]);
  await press("approve");
  await appears(row(4));
  await check("one may start, three wait", async () => [await part(1), await part(2), await part(3), await part(4)], ["mayStart", "queued", "queued", "queued"]);
  await check("and why, in words", () => texts(`${row(3)} .more`), ["Зависи от №1 „Каталог“, която още не е готова (в опашката)", "Зависи от №2 „Класиране“, която още не е готова (в опашката)"]);
  await check("the first one is open, with what was changed", async () => (await text("[data-task-open]")).includes("по 1 на ред"));
  await w.picture("2-queue");
  await buttons("a task that may start", "hand-over");
  await press("stop");
  await buttons("the question before a task in the queue is stopped", "stop-now");
  await select(2);
  await buttons("a task that waits for another", null);
  await check("a form that was open for one task is not open for the next", () => has("[data-do=stop-now]"), false);
  await select(1);

  console.log("The hand-over");
  await press("hand-over");
  const shown = await raw("[data-is=text]");
  await check("the assignment is shown whole, with who gets it", async () => [
    ["Задача №1 „Каталог“", "ѝ липсва тире", "Не променяй файлове", "1. Има поне 20 заявки", "2. До всяка заявка"].filter((t) => !shown.includes(t)),
    await text("[data-is=to]"),
  ], [[], "Каталог · Claude Code · Claude, служебен"]);
  await check("what Claude Code may take as its own is marked, with its line, and the button tells how many", () => marked(), [
    ["/review", "@docs/pravila.md"],
    ["lineSkill ред 6", "file ред 6"],
    "Предай с 2 отбелязани места",
  ]);
  await check("and each says what may happen", () => texts("[data-is=marks] li"), [
    "/review (ред 6): ако има умение с това име, Claude Code може да го пусне: приема го като твое разрешение. Преди версия 2.1.282 ред, който започва така, понякога е тръгвал и като команда.",
    "@docs/pravila.md (ред 6): при Enter Claude Code може да прочете този файл или папка и да ги изпрати с текста. Така се вика и агент.",
  ]);
  await check("no sign is hidden, so nothing is said of signs", () => has("[data-is=signs]"), false);
  await check("nothing is in the session yet", async () => [await line(2), await part(1)], ["", "mayStart"]);
  const reached = (name) => w.js(`(()=>{const b=document.querySelector('[data-do="${name}"]').getBoundingClientRect();return document.elementFromPoint(b.x+5,b.bottom-3)?.dataset.do})()`);
  await check("the button is in sight under a long text", () => reached("give"), "give");
  await w.picture("3-hand-over");
  await buttons("the text before it goes to a session", "give");
  await press("cancel");
  await check("refused by the user, it stays", async () => [await line(2), await part(1)], ["", "mayStart"]);
  await w.click("[data-do=refuses]");
  await press("hand-over");
  await press("give");
  await appears("article [role=alert]");
  await becomes(`${row(1)} .words`, "Може да започне");
  await check("the session refuses: it is said, and the task is given back", async () => [await text("article [role=alert]"), await line(2)], [
    "Текстът не стигна до сесията: програмата в нея още не е готова за текст. Задачата е върната в опашката.",
    "",
  ]);
  await w.click("[data-do=refuses]");
  // Twice, as fast as a hand can.
  await w.js(`(()=>{const b=document.querySelector("[data-do=give]");b.click();b.click()})()`);
  await becomes(`${row(1)} .words`, "Подадена");
  await pause(200, "a second text would come after the first");
  await check("the session has exactly this text, once", () => line(2), shown);
  await buttons("a task that is handed over", "go");
  await check("handed over is not in work, and cannot be handed over again", async () => [await part(1), await has("[data-do=hand-over]"), await has("[data-do=give]")], ["handed", false, false]);
  await check("and the one that waits for it says so too", async () => (await texts(`${row(3)} .more`))[0], "Зависи от №1 „Каталог“, която още не е готова (подадена)");
  await select(3);
  await check("also where the task is opened", async () => [(await texts("[data-is=why] li"))[0], (await texts("[data-task-open] li")).find((t) => t.startsWith("№1"))], ["Зависи от №1 „Каталог“, която още не е готова (подадена)", "№1 „Каталог“ (подадена)"]);
  await select(1);
  await press("not-arrived");
  await becomes(`${row(1)} .words`, "Може да започне");
  await check("a text that did not arrive: back in the queue by the user", () => part(1), "mayStart");
  await handOver(1, 2);
  await check("„Работи“ comes from the session", async () => [await part(1), await text("[data-is=taken]")], ["works", "Заети места: 1 от 4, в този проект 1 от 2"]);

  await buttons("a task in work", null);

  console.log("A question and an answer");
  await say(2, "asks");
  await becomes(`${row(1)} .words`, "Чака те: въпрос по задачата");
  await check("the question is shown, on top", async () => [await w.js(`document.querySelector(".list h3").dataset.part`), (await text("[data-is=question]")).includes("в отделна група?"), (await text(`${row(1)} .more`)).includes("в отделна група?")], ["waits", true, true]);
  await w.picture("4-question");
  await buttons("a task with a question", "go");
  await w.click("[data-do=go]");
  await check("and leads to its session", () => text("[data-is=said]"), "Тук би се отворила сесията „Каталог · Claude“.");
  await say(2, "works");
  await say(2, "answers");
  await becomes(`${row(1)} .words`, "Отговори: избери какво да се върне");
  await buttons("a task with an answer", "result");
  await press("result");
  await check("the answer is offered", async () => (await value("[data-field=text]")).includes("Между другото, кешът"));
  await w.type("[data-field=text]", "Ето 24 заявки, № 40-17 ѝ е намерен. Виж @data/z.csv и снимка.png");
  await w.type("[data-field=proof]", "Преброих ги: 24");
  await check("and under the form of a result", () => reached("save"), "save");
  await w.picture("5-result");
  await check("which covers no field that Tab goes to", () => covered("[data-field=text]", 3), []);
  await buttons("the form of a result", "save");
  await press("save");
  await appears("[data-do=give]");
  const back = await raw("[data-is=text]");
  await check("the text for the lead session: only what was chosen, and what has no proof", async () => [back.includes("№ 40-17 ѝ е намерен"), back.includes("кешът"), back.includes("Сесията казва, непроверено: Преброих ги: 24"), back.includes("Няма проверка."), await line(1)], [true, false, true, true, ""]);
  await check("with who gets it", () => text("[data-is=to]"), "Водеща · Claude Code · Claude, служебен");
  await check("and what is marked in it, the known and the possible apart", () => marked(), [["@data/z.csv", "снимка.png?"], ["file ред 7", "picture ред 7"], "Предай на водещата с 2 отбелязани места"]);
  await w.picture("6-to-lead");
  await buttons("the text for the lead session", "give");
  await press("give");
  await appears("[data-is=sent]");
  await check("the lead session has exactly this text", () => line(1), back);
  await check("a condition without proof: it stays for review, and what is missing is said", async () => [await part(1), await off("[data-do=accept]"), await text("[data-is=missing]")], [
    "review",
    true,
    "За „Приеми“ липсва: проверка за „Има поне 20 заявки“; проверка за „До всяка заявка стои очакваният номер“",
  ]);
  await check("what the session says is no check", () => text("[data-is=said]"), "Сесията казва: „Преброих ги: 24“ Не е проверено.");
  await buttons("a result that nobody has checked", "confirm");
  await press("confirm");
  await goes("[data-do=confirm]");
  await check("he has looked himself: it is his check now, with the hour", async () => /^✓ Ти: Преброих ги: 24 \(\d{1,2} \S+ в \d\d:\d\d\)$/.test(await text("[data-is=conditions] .proof")));
  await buttons("a condition of which the session says nothing", "prove");
  await w.type("[data-is=conditions] li:nth-child(2) [data-field=more-proof]", "Прочетох го.");
  await w.click("[data-is=conditions] li:nth-child(2) [data-do=prove]");
  await appears("[data-do=accept]:not(:disabled)");
  await buttons("a result with everything", "accept");
  await press("accept");
  await appears("[data-part=done]");
  await check("The user's own check counts: done, and the next may start", () => part(2), "mayStart");
  await check("what is done is folded", () => count("[data-part=done] [data-task]"), 0);

  console.log("The others");
  await handOver(2, 3);
  await say(3, "answers");
  await press("result");
  await w.type("[data-field=proof]", "Виж списъка");
  await press("save");
  await press("cancel");
  await appears("[data-is=changed]");
  await check("a file that it was not allowed to change is marked", () => texts("[data-is=changed] li"), ["src/search/ranking.php", "src/cart/total.php ✕ не е имала право"]);
  await w.picture("7-review");
  await w.click("[data-do=again]");
  await buttons("the form for another attempt", "again-now");
  await w.type("[data-field=note]", "Върни промяната в src/cart.");
  await choose("[data-field=to]", 4);
  await press("again-now");
  await becomes(`${row(2)} .who`, "Проверка");
  await check("again, by another session", () => part(2), "mayStart");
  await press("hand-over");
  const again = await raw("[data-is=text]");
  check("the note is in the new assignment, and each file on a line", [again.includes("Това е нов опит. Бележка:\nВърни промяната в src/cart."), again.includes("- src/search\n- src/ranking")], [true, true]);
  await check("for Codex other things are marked: a skill, and not what is only for Claude Code", () => marked(), [["$ranking-rules"], ["codexSkill ред 4"], "Предай с 1 отбелязано място"]);
  await press("give");
  await say(4, "works");
  await say(4, "fails");
  await becomes(`${row(2)} .words`, "Грешка: лимитът е достигнат");
  await check("a failure, with its reason", () => part(2), "failed");
  await buttons("a task that failed", "again");
  await w.click("[data-do=again]");
  await choose("[data-field=to]", 3);
  await press("again-now");
  await becomes(`${row(2)} .who`, "Класиране");
  await handOver(2, 3);
  await w.click("[data-do=refuses]");
  await press("stop");
  await buttons("the question before a session is stopped", "stop-now");
  await check("which has the tone of danger", () => w.js(`document.querySelector("[data-do=stop-now]").dataset.tone`), "danger");
  await press("stop-now");
  await appears("article [role=alert]");
  await check("the session does not stop: the task does not say that it did", async () => [await part(2), (await text("article [role=alert]")).startsWith("Сесията не беше спряна")], ["works", true]);
  await w.click("[data-do=refuses]");
  await press("stop-now");
  await becomes(`${row(2)} .words`, "Спряна от теб");
  await check("stopped by the user, nothing goes again by itself", async () => [await part(2), await part(3)], ["failed", "queued"]);
  await buttons("a task that was stopped", "again");
  await say(3, "works");
  await check("a late word of the session changes nothing", () => part(2), "failed");
  await w.click("[data-do=again]");
  await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 420, deviceScaleFactor: 1, mobile: false });
  await w.until(`innerHeight===420`);
  await w.js(`document.querySelector("[data-do=again-now]").scrollIntoView()`);
  const scrolled = await w.js(`document.querySelector(".one").scrollTop`);
  await press("again-now");
  await becomes(`${row(2)} .words`, "Може да започне");
  await check("in a low window: after the press its name and how it stands are seen", async () => [scrolled > 0, await w.js(`document.querySelector(".one").scrollTop`)], [true, 0]);
  await w.send("Emulation.clearDeviceMetricsOverride");
  await handOver(2, 3);
  // A part of an answer that was marked in the session, by the call of the host.
  await w.click("[data-session='3'] [data-say=marked]");
  await appears("[data-field=text]");
  await check("a marked part of an answer comes into the form", () => value("[data-field=text]"), "Само тази част от отговора е маркирана.");
  for (const [n, session] of [[2, 3], [3, 4], [4, 1]]) {
    if (n > 2) {
      await handOver(n, session);
      await say(session, "answers");
      await press("result");
    }
    await w.type("[data-field=proof]", "Проверено.");
    await press("save");
    if (n < 4) await press("cancel");
    await press("confirm");
    await press("accept");
    await w.until(`!document.querySelector('.list > [data-task="${n}"]')`);
  }
  await check("all four are done", async () => [await text("[data-part=done] summary"), await count(".list > [data-task]")], ["Готови 4", 0]);
  await select(4);
  await check("the lead session does not get its own result", () => off("[data-do=to-lead]"));
  await buttons("a task that is done", null);

  console.log("An answer with faults");
  await w.click("[data-event=faults]");
  await appears("[data-is=wrong]");
  await check("each fault with its line", () => texts("[data-is=wrong] li"), [
    "Ред 4 · условие за приемане: липсва",
    "Ред 7 · Този ред не е от предложението и не е разбран",
    "Ред 9 · какво връща: липсва",
    "Ред 11 · файл: не е име вътре в проекта",
    "Ред 12 · зависи от: няма такава задача",
    "Ред 15 · име: има друга задача със същото име",
  ]);
  await check("nothing can be approved", () => off("[data-do=approve]"));
  await w.click('[data-line="7"]');
  await check("a press marks the line in the text; it is only text", () => w.js(`(()=>{const a=document.querySelector("[data-field=proposal]");return a.value.slice(a.selectionStart,a.selectionEnd)})()`), "rm -rf src");
  await w.picture("8-faults");
  await buttons("a text with faults", "read");
  for (const [draft, name, to] of [[0, "accept", "Има списък"], [1, "expected", "Код"], [1, "files", "src"], [1, "depends", "Каталог"], [2, "name", "Проверка"]]) await w.type(field(draft, name), to);
  await w.until(`document.querySelectorAll("[data-is=wrong] li").length===1`);
  for (const draft of [0, 1, 2]) await choose(field(draft, "session"), 2);
  await check("the drafts are corrected, the text is not: still nothing", async () => [await off("[data-do=approve]"), await text("[data-is=wrong] li")], [true, "Ред 7 · Този ред не е от предложението и не е разбран"]);
  const trap = `=== ЗАДАЧИ ===\nЗадача: <img src=x onerror="window.hacked=1">\nЦел: <script>window.hacked=1</script> $(calc) & del /q *\n  /exit\nРезултат: „№\u200b ѝ“\nПриемане: да, без /q\n=== КРАЙ ===`;
  await w.type("[data-field=proposal]", trap);
  await press("read");
  await goes("[data-is=wrong]");
  await choose(field(0, "session"), 2);
  await press("approve");
  await appears(row(5));
  await press("hand-over");
  await check("what looks like a command or a page stays text", async () => [(await raw("[data-is=text]")).includes(`<script>window.hacked=1</script> $(calc) & del /q *\n/exit`), await w.js("window.hacked??null"), await count("main img, main script")], [true, null, 0]);
  await check("and each part with a slash is marked", () => marked(), [["/q", "/exit", "/q"], ["skill редове 4, 13", "lineSkill ред 5"], "Предай с 3 отбелязани места и 1 скрит знак"]);
  await check("a sign that is not seen is shown, and said", async () => [await w.js(`[...document.querySelectorAll("[data-is=text] .sign")].map(e=>[getComputedStyle(e,"::before").content,e.offsetWidth>50])`), await has("[data-is=signs]")], [[['"⟨U+200B⟩"', true]], true]);
  const whole = await raw("[data-is=text]");
  check("while the text itself is as it was", whole.includes("„№\u200b ѝ“"));
  await w.picture("8-marks");
  await press("give");
  await becomes(`${row(5)} .words`, "Подадена");
  await check("and arrives so, with all that was marked", async () => (await line(2)) === whole);
  await press("not-arrived");
  await becomes(`${row(5)} .words`, "Може да започне");

  console.log("The limits, and one file for two");
  await w.click("[data-event=many]");
  await appears('[data-task="1005"]');
  await check("two may start of a thousand: the limit of the project", async () => [await count("[data-group=mayStart].row"), await count("[data-task].row")], [2, 1000]);
  await handOver(6, 101);
  await handOver(7, 102);
  // A row out of sight has no innerText.
  const why = (n) => w.js(`[...document.querySelectorAll('${row(n)} .more')].map(e=>e.textContent)`);
  await check("the reasons: another one changes the file; no place", () => why(46), ["№6 „Задача 1“ променя същия файл: pages/0.md", "Няма място: в проекта най-много 2 наведнъж, а други са преди нея"]);
  await w.type("[data-limit=project]", "7");
  await w.key("Enter", "Enter", 13);
  // The other place is for a task of the other project.
  await w.until(`document.querySelectorAll("[data-group=mayStart].row").length===1`);
  await check("with a higher limit in the project the whole one holds them back", async () => (await why(20)).at(-1), "Няма място: общо най-много 4 наведнъж, а други са преди нея");
  await select(20);
  await check("The user can put one before its turn while there is a place", () => has("[data-do=hand-over]"));
  await select(46);
  await check("but not one whose file another one changes", () => has("[data-do=hand-over]"), false);
  await w.type("[data-limit=total]", "0");
  await w.key("Enter", "Enter", 13);
  await becomes(".tasks > [role=alert]", "между 1 и 100");
  await check("a limit that cannot be is refused", () => value("[data-limit=total]"), "4");
  await w.key("Tab", "Tab", 9);
  await select(20);
  await check("and that is said until something else is chosen", () => has(".tasks > [role=alert]"), false);
  await w.js(`document.querySelector('${row(9)}').focus()`);
  const at = () => w.js(`document.activeElement.dataset.task`);
  await w.key("ArrowDown", "ArrowDown", 40);
  const down = await at();
  await w.key("ArrowUp", "ArrowUp", 38);
  await check("the arrows go from row to row", async () => [down, await at()], ["10", "9"]);

  console.log("The smallest window and the looks");
  await w.click('[data-tab="1"]');
  await select(5);
  await w.send("Emulation.setDeviceMetricsOverride", { width: 720, height: 520, deviceScaleFactor: 1, mobile: false });
  await w.until(`innerHeight===520`);
  const wide = (selector) => w.js(`[...document.querySelectorAll(${q(selector)})].filter(e=>e.scrollWidth>e.clientWidth+1||e.getBoundingClientRect().right>innerWidth+1).length`);
  await check("nothing is wider than the window", async () => [await wide("html"), await wide(".tasks"), await wide(".list"), await wide(".one")], [0, 0, 0, 0]);
  await w.picture("9-small-queue");
  await buttons("the smallest window", "hand-over");
  await press("hand-over");
  await check("nor with a text that has marks", async () => [await wide(".one"), await wide(".give, .give *"), await reached("give")], [0, 0, "give"]);
  await w.picture("9-small-marks");
  await press("cancel");
  await w.click("[data-event=example]");
  await appears('[data-draft="3"]');
  await check("and only its own sessions, not those of the large project", () => count(`${field(0, "session")} option`), 5);
  await check("nor in the preview", async () => [await wide("html"), await wide(".create"), await wide("fieldset")], [0, 0, 0]);
  await w.js(`document.querySelector("[data-do=approve]").scrollIntoView()`);
  await check("the approval can be reached", () => w.js(`(()=>{const b=document.querySelector("[data-do=approve]").getBoundingClientRect();return document.elementFromPoint(b.x+5,b.y+5)?.dataset.do})()`), "approve");
  await w.picture("9-small-preview");
  await buttons("the preview in the smallest window", "approve");
  await check("and covers no field that Tab goes to", () => covered("[data-field=proposal]", 42), []);
  // As in a narrow place of the real window.
  await w.js(`document.querySelector("main").style.maxWidth="460px"`);
  await w.click('[data-view="queue"]');
  const seen = (selector) => w.js(`document.querySelector(${q(selector)}).offsetWidth>0`);
  await check("in a narrow place the task takes the room of the list", async () => [await seen(".list"), await seen(".one"), await wide(".one")], [false, true, 0]);
  await buttons("a narrow place, with the way back", "hand-over");
  await press("back");
  await check("and gives it back", async () => [await seen(".list"), await wide(".list")], [true, 0]);
  await w.js(`document.querySelector("main").style.maxWidth=""`);
  await w.send("Emulation.clearDeviceMetricsOverride");
  /** The least contrast between a text of the panel and what is under it. */
  const contrast = () =>
    w.js(`(()=>{const c=document.createElement("canvas").getContext("2d",{willReadFrequently:true});
      const rgb=v=>{c.clearRect(0,0,1,1);c.fillStyle=v;c.fillRect(0,0,1,1);return [...c.getImageData(0,0,1,1).data]};
      const light=v=>{const [r,g,b]=rgb(v).map(x=>(x/=255)<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b};
      const under=e=>{for(;e;e=e.parentElement){const v=getComputedStyle(e).backgroundColor;if(rgb(v)[3]===255)return light(v)}return 1};
      let least=99;for(const e of document.querySelectorAll(".tasks *")){if(![...e.childNodes].some(n=>n.nodeType===3&&n.data.trim())&&!e.value||e.disabled||!e.offsetWidth)continue;const a=light(getComputedStyle(e).color),b=under(e);least=Math.min(least,(Math.max(a,b)+.05)/(Math.min(a,b)+.05))}return least})()`);
  await w.click("[data-event=faults]");
  await appears("[data-is=wrong]");
  const grounds = [];
  for (const look of ["modern", "2026", "none"])
    for (const theme of ["light", "dark"]) {
      await choose("[data-do=look]", look);
      await choose("[data-do=theme]", theme);
      let least = 99;
      for (const [tab, view] of [[1, "create"], [1, "queue"], [2, "queue"]]) {
        await w.click(`[data-tab="${tab}"]`);
        await w.click(`[data-view="${view}"]`);
        if (view === "queue") await select(tab === 1 ? 5 : 6);
        const marks = tab === 1 && view === "queue";
        if (marks) await press("hand-over");
        await pause(100, "one colour goes over into another");
        least = Math.min(least, await contrast());
        if (tab === 1) await w.picture(`10-${look}-${theme}-${view}`);
        if (marks) await press("cancel");
      }
      grounds.push(await w.js(`getComputedStyle(document.querySelector(".tasks")).backgroundColor`));
      check(`${look}, ${theme}: every text can be read (contrast ${least.toFixed(1)})`, least >= 4.5);
    }
  console.log(`     ${looked.told()}`);
  check("light and dark are two grounds in each look", [grounds[0] !== grounds[1], grounds[2] !== grounds[3], grounds[4] !== grounds[5]], [true, true, true]);
  check("no problem in the page", w.problems, []);

  console.log("A close and a new start");
  await w.click('[data-tab="1"]');
  await handOver(5, 2);
  await say(2, "asks");
  const place = w.place;
  let processes = family(w.pid);
  await w.close({ keep: true });
  await ends("the cross ends everything", processes);
  const files = readdirSync(place, { recursive: true, withFileTypes: true }).filter((f) => f.isFile());
  const holds = (word) => files.filter((f) => ["utf8", "utf16le"].some((how) => readFileSync(join(f.parentPath, f.name)).includes(Buffer.from(word, how)))).map((f) => f.name);
  check("the texts of the tasks are in their database and nowhere else", [...new Set([...holds("Точният номер"), ...holds("40-17 ѝ")])].filter((name) => !name.startsWith("tasks.sqlite")), []);
  w = await open(pictures, place);
  // On the faulty proposal from above, which is not approved.
  await appears("[data-draft]");
  await w.click('[data-view="queue"]');
  await appears(row(5));
  await check("what waited for him waits no more, and nothing was handed over", async () => [await part(5), await text(`${row(5)} .words`), await line(1), await line(2)], ["failed", "Задачата беше прекъсната при затварянето, докато чакаше твоя отговор", "", ""]);
  await select(5);
  await check("what it asked is still there to be read, in the opened task", async () => (await text("[data-is=question]")).includes("в отделна група?"));
  await w.click('[data-tab="2"]');
  await appears(row(6));
  await check("what was in work is interrupted", async () => [await part(6), await text(`${row(6)} .words`), await count("[data-group=works].row, [data-group=handed].row")], ["failed", "Задачата беше прекъсната при затварянето", 0]);
  await select(6);
  await check("it can be given again, or its answer found", async () => [await has("[data-do=again]"), await has("[data-do=result]")], [true, true]);
  await w.picture("11-restart");
  await buttons("a task that the close interrupted", "again");
  await say(2, "works");
  await w.click('[data-tab="1"]');
  await appears(row(5));
  await pause(300, "a task that would begin again has no sign");
  await check("its session works on something else: the task stays cut", () => part(5), "failed");
  await w.js(`window.__TAURI_INTERNALS__.invoke("forget")`);
  await w.click('[data-tab="2"]');
  await becomes(".list", "Още няма задачи");
  await check("a project that is removed takes its tasks from the page", async () => [await count("[data-task]"), await has("[data-task-open]")], [0, false]);
  await check("with no lead session it is said how to get one, and nothing is named that is not there", async () => [await text(".list"), await texts("header button")], [
    "Още няма задачи. Те идват от предложение на водеща сесия, а този проект няма такава. Направи една от сесиите водеща: десен бутон върху таба ѝ и „Направи водеща“.",
    ["Опашка"],
  ]);
  await w.picture("12-no-lead");
  await w.js(`desk.showProposal(2, "Задача: нещо")`);
  await appears("[data-field=proposal]");
  await check("what cannot be kept is said", () => text("[data-is=unkept]"), "Ако програмата се затвори, написаното тук ще се изгуби. Този проект не е познат.");
  await check("a text that is there already can still be read", async () => [await texts("header button"), await w.js(`document.querySelector("[data-field=proposal]").value`)], [["Опашка", "От предложение"], "Задача: нещо"]);
  await w.close();
}

/** Closes the window, `hard` as a sudden end from outside, and opens it on the same data. */
async function again(how) {
  const { place } = w;
  await w.close({ ...how, keep: true });
  w = await open(pictures, place);
  await appears(".tasks");
  await w.until(`document.querySelector("[data-is=create]")||document.querySelector(".list")?.innerText.trim()`);
  // A press before the page is drawn is lost, and nobody can press that early.
  await w.until(`performance.getEntriesByType("paint").length>0`);
  await pause(300, "what a page that has just opened draws after its first picture");
}
/** All that stands in the fields of the proposal and of the drafts. */
const fields = () =>
  w.js(`[...document.querySelectorAll("[data-is=create] [data-field]")].map(e=>[e.closest("[data-draft]")?.dataset.draft??"",e.dataset.field,e.type==="checkbox"?e.checked:e.value].join(" "))`);
const resultFields = () => w.js(`[...document.querySelectorAll(".give [data-field]")].map(e=>e.value)`);
/** Until this is what the library has: what is typed is written down a moment later, and on a busy
 * computer the moment is long. */
const asked = (name, given) => w.js(`window.__TAURI_INTERNALS__.invoke("plugin:desk-tasks|${name}",${q(given)})`);
const proposalIs = (what, project, good) => until(`written down: ${what}`, () => asked("unapproved", { project }), (kept) => good(kept?.what));
const resultIs = (what, number, good) => until(`written down: ${what}`, () => asked("task", { number }), ({ unsaved }) => good(unsaved?.what));
const WHEN = /на \d{1,2} \S+ в \d\d:\d\d/;

/** The files of a task that he has checked, and what happens to them after it. They are made here. */
async function changed() {
  console.log("Files that are changed after a check");
  w = await open(pictures);
  await appears(".tasks");
  const shop = join(w.place, "shop");
  const write = (name, words) => {
    mkdirSync(dirname(join(shop, name)), { recursive: true });
    writeFileSync(join(shop, name), words);
  };
  const look = () => w.js(`desk.look()`);
  const warned = () => texts("[data-is=stale] li");
  const HOUR = /на \d{1,2} \S+ в \d\d:\d\d/;
  write("src/a.txt", "едно");
  write("src/b.txt", "две");
  write("src/.env", "KEY=made-up");
  write("other/c.txt", "друго");
  await w.js(`desk.showProposal(1, "=== ЗАДАЧИ ===\\nЗадача: Класиране\\nЦел: Ц\\nРезултат: Р\\nФайл: src\\nПриемане: Тестовете минават\\n=== КРАЙ ===")`);
  await appears(field(0, "goal"));
  await choose(field(0, "session"), 2);
  await press("approve");
  await appears(row(1));
  await handOver(1, 2);
  await pause(1100, "the files have to be written after the task was taken");
  write("src/a.txt", "ЕДНО");
  write("src/deep/new.txt", "ново");
  write("other/c.txt", "ДРУГО");
  await say(2, "answers");
  await press("result");
  await appears("[data-is=written]");
  await check("what was written meanwhile where the task may write is offered, and nothing is ticked", async () => [await texts("[data-is=written] label"), await count("[data-is=written] :checked"), await value("[data-field=files]")], [["src/a.txt", "src/deep/new.txt"], 0, ""]);
  await w.picture("20-written");
  await w.click("[data-is=written] label:nth-of-type(1) input");
  await w.click("[data-is=written] label:nth-of-type(2) input");
  await check("a tick puts it in the list", () => value("[data-field=files]"), "src/a.txt\nsrc/deep/new.txt");
  await w.click("[data-is=written] label:nth-of-type(2) input");
  await check("and takes it out again", () => value("[data-field=files]"), "src/a.txt");
  await w.type("[data-field=files]", "src/a.txt\nsrc/b.txt\nsrc/.env\nsrc");
  await w.type("[data-field=proof]", "npm test: 12 минаха");
  await buttons("the form with files to choose", "save");
  await press("save");
  await press("cancel");
  await press("confirm");
  await appears("[data-do=accept]:not(:disabled)");
  await check("what is known less of is said beside its name", () => texts("[data-is=changed] li"), ["src/a.txt", "src/b.txt", "src/.env · следи се само по размер и час: не се отваря", "src · не се следи: папка или нещо, което не може да се прочете"]);
  await check("nothing is changed yet", () => has("[data-is=stale]"), false);

  write("src/a.txt", "друго съдържание");
  rmSync(join(shop, "src/b.txt"));
  await look();
  await appears("[data-is=stale]");
  const first = await warned();
  await check("the warning names the files", async () => [await text("[data-is=stale] p b"), first.map((one) => one.replace(HOUR, "…")), await text(`${row(1)} [data-is=stale-row]`)], [
    "Проверката е направена преди последните промени. Необходима е нова проверка.",
    ["src/a.txt · променен … · не се знае от кого", "src/b.txt · вече го няма"],
    "◷ 2 файла са сменени след проверката",
  ]);
  await check("his check is said to be old, and he may still accept", async () => [(await text("[data-is=conditions] .old")).endsWith("Остаряла."), await has("[data-is=conditions] .proof"), await off("[data-do=accept]")], [true, false, false]);
  await buttons("a check that is older than the files", "prove-again");
  await w.picture("21-stale");
  await choose("[data-do=theme]", "dark");
  await pause(150, "one colour goes over into another");
  await w.picture("22-stale-dark");
  await choose("[data-do=theme]", "system");
  await press("see-changes");
  await check("the way to the changes", () => text("[role=status][data-is=said]"), "Тук биха се показали промените в проекта.");

  // Changed once more, and the page has not heard of it.
  write("src/b.txt", "съвсем друго");
  await press("accept");
  await appears("article [role=alert]");
  await check("he accepts only what he has seen", async () => [await text("article [role=alert]"), await part(1)], ["Междувременно файловете пак се смениха. Виж кои са и натисни отново.", "review"]);
  await w.until(`document.querySelectorAll("[data-is=stale] li")[1]?.innerText.includes("променен")`);
  await press("prove-again");
  await goes("[data-is=stale]");
  await check("looked at again: his check holds for the files as they are", async () => [(await count("[data-is=conditions] .proof")), await count("[data-is=conditions] .old"), await has(`${row(1)} [data-is=stale-row]`)], [1, 0, false]);
  await press("accept");
  await appears("[data-part=done]");
  await select(1);

  write("src/a.txt", "след приемането");
  await look();
  await appears("[data-is=stale]");
  await buttons("done, and a file was changed later", "prove-again");
  write("src/a.txt", "друго съдържание");
  await look();
  await goes("[data-is=stale]");
  await check("put back to the same content: nothing is said any more", () => part(1), "done");
  write("src/a.txt", "и пак");
  await look();
  await appears("[data-is=stale]");
  await again();
  await select(1);
  await appears("[data-is=stale]");
  await check("after a new start it is still known", async () => (await warned()).map((one) => one.replace(HOUR, "…")), ["src/a.txt · променен … · не се знае от кого"]);
  await press("unfollow");
  await goes("[data-is=stale]");
  await check("not followed any more, and that is said", () => text("[data-is=not-followed]"), "Файловете на тази задача не се следят: така избра. Нова проверка ги следи пак.");
  const problems = w.problems;
  await w.close();
  check("the page had no error", problems, []);
}

/** Commands and files that a session is seen to do: what they fill, and what only the user can. */
async function seen() {
  console.log("Commands and files that were seen");
  w = await open(pictures);
  await appears(".tasks");
  const shop = join(w.place, "shop");
  mkdirSync(join(shop, "src"), { recursive: true });
  const write = (name, words) => writeFileSync(join(shop, name), words);
  const did = (session, what, ended = "", helper = false) => w.js(`window.__TAURI_INTERNALS__.invoke("did",${JSON.stringify({ session, what, ended, helper })})`);
  const plain = async (selector) => (await texts(selector)).map((one) => one.replaceAll(/(?:на )?\d{1,2} \S+ в \d\d:\d\d/g, "…"));
  const conditions = () => plain("[data-is=conditions] li > .text, [data-is=conditions] li > .bad");
  await w.js(`desk.showProposal(1, "=== ЗАДАЧИ ===\\nЗадача: Търсене\\nЦел: Ц\\nРезултат: Р\\nФайл: src\\nПриемане: \`npm test\` минава\\nПриемане: Няма предупреждения\\n=== КРАЙ ===")`);
  await appears(field(0, "goal"));
  await check("before he approves he sees which command will be asked for", () => text("[data-is=will-run]"), "Сесията ще бъде помолена да пусне: `npm test`");
  await choose(field(0, "session"), 2);
  await press("approve");
  await appears(row(1));
  await press("hand-over");
  await check("the session is asked to run the command alone", async () => (await text("[data-is=text]")).includes("Командите в обратни кавички пускай всяка сама, точно както е написана"), true);
  await press("cancel");
  await handOver(1, 2);
  write("src/a.txt", "едно");
  await did(2, "src/a.txt");
  await did(2, "npm test", "failed");
  await did(2, "npm test", "good", true);
  await did(2, "npm run lint", "good");
  await did(3, "npm test", "good");
  await say(2, "answers");
  await press("result");
  await check("the file that it was seen to write stands in the form", async () => [await value("[data-field=files]"), await has("[data-is=from-seen]")], ["src/a.txt", true]);
  await w.picture("23-seen-files");
  await press("save");
  await press("cancel");
  await check("a command that ended badly checks nothing, and one of another session is not of this task", conditions, ["✕ Видяно: „npm test“ завърши с грешка (…).", "✕ Липсва проверка"]);
  await check("both conditions are missing", () => off("[data-do=accept]"), true);
  await w.picture("24-failed-check");
  await did(2, "src/late.txt");
  await appears("[data-is=later]");
  await check("what it writes after its result is named", () => texts("[data-is=later] li"), ["src/late.txt"]);
  await press("result");
  await check("and is offered for the result", () => text("[data-is=written-later]"), "Написани от сесията, след като резултатът беше записан, и не са в него: src/late.txt");
  await press("cancel");

  await w.click("[data-is=conditions] li:nth-child(2) [data-do=pick]");
  await check("he chooses among its commands, and only one that ended well", async () => [await plain("[data-is=runs] li"), await count("[data-do=prove-by]")], [["npm run lint без грешка · … Това е проверката", "npm test без грешка · … · може да е пусната в друга папка Това е проверката", "npm test с грешка · …"], 2]);
  await w.picture("25-pick");
  // The file goes on being written, and the page has not heard of it.
  await pause(1100, "the hour of the file has to be later than what the session was seen to write");
  write("src/a.txt", "едно и половина");
  await press("prove-by");
  await appears("article [role=alert]");
  await check("his press does not speak for a file that he has not seen", async () => [await text("article [role=alert]"), await plain("[data-is=since] li"), (await conditions())[1]], ["Междувременно файловете пак се смениха. Виж кои са и натисни отново.", ["src/a.txt · променен … · не се знае от кого"], "✕ Липсва проверка"]);
  await w.picture("25-since");
  write("src/a.txt", "едно");
  await w.js(`desk.look()`);
  await goes("[data-is=since]");
  await press("prove-by");
  await goes("[data-is=runs]");
  await check("it is said that nobody has seen what the command checked", () => text("[data-is=only-seen]"), "Видяно е само, че командата е завършила без грешка, не и какво е проверила.");
  await check("the command that he chose is the check", async () => (await conditions())[1], "✓ Видяно: „npm run lint“ завърши без грешка (…).");
  await w.type("[data-is=conditions] li:nth-child(1) [data-field=more-proof]", "Пуснах го аз, минава");
  await w.click("[data-is=conditions] li:nth-child(1) [data-do=prove]");
  await appears("[data-do=accept]:not(:disabled)");
  await check("his own check after a bad command decides", conditions, ["✕ Видяно: „npm test“ завърши с грешка (…).", "✓ Ти: Пуснах го аз, минава (…)", "✓ Видяно: „npm run lint“ завърши без грешка (…)."]);

  await pause(1100, "the file has to be of another second than the check");
  write("src/a.txt", "две");
  await did(3, "src/a.txt");
  await appears("[data-is=stale]");
  await check("who wrote it last is said when it was seen", () => plain("[data-is=stale] li"), ["src/a.txt · променен … · последно е видяно да го пише Класиране"]);
  await w.picture("26-who-wrote");
  await choose("[data-do=theme]", "dark");
  await pause(150, "one colour goes over into another");
  await w.picture("27-who-wrote-dark");
  await choose("[data-do=theme]", "system");
  await press("prove-again");
  await goes("[data-is=stale]");
  await check("the command keeps its hour, and what he looked at after it is said", async () => (await conditions())[2], "✓ Видяно: „npm run lint“ завърши без грешка (…). Ти прегледа променените след това файлове (…).");
  await press("accept");
  await appears("[data-part=done]");
  const problems = w.problems;
  await w.close();
  check("the page had no error", problems, []);
}

async function kept() {
  console.log("A proposal that is not approved");
  w = await open(pictures);
  await appears(".tasks");
  // For a second project.
  await w.click("[data-event=many]");
  await appears(row(1000));
  await w.js(`desk.showProposal(2, "=== ЗАДАЧИ ===\\nЗадача: Друга\\nЦел: Ц\\nРезултат: Р\\nПриемане: да\\n=== КРАЙ ===")`);
  await appears(field(0, "goal"));
  await w.type(field(0, "goal"), "Поправка в големия проект");
  await w.click("[data-event=example]");
  await appears('[data-draft="3"]');
  await w.type(field(0, "name"), "Каталог на № 40-17");
  await w.js(`document.activeElement.blur()`);
  await w.type(field(0, "goal"), "Моя поправка: „ѝ“ и $(calc) са думи.\nВтори ред");
  await w.type(field(0, "expected"), "Друг списък");
  await w.type(field(0, "accept"), "Първо\nВторо");
  await w.type(field(1, "files"), "src/search\nsrc/нова");
  await w.type(field(3, "depends"), "");
  await w.click(field(1, "own-copy"));
  for (const [draft, session] of [[0, 2], [1, 3], [2, 4]]) await choose(field(draft, "session"), session);
  await proposalIs("the last session that was chosen", 1, (kept) => kept?.drafts?.[2]?.session === 4);
  const before = await fields();
  await check("nothing says that it is from before while it is new", () => has("[data-is=before]"), false);
  await again();
  await check("closed as usual: the page opens on it, with every correction", async () => [await fields(), await has('[data-view=create][aria-pressed=true]')], [before, true]);
  const from = await text("[data-is=before]");
  check("with the day and the hour, and that nothing of it is approved or sent", [WHEN.test(from), from.replace(WHEN, "…")], [true, "Това е отпреди затварянето на програмата, запазено …. Още нищо от него не е одобрено и не е изпратено на сесия."]);
  await check("no task was made, and what is missing is still said", async () => [await text("[data-is=nobody]"), await text("[data-do=approve]"), (await text(".create")).includes("Промените ти в задачите долу ще се изгубят.")], ["Избери сесия за: Решение", "Одобри 4 задачи", true]);
  await w.picture("13-kept-proposal");
  await buttons("a proposal from before", "approve");
  await w.click('[data-tab="2"]');
  await appears(field(0, "goal"));
  await check("the other project has its own", async () => [await count("[data-draft]"), await value(field(0, "goal"))], [1, "Поправка в големия проект"]);
  await w.click('[data-tab="1"]');
  await appears('[data-draft="3"]');
  await again();
  await check("it is not written anew by an opening: the hour is the same", async () => [await text("[data-is=before]"), await fields()], [from, before]);

  await w.type(field(2, "goal"), "Втора поправка");
  await w.type("[data-field=proposal]", `${await value("[data-field=proposal]")}\nБележка под текста`);
  await proposalIs("the last words under the text", 1, (kept) => kept?.text.endsWith("Бележка под текста"));
  const second = await fields();
  await again({ hard: true });
  await check("ended from outside: it is there, with the corrections made after the first return", async () => [await fields(), second.some((one) => one.includes("Втора поправка")) && second[0].endsWith("Бележка под текста")], [second, true]);
  await w.click('[data-draft="3"] [data-do=remove]');
  await proposalIs("one task less", 1, (kept) => kept?.drafts.length === 3);
  await again({ hard: true });
  await check("„Махни“: that one does not come back, the others do", () => w.js(`[...document.querySelectorAll("[data-draft] [data-field=name]")].map(e=>e.value)`), ["Каталог на № 40-17", "Класиране", "Проверка"]);
  await press("read");
  await appears('[data-draft="3"]');
  await check("„Прочети отначало“: it is not from before any more", () => has("[data-is=before]"), false);
  await proposalIs("the drafts as they were read", 1, (kept) => kept?.drafts?.[0].name === "Каталог" && kept.drafts.length === 4);
  await again();
  await check("and the corrections do not come back", async () => [await value(field(0, "name")), await count("[data-draft]"), (await text(".create")).includes("Промените ти")], ["Каталог", 4, false]);
  for (const [draft, session] of [[0, 2], [1, 3], [2, 4], [3, 1]]) await choose(field(draft, "session"), session);
  await press("approve");
  await appears(row(1001));
  // At once: the approval has taken it away already.
  await again({ hard: true });
  await appears(row(1001));
  const empty = async () => {
    await w.click('[data-view="create"]');
    await appears("[data-field=proposal]");
    return [await value("[data-field=proposal]"), await count("[data-draft]"), await has("[data-is=before]")];
  };
  await check("approved: the four tasks are there once, and the proposal is gone", async () => [await count("[data-task].row"), await empty()], [4, ["", 0, false]]);
  await again();
  await check("and not back after one more opening", async () => [await count("[data-task].row"), await empty()], [4, ["", 0, false]]);
  await w.click('[data-tab="2"]');
  await appears(field(0, "goal"));
  await check("that of the other project is still there", () => value(field(0, "goal")), "Поправка в големия проект");
  const whole = await value("[data-field=proposal]");
  await w.type("[data-field=proposal]", "");
  await goes("[data-draft]");
  await w.type("[data-field=proposal]", whole);
  await appears(field(0, "goal"));
  await check("emptied by mistake: the same text brings the corrections back", () => value(field(0, "goal")), "Поправка в големия проект");
  await w.type("[data-field=proposal]", "");
  await goes("[data-draft]");
  await proposalIs("nothing any more", 2, (kept) => kept === undefined);
  await again();
  await w.click('[data-tab="2"]');
  await appears(row(1));
  await check("emptied: it is gone", () => has("[data-draft]"), false);
  await w.click('[data-tab="1"]');

  console.log("A result that is not saved");
  await handOver(1001, 2);
  await say(2, "answers");
  await press("result");
  await w.type("[data-field=text]", "Наполовина написан резултат, № 40-17 ѝ");
  await w.type("[data-field=files]", "docs/a.md\n");
  await w.type("[data-field=proof]", "Броих ги");
  await resultIs("the last field", 1001, (kept) => kept?.proofs.includes("Броих ги"));
  const result = await resultFields();
  await select(1002);
  await select(1001);
  await check("another task and back: it is said that there is one", () => text("[data-is=unsaved]"), "Има написан резултат, който не е запазен.");
  await press("result");
  await check("and it is as it was", () => resultFields(), result);
  // Another one asks him something, and the end comes from outside.
  await select(1004);
  await check("a task that nobody typed for says nothing", () => has("[data-is=unsaved]"), false);
  await w.type("[data-limit=project]", "9");
  await w.key("Enter", "Enter", 13);
  await again({ hard: true });
  await select(1001);
  await check("ended from outside: the task was cut, and the result waits", async () => [await part(1001), WHEN.test((await text("[data-is=unsaved]")).replace("(от ", "на ")), await text(".state")], ["failed", true, "Задачата беше прекъсната при затварянето"]);
  await w.picture("14-kept-result");
  await buttons("a task with a result from before", "result");
  await press("again");
  await check("another attempt says that it would take the typed result away", () => text("[data-is=goes]"), "Написаният резултат, който не е запазен, ще се махне.");
  await press("cancel");
  await press("result");
  await check("with every field, and from when it is", async () => [await resultFields(), WHEN.test(await text("[data-is=before]"))], [result, true]);
  await buttons("the form of a result from before", "save");
  await press("cancel");
  await resultIs("nothing any more", 1001, (kept) => kept === undefined);
  await again();
  await select(1001);
  await check("left with „Откажи“: it does not come back", () => has("[data-is=unsaved]"), false);
  await press("result");
  await w.type("[data-field=text]", "Целият резултат");
  for (const n of await w.js(`[...document.querySelectorAll("[data-field=proof]")].map((_,n)=>n)`)) {
    await w.js(`document.querySelectorAll("[data-field=proof]")[${n}].id="proof${n}"`);
    await w.type(`#proof${n}`, "да");
  }
  await press("save");
  await press("give");
  await appears("[data-is=sent]");
  await check("given to the lead session: said with the hour, and to press Enter there", async () => /^Подадено на водещата в \d\d:\d\d\. Там ти натискаш Enter\.$/.test(await text("[data-is=sent]")));
  // Without waiting for the disk: what is saved was taken off it before the result could be sent.
  await again({ hard: true });
  await select(1001);
  const sent = await text("[data-is=sent]");
  check("after an end it still says when, and that he has to look there", [WHEN.test(sent), sent.replace(WHEN, "…")], [true, "Подадено на водещата …. Оттогава програмата е затваряна: виж в разговора ѝ дали текстът е стигнал."]);
  await check("saved: no result waits", async () => [await part(1001), await has("[data-is=unsaved]")], ["review", false]);
  for (let left = await count("[data-do=confirm]"); left; left--) {
    await press("confirm");
    await w.until(`document.querySelectorAll("[data-do=confirm]").length===${left - 1}`);
  }
  await press("accept");
  await appears("[data-part=done]");

  console.log("A task that waited for an answer");
  await handOver(1002, 3);
  await say(3, "asks");
  await becomes(`${row(1002)} .words`, "Чака те: въпрос по задачата");
  await check("while the program runs it waits for him", () => part(1002), "waits");
  await again({ hard: true });
  await appears(row(1002));
  await check("ended from outside: it is cut, with what it had been doing, and nobody waits", async () => [await part(1002), await text(`${row(1002)} .words`), await has("[data-part=waits]")], [
    "failed",
    "Задачата беше прекъсната при затварянето, докато чакаше твоя отговор",
    false,
  ]);
  await check("its row asks for nothing any more", () => has(`${row(1002)} .more`), false);
  await select(1002);
  await check("its question is there to be read, and nothing went by itself", async () => [(await text("[data-is=question]")).startsWith("Питаше те:"), await line(3), await has("[data-do=again]"), await has("[data-do=result]"), await has("[data-do=go]")], [true, "", true, true, false]);
  await w.picture("15-was-waiting");
  await buttons("a task that was cut while it waited", "again");

  console.log("What a sudden end costs");
  const costs = [];
  const over = [];
  const seen = [];
  for (let n = 0; n < 5; n++) {
    await w.click('[data-view="create"]');
    await appears("[data-field=proposal]");
    await w.type("[data-field=proposal]", "=");
    const at = [performance.now()];
    // How long this computer needs now for one writing, and how late a clock of the page is. What a
    // sudden end costs has both in it, and they are not of the program.
    await w.js(`(()=>{window.slow={late:0,writing:0};let was=performance.now();setInterval(()=>{const now=performance.now();slow.late=Math.max(slow.late,now-was-10);was=now},10);
      new PerformanceObserver(l=>{for(const e of l.getEntries())if(decodeURIComponent(e.name).includes("keep_unapproved"))slow.writing=Math.max(slow.writing,e.duration)}).observe({type:"resource"})})()`);
    let slow;
    let sending = 0;
    // A sign every 30 ms or so, faster than a person; the end comes in the middle of it.
    for (const end = performance.now() + 1500 + n * 57; performance.now() < end; slow = await w.js("window.slow")) {
      at.push(performance.now());
      await w.send("Input.insertText", { text: "а" });
      sending = Math.max(sending, performance.now() - at.at(-1));
      await pause(15, "the time between two letters");
    }
    const ended = performance.now();
    await again({ hard: true });
    await appears("[data-field=proposal]");
    const there = (await value("[data-field=proposal]")).length;
    costs.push(there < at.length ? ended - at[there] : 0);
    over.push(costs.at(-1) - 2 * slow.writing - slow.late - sending);
    seen.push([slow.writing, slow.late].map(Math.round).join(" and "));
    await check(`time ${n + 1}: the beginning is whole`, async () => [there > 1, await value("[data-field=proposal]")], [true, `=${"а".repeat(there - 1)}`]);
  }
  console.log(`     what was typed in the last ${costs.map((c) => Math.round(c)).join(", ")} ms before the end was lost`);
  console.log(`     the longest writing and the latest clock of the page meanwhile, ms: ${seen.join(", ")}`);
  check("never more than half a second, without what a busy computer adds", Math.max(...over) < 500);
  check("no problem in the page", w.problems, []);
  await w.close();
}

async function times() {
  console.log("Measured");
  w = await open();
  await appears(".tasks");
  const drawn = `new Promise(done=>requestAnimationFrame(()=>{const c=new MessageChannel();c.port1.onmessage=()=>done();c.port2.postMessage(0)}))`;
  const ms = (list) => `median ${Math.round(middle(list))}, longest ${Math.round(Math.max(...list))}`;
  // Fifty tasks with long texts, just under the 256 KB that the library reads.
  await w.click('[data-view="create"]');
  await appears("[data-field=proposal]");
  await w.js(`(()=>{const one=n=>"Задача: Задача "+n+"\\nЦел: "+"Дълъг текст ".repeat(150)+"\\nРезултат: "+"Списък ".repeat(140)+"\\nПриемане: да\\n";
    let t="=== ЗАДАЧИ ===\\n";for(let n=1;n<=50;n++)t+=one(n);t+="=== КРАЙ ===";const a=document.querySelector("[data-field=proposal]");a.value=t;a.dispatchEvent(new Event("input",{bubbles:true}));window.size=new TextEncoder().encode(t).length})()`);
  const reads = [];
  for (let i = 0; i < 10; i++) {
    reads.push(await w.js(`(async()=>{const old=document.querySelector("[data-draft]");const from=performance.now();document.querySelector("[data-do=read]").click();
      while(!document.querySelector('[data-draft="49"]')||document.querySelector("[data-draft]")===old)await new Promise(r=>setTimeout(r));await ${drawn};return performance.now()-from})()`)); // fixed: asks again at once
    await pause(200, "between two measurements");
  }
  console.log(`     the preview of ${Math.round((await w.js("window.size")) / 1024)} KB with 50 tasks, from the press to the screen, 10 times, ms: ${ms(reads)}`);
  await w.click("[data-event=example]");
  await appears('[data-draft="3"]');
  await w.until(`document.querySelectorAll("[data-draft]").length===4`);
  for (const draft of [0, 1, 2, 3]) await choose(field(draft, "session"), draft + 1);
  await press("approve");
  await appears(row(4));
  await select(1);
  await press("hand-over");
  await press("give");
  await becomes(`${row(1)} .words`, "Подадена");
  const times = (session, n) =>
    w.js(`(async()=>{const say=what=>window.__TAURI_INTERNALS__.invoke("say",{session:${session},what});const all=[];await say("works");await new Promise(r=>setTimeout(r,300)); // fixed: the measuring begins at rest
      const group=()=>document.querySelector('[data-task="${n}"]').dataset.group;
      for(let i=0;i<50;i++)for(const what of ["asks","works"]){const was=group();const from=performance.now();void say(what);while(group()===was)await new Promise(r=>requestAnimationFrame(r));await ${drawn};
        all.push(performance.now()-from);await new Promise(r=>setTimeout(r,120))}return all})()`); // fixed: between two measurements
  const said = (title, list) => console.log(`     from a word of a session to the screen, ${title}, ${list.length} changes, ms: median ${Math.round(middle(list))}, 95 of 100 under ${Math.round([...list].sort((a, b) => a - b)[94])}, longest ${Math.round(Math.max(...list))}`);
  said("4 tasks", await times(1, 1));
  await w.click("[data-event=many]");
  await appears(row(1004));
  const draws = [];
  for (let i = 0; i < 10; i++) {
    await w.click('[data-tab="1"]');
    await pause(200, "between two measurements");
    draws.push(await w.js(`(async()=>{const from=performance.now();document.querySelector('[data-tab="2"]').click();while(!document.querySelector('[data-task="1004"]'))await new Promise(r=>setTimeout(r));await ${drawn};return performance.now()-from})()`)); // fixed: asks again at once
  }
  console.log(`     the queue with 1000 tasks, from the press to the screen, 10 times, ms: ${ms(draws)}`);
  await select(5);
  await press("hand-over");
  await press("give");
  await becomes(`${row(5)} .words`, "Подадена");
  said("1000 tasks", await times(101, 5));
  const processes = family(w.pid);
  const sum = (what) => processes.reduce((n, p) => n + p[what], 0);
  console.log(`     one reading of the memory with 1000 tasks: ${sum("own")} MB of its own in ${processes.length} processes, working set ${sum("set")} MB`);
  await w.close();
  await ends("nothing is left", processes);
}

try {
  const only = ["--kept", "--changed", "--seen"].find((one) => process.argv.includes(one));
  if (!only) await all();
  if (only !== "--kept" && only !== "--seen") await changed();
  if (!only || only === "--seen") await seen();
  if (only !== "--changed" && only !== "--seen") await kept();
  if (!process.argv.includes("--no-times") && !only) await times();
} catch (e) {
  counted.failed++;
  console.log(`FAIL ${e.stack}`);
  await w?.picture("failed").catch(() => {});
  await w?.close().catch(() => {});
}
const whole = !["--kept", "--changed", "--no-times"].some((one) => process.argv.includes(one));
process.exitCode = counted.finish(whole ? NUMBER : undefined);
