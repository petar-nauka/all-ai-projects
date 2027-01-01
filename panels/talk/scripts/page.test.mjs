// A made-up program that is not Codex has a conversation on the page: its maker says what happens,
// and a person answers with the mouse and the keys. In an Edge without a window.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { open } from "./page.mjs";

const alive = { server: { stage: "alive" }, turn: null, rests: null, earlier: null, unread: null, unkept: null };
const command = (number, state = "waiting") => ({
  kind: "request", number, what: "command", reason: "Иска да види файловете.", command: "dir", folder: null, root: null,
  network: null, permissions: null, changes: [], elsewhere: false, raw: { command: "dir" }, state,
});
const answer = (text, finished = false) => ({ kind: "answer", text, finished, by: { model: "ара", effort: null } });

let w;
/** Every word that was on the page, with what a button says when the mouse stands on it. */
let words = "";
const read = async () => (words += await w.js(`document.body.innerText + [...document.querySelectorAll("*")].map((e) => [e.title, e.ariaLabel, e.placeholder].join(" ")).join(" ")`));
before(async () => (w = await open()));
after(() => w?.close());

test("nothing starts before a press", async () => {
  await w.tell({ whole: true, top: { ...alive, server: { stage: "ended", code: null, asked: true, lastWords: "" }, rests: "new" } });
  assert.equal(await w.text("[data-is=earlier] p"), "Папагалът още не е пуснат тук.");
  await read();
  assert.deepEqual(await w.asked("start"), []);
  await w.click("[data-do=go-on]");
  assert.deepEqual(await w.asked("start"), [[false]]);
});

test("a conversation says that it is from before the closing only when there was a closing", async () => {
  const kept = (at) => ({ ...alive, server: { stage: "ended", code: null, asked: true, lastWords: "" }, rests: "returns", earlier: { at, cut: false, other: null, listed: false } });
  const line = async (at) => {
    await w.tell({ whole: true, top: kept(at), entries: [[0, answer("Готово.", true)]] });
    await w.until(`document.querySelector("[data-is=from]")`);
    return (await w.text("[data-is=from]")).replace(/\d\d\.\d\d\.\d{4} г\. в \d\d:\d\d ч\./, "…");
  };
  const opened = await w.js("performance.timeOrigin");
  assert.equal(await line(opened - 1000), "↺ Разговор отпреди затварянето, запазен на … Сега тук нищо не работи.");
  // It was in a terminal meanwhile, and the window stayed.
  assert.equal(await line(opened + 1000), "↺ Разговор отпреди, запазен на … Сега тук нищо не работи.");
  await read();
});

test("a text of another computer says so, and what the first press does", async () => {
  const kept = (rests) => ({ ...alive, server: { stage: "ended", code: null, asked: true, lastWords: "" }, rests, earlier: { at: Date.UTC(2026, 11, 28), cut: false, other: null, listed: false, brought: true } });
  const shown = async (rests, knows, more) => {
    await w.tell({ whole: true, top: kept(rests), entries: [[0, answer("Казано там.", true)], [1, { kind: "brought", knows, turns: 0, ...more }]] });
    await w.until(`document.querySelector("[data-is=from]")`);
    return [(await w.text("[data-is=from]")).replace(/\d\d\.\d\d\.\d{4} г\. в \d\d:\d\d ч\./, "…"), await w.text("[data-is=brought]"), await w.text("[data-do=go-on]")];
  };
  assert.deepEqual(await shown("new", false), [
    "↺ Разговор от друг компютър, запазен на … Сега тук нищо не работи. Следващото съобщение започва нов под него.",
    "Тук разговорът мина на друг компютър. Папагалът не помни написаното над този ред.",
    "Пусни",
  ]);
  assert.deepEqual(await shown("returns", true), [
    "↺ Разговор от друг компютър, запазен на … Сега тук нищо не работи. Папагалът продължава със своя.",
    "Тук разговорът мина на друг компютър. Папагалът помни само своята част от написаното над този ред.",
    "Продължи",
  ]);
  assert.deepEqual(await shown("returns", true, { whole: true }), [
    "↺ Разговор от друг компютър, запазен на … Сега тук нищо не работи. Папагалът продължава същия разговор: записът му дойде с файла.",
    "Тук разговорът мина на друг компютър. Папагалът помни и написаното над този ред: записът му дойде с файла.",
    "Продължи",
  ]);
  await read();
});

test("without its program what was kept is shown, and one line says why nothing can be sent", async () => {
  const kept = { server: { stage: "ended", code: null, asked: true, lastWords: "" }, rests: "returns", earlier: { at: Date.UTC(2026, 11, 28), cut: false, other: null, listed: false } };
  await w.tell({ whole: true, top: { ...alive, ...kept, missing: true }, entries: [[0, answer("Казах ли ти?", true)]] });
  await w.until(`document.querySelector("[data-is=missing]")`);
  assert.equal(await w.text("[data-is=missing]"), "! Папагалът не е намерен на този компютър. Докато го няма, нищо не може да се изпрати.");
  assert.match(await w.text(".answer"), /Казах ли ти\?/);
  // A new conversation would take the place of the one that is read.
  assert.equal(await w.js(`!!document.querySelector("[data-do=fresh-now]")`), false);
  await w.click(".write textarea");
  await w.insert("Чакай ме");
  await w.enter();
  assert.deepEqual([await w.asked("say"), await w.js(`document.querySelector(".write textarea").value`)], [[], "Чакай ме"]);
  await read();
  await w.tell({ top: { ...alive, ...kept, missing: false } });
  await w.until(`!document.querySelector("[data-is=missing]")`);
  assert.equal(await w.js(`!!document.querySelector("[data-do=fresh-now]")`), true);
  await w.js(`(()=>{const t=document.querySelector(".write textarea");t.value="";t.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await w.tell({ whole: true, top: { ...alive, rests: "new" } });
});

test("a text in parts grows, and the whole message takes its place", async () => {
  await w.tell({ top: alive });
  await w.click(".write textarea");
  await w.insert("Кажи нещо");
  await w.enter();
  assert.deepEqual(await w.asked("say"), [["Кажи нещо", [], [], []]]);
  await w.tell({ top: { ...alive, turn: "works" }, entries: [[0, { kind: "person", text: "Кажи нещо", sent: { how: "yes" }, pictures: [], skills: [], files: [], middle: false }], [1, answer("Ето **ка")]] });
  await w.tell({ added: [[1, "кво** ми"]] });
  await w.tell({ added: [[1, "сля"]] });
  // The last part is drawn a moment after the one before it.
  await w.until(`document.querySelector(".answer")?.innerText.includes("Ето какво мисля")`);
  assert.equal(await w.text(".answer strong"), "какво");
  assert.equal(await w.js(`document.querySelector(".answer").dataset.over`), "false");
  await read();
  await w.tell({ entries: [[1, answer("Ето какво мисля.\n\n- едно\n- две", true)]] });
  await w.until(`document.querySelector(".answer").dataset.over === "true"`);
  assert.equal(await w.js(`document.querySelectorAll(".answer li").length`), 2);
  assert.match(await w.text(".answer [data-is=by]"), /ара/);
});

test("a tool and its result stand in one place, and a kind of the program is drawn by its panel", async () => {
  await w.tell({ entries: [[2, { kind: "command", command: "dir", folder: "", status: "inProgress", code: null }]] });
  await w.tell({ entries: [[2, { kind: "command", command: "dir", folder: "", status: "completed", code: 0 }], [3, { kind: "song", notes: "ла ла" }]] });
  assert.equal(await w.text("[data-is=song]"), "♪ ла ла");
  await read();
});

test("a request waits for a person and is answered once", async () => {
  await w.tell({ entries: [[4, command(1)]] });
  await w.until(`document.querySelector('[data-request="1"]')`);
  await read();
  // What comes meanwhile, the time and the keys of the line answer nothing.
  await w.tell({ entries: [[5, answer("Чакам.")]] });
  await w.js(`document.querySelector(".write textarea").focus()`);
  await w.enter();
  await w.sleep(1500);
  assert.deepEqual([await w.asked("decide"), await w.asked("reply")], [[], []]);
  await w.click("[data-do=decline]");
  assert.deepEqual(await w.asked("decide"), [[1, "decline"]]);
  // It is gone only when the program has heard it.
  assert.equal(await w.js(`!!document.querySelector('[data-request="1"]')`), true);
  await w.tell({ entries: [[4, command(1, "declined")]] });
  await w.until(`!document.querySelector("[data-request]")`);
  assert.equal((await w.asked("decide")).length, 1);
});

test("a press that comes with the request decides nothing", async () => {
  await w.tell({ entries: [[6, command(2)]] });
  await w.until(`document.querySelector('[data-request="2"]')`);
  assert.equal(await w.js(`(document.querySelector("[data-do=accept]").click(), document.querySelector("[data-do=accept]").disabled)`), true);
  assert.equal((await w.asked("decide")).length, 1);
  // Withdrawn by the program: nobody has answered it.
  await w.tell({ entries: [[6, command(2, "gone")]] });
  await w.until(`!document.querySelector("[data-request]")`);
  assert.equal((await w.asked("decide")).length, 1);
  await read();
});

test("a question goes back with the choice of the person", async () => {
  const parts = [{ id: "цвят", header: "Цвят", text: "Кой цвят?", choices: [["зелен", "като лист"], ["жълт", "като пясък"]], other: true, secret: false, answer: null }];
  await w.tell({ entries: [[7, { kind: "question", number: 3, blocking: true, parts, state: "waiting" }]] });
  await w.until(`document.querySelector('[data-question="3"]')`);
  assert.equal(await w.js(`document.querySelector("[data-do=reply]").disabled`), true);
  await read();
  await w.click('[data-question="3"] input[value="жълт"]');
  await w.until(`!document.querySelector("[data-do=reply]").disabled`);
  await w.click("[data-do=reply]");
  assert.deepEqual(await w.asked("reply"), [[3, { цвят: "жълт" }]]);
  await w.tell({ entries: [[7, { kind: "question", number: 3, blocking: true, parts, state: "answered" }]] });
});

test("a link asks first, and only one of the web opens", async () => {
  await w.tell({ entries: [[8, answer("[страница](https://example.com/а) и [друго](file:///C:/x)", true)]] });
  await w.until(`document.querySelectorAll(".answer [data-link]").length === 2`);
  const link = (n) => w.js(`(()=>{const e=document.querySelectorAll(".answer [data-link]")[${n}];e.click();return e.textContent})()`);
  assert.equal(await link(1), "друго");
  await w.until(`document.querySelector("[data-link-asks=refused]")`);
  await read();
  await w.click("[data-do=link-no]");
  assert.equal(await link(0), "страница");
  await w.until(`document.querySelector("[data-link-asks=open]")`);
  const opened = () => w.js(`parrot.asked.filter(([name]) => name === "openLink").map(([, address]) => address)`);
  assert.deepEqual(await opened(), []);
  await read();
  await w.click("[data-do=link-yes]");
  assert.deepEqual(await opened(), ["https://example.com/%D0%B0"]);
});

test("what is refused is said in the words of the maker, and the text comes back", async () => {
  await w.tell({ top: alive });
  await w.js(`parrot.refuse("Папагалът спи.")`);
  await w.click(".write textarea");
  await w.insert("Ела");
  await w.enter();
  await w.until(`document.querySelector(".write textarea").value === "Ела"`);
  assert.match(await w.text(".panel [role=alert]"), /Папагалът спи\./);
  await w.js(`parrot.refuse("")`);
  assert.equal((await w.asked("say")).length, 2);
});

test("an error and the end are said, and nothing is sent again", async () => {
  await w.tell({ entries: [[9, { kind: "trouble", why: "Папагалът не чува.", goesOn: false }], [10, command(4)]] });
  await w.until(`document.querySelector('[data-request="4"]')`);
  await w.tell({
    top: { ...alive, server: { stage: "ended", code: 1, asked: false, lastWords: "" } },
    entries: [[10, command(4, "gone")], [11, { kind: "turnEnded", how: "lost", why: "" }]],
  });
  await w.until(`document.querySelector(".panel").dataset.stage === "ended"`);
  assert.equal(await w.js(`!!document.querySelector("[data-request]")`), false);
  assert.match(await w.text(".list"), /Папагалът не чува\./);
  await read();
  assert.deepEqual([(await w.asked("say")).length, (await w.asked("decide")).length, (await w.asked("start")).length], [2, 1, 1]);
});

test("pictures that are given at once stand in the order in which they were given", async () => {
  const six = ["бавна.png", "две.png", "три.png", "четири.png", "пет.png", "шест.png"];
  const told = [...Array(5).fill("put"), "Най-много 5 картини с едно съобщение. Една картина не е добавена."];
  // First where no panel is on the page, then where one is.
  for (const place of ["друга клетка", "клетка"]) {
    const [said, waits] = await w.js(`parrot.give("${place}", ${JSON.stringify(six)}).then((said) => [said, parrot.waits("${place}")])`);
    assert.deepEqual([place, said, waits], [place, told, six.slice(0, 5)]);
  }
});

test("before the first message the text of another computer can be given, and only by a tick", async () => {
  const [tick, why] = ["[data-do=above]", "[data-is=above] p"];
  const there = () => w.js(`!!document.querySelector("${tick}")`);
  const tell = (above, knows = false, given) =>
    w.tell({ whole: true, top: { ...alive, above }, entries: [[0, answer("Казано там.", true)], [1, { kind: "brought", knows, turns: 0, ...(given && { given }) }]] });
  await tell(null);
  await w.until(`document.querySelector("[data-is=brought]")`);
  assert.equal(await there(), false);
  await tell({ goes: 3, of: 3 });
  await w.until(`document.querySelector("${tick}")`);
  assert.deepEqual([await w.text("[data-is=above] label"), await w.text(why), await w.js(`document.querySelector("${tick}").checked`)], [
    "Дай на Папагалът и текста отгоре", "Ще го прочете с първото ти съобщение. Влиза в лимита.", false,
  ]);
  /** The words, and how much was told with them: the tests above left pictures here. */
  const last = async () => {
    const told = (await w.asked("say")).at(-1);
    return [told[0], told.slice(4)];
  };
  await w.click(".write textarea");
  // Something of the tests above can stand there.
  await w.js(`document.querySelector(".write textarea").select()`);
  await w.insert("Без него");
  await w.enter();
  assert.deepEqual(await last(), ["Без него", []]);
  await w.click(tick);
  await w.click(".write textarea");
  await w.insert("С него");
  await w.enter();
  assert.deepEqual(await last(), ["С него", [true]]);
  // While the program works there is nothing to tick.
  await w.tell({ top: { ...alive, turn: "works", above: { goes: 3, of: 3 } }, entries: [] });
  await w.until(`!document.querySelector("${tick}")`);
  await tell({ goes: 2, of: 1200 });
  await w.until(`document.querySelector("${tick}")`);
  assert.match(await w.text(why), /^Влизат последните 2 от 1\s?200 съобщения\./);
  await tell({ goes: 1, of: 2 });
  await w.until(`document.querySelector("${why}")?.innerText.startsWith("Влиза само последното от 2")`);
  await tell(null, false, true);
  await w.until(`!document.querySelector("${tick}")`);
  assert.equal(await w.text("[data-is=brought]"), "Тук разговорът мина на друг компютър. Папагалът получи текста над този ред, но не и файловете и резултатите, които е чел там.");
  await read();
});

test("a tool of a server is shown with what it gets, and a question that wants words has no yes", async () => {
  const of = { name: "склад", tool: "order", title: "Поръчка", words: "Поръчва стока.", given: { стока: "чай\u202e" }, page: null, yes: true };
  const card = async (number, what, server) => {
    await w.tell({ whole: true, top: { ...alive, turn: "works" }, entries: [[0, { ...command(number), what, reason: null, command: null, server }]] });
    await w.until(`document.querySelector("[data-request='${number}'] [data-do=decline]:not([disabled])")`);
    return { text: await w.text(`[data-request='${number}']`), yes: await w.js(`!!document.querySelector("[data-request='${number}'] [data-do=accept]")`), raw: await w.js(`document.querySelector("[data-request='${number}'] .raw").open`) };
  };
  const tool = await card(71, "tool", of);
  for (const part of ["иска да използва инструмент на MCP сървър", "склад", "order (Поръчка)", "по думите на сървъра: Поръчва стока.", "чай⟨U+202E⟩"]) assert.ok(tool.text.includes(part), part);
  assert.deepEqual([tool.yes, tool.raw], [true, false]);
  assert.ok(!tool.text.includes("Въпросът"), tool.text);
  assert.ok(!tool.text.includes("Не е от списъка ти"), tool.text);
  const foreign = await card(75, "tool", { ...of, foreign: true });
  assert.ok(foreign.text.includes("Не е от списъка ти с MCP сървъри. Папагалът го има от други настройки"), foreign.text);
  const dressed = await card(74, "tool", { ...of, question: "Да изтрия ли всичко?" });
  assert.ok(dressed.text.includes("Да изтрия ли всичко?"), dressed.text);
  const words = await card(72, "serverAsks", { ...of, tool: null, title: null, words: "Кой ден?", given: null, yes: false });
  assert.ok(words.text.includes("Кой ден?") && words.text.includes("иска отговор с думи"), words.text);
  // Its fields are to be read.
  assert.deepEqual([words.yes, words.raw], [false, true]);
  const page = await card(73, "serverAsks", { ...of, tool: null, title: null, words: "Влез.", given: null, page: "https://example.com/", yes: false });
  assert.ok(page.text.includes("https://example.com/") && page.text.includes("не се отваря оттук"), page.text);
  assert.equal(page.yes, false);
  await w.click("[data-request='73'] [data-do=decline]");
  assert.deepEqual((await w.asked("decide")).at(-1), [73, "decline"]);
  await read();
});

test("no word on the page is of another program, and nothing has failed in it", () => {
  assert.match(words, /Папагалът/);
  assert.doesNotMatch(words, /codex/i);
  assert.deepEqual(w.problems, []);
});
