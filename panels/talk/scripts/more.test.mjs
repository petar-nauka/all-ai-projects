// What a caller asks for by itself: the work of a turn in one line, the message that waits for the
// end of the turn, a passage of an answer as a quotation, a list at `/`, a sentence about the files
// that are named, and a name for who speaks. With the made-up program, in an Edge without a window.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { open } from "./page.mjs";
import { NAME } from "../../../words/both.ts";

const alive = { server: { stage: "alive" }, turn: null, rests: null, earlier: null, unread: null, unkept: null };
const works = { ...alive, turn: "works" };
const person = (text, middle = false) => ({ kind: "person", text, sent: { how: "yes" }, pictures: [], skills: [], files: [], middle });
const answer = (text) => ({ kind: "answer", text, finished: true, by: null });
const ran = (command, code = 0) => ({ kind: "command", command, folder: "", status: code ? "failed" : "completed", code });
const queued = (more = {}) => ({ text: "После виж това", skills: [], files: [], pictures: [], lost: false, goes: false, held: null, ...more });
const all = (entries) => entries.map((one, at) => [at, one]);

let w;
before(async () => (w = await open({ more: true })));
after(() => w?.close());

const LINE = ".write textarea";
const typed = () => w.js(`document.querySelector("${LINE}").value`);
const count = (selector) => w.js(`document.querySelectorAll(${JSON.stringify(selector)}).length`);
/** The commands on the page. */
const seen = () => w.js(`["едно","две","три"].filter((one) => document.querySelector(".list").innerText.includes("команда " + one))`);
/** Empties the line and says how the conversation stands now. */
async function stands(top, entries = []) {
  await w.js(`(()=>{const t=document.querySelector("${LINE}");t.value="";t.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await w.tell({ whole: true, top, entries: all(entries) });
}

const TURN = [person("Направи го"), ran("команда едно"), answer("Още малко"), ran("команда две"), ran("команда три"), answer("Готово е")];

test("a turn is open while it goes on, and one line with its time when it has ended well", async () => {
  await stands(works, TURN);
  assert.deepEqual([await count("[data-do=work]"), await seen()], [0, ["едно", "две", "три"]]);
  await w.tell({ top: alive, entries: [[6, { kind: "worked", turn: "т1", ms: 134_000 }]] });
  await w.until(`document.querySelector("[data-do=work]")`);
  assert.equal(await w.text("[data-do=work] span:last-child"), "Работа: 2 мин 14 с, 3 стъпки");
  assert.deepEqual(await seen(), []);
  // The words of the two are there, and the time itself is not one more thing on the page.
  assert.match(await w.text(".list"), /Направи го.*Още малко.*Готово е/);
});

test("a press shows the steps in their places, another hides them, also with Enter", async () => {
  await w.click("[data-do=work]");
  await w.until(`document.querySelector("[data-do=work]").ariaExpanded === "true"`);
  assert.match(await w.text(".list"), /Направи го.*Работа.*едно.*Още малко.*две.*три.*Готово е/);
  await w.enter();
  await w.until(`document.querySelector("[data-do=work]").ariaExpanded === "false"`);
  assert.deepEqual(await seen(), []);
  const line = (await w.heard()).find((one) => one.role === "button" && one.name.startsWith("Работа"));
  assert.deepEqual([line.name, line.expanded], ["Работа: 2 мин 14 с, 3 стъпки", false]);
});

test("a turn whose time nobody kept says no time", async () => {
  await stands(alive, [...TURN, person("Още")]);
  await w.until(`document.querySelector("[data-do=work]")`);
  assert.equal(await w.text("[data-do=work] span:last-child"), "Работа: 3 стъпки");
});

test("what failed, what was refused and what waits stands outside the line", async () => {
  const asks = (number, state) => ({ kind: "request", number, what: "command", reason: null, command: `молба ${state}`, folder: null, root: null, network: null, permissions: null, changes: [], elsewhere: false, raw: {}, state });
  await stands({ ...alive }, [person("Направи го"), ran("команда едно"), ran("команда две", 1), asks(1, "declined"), asks(2, "waiting"), { kind: "trouble", why: "Нещо се счупи", goesOn: true }, answer("Край"), { kind: "worked", turn: "т", ms: 5_000 }]);
  await w.until(`document.querySelector("[data-do=work]")`);
  assert.deepEqual(await seen(), ["две"]);
  assert.match(await w.text(".list"), /молба declined/);
  assert.match(await w.text(".list"), /Нещо се счупи/);
  assert.equal(await count('[data-request="2"]'), 1);
  // A turn that failed is not folded at all.
  await stands(alive, [person("Направи го"), ran("команда едно"), { kind: "turnEnded", how: "failed", why: "Счупи се" }]);
  await w.until(`document.querySelector(".list").innerText.includes("Счупи се")`);
  assert.deepEqual([await count("[data-do=work]"), await seen()], [0, ["едно"]]);
});

test("while it works a message goes now or waits on the queue, and there is place for one", async () => {
  await stands(works, [person("Направи го")]);
  await w.until(`document.querySelector("[data-do=queue]")`);
  assert.deepEqual([await w.text("[data-do=add]"), await w.text("[data-do=queue]")], ["Добави сега", "На опашка"]);
  assert.equal(await w.js(`document.querySelector("[data-do=queue]").disabled`), true);
  await w.click(LINE);
  await w.insert("После виж това");
  await w.key("Enter", { ctrl: true, number: 13 });
  await w.until(`parrot.asked.some(([name]) => name === "queue")`);
  assert.deepEqual(await w.asked("queue"), [[{ text: "После виж това", skills: [], files: [] }, []]]);
  assert.deepEqual([await w.asked("add"), await w.asked("say"), await typed()], [[], [], ""]);
  await w.tell({ top: { ...works, queued: queued() } });
  await w.until(`document.querySelector("[data-is=queue] li")`);
  assert.equal(await count("[data-do=queue]"), 0);
  const heard = await w.heard();
  assert.ok(heard.some((one) => one.role === "status" || /На опашка: 1 съобщение\./.test(one.name)), "the queue is not heard");
  assert.match(await w.text("[data-is=queue] [role=status]"), /^На опашка: 1 съобщение\. Тръгва само, когато ходът свърши добре\.$/);
  for (const name of ["Изпрати сега", "Промени", "Махни"]) assert.ok(heard.some((one) => one.role === "button" && one.name === name), name);
});

test("the page itself never sends what waits: not at the end of the turn, not after a return", async () => {
  const sent = async () => [(await w.asked("say")).length, (await w.asked("add")).length, (await w.asked("queue")).length, (await w.asked("unqueue")).length];
  const was = await sent();
  // The turn is over and the bridge has not said yet what becomes of it.
  await w.tell({ top: { ...alive, queued: queued() } });
  await w.until(`document.querySelector("[data-do=say]")`);
  assert.deepEqual(await sent(), was);
  await w.tell({ top: { ...alive, queued: queued({ goes: true }) } });
  await w.until(`document.querySelector("[data-is=queue]").innerText.includes("Изпраща се…")`);
  assert.equal(await w.js(`[...document.querySelectorAll("[data-is=queue] button")].every((one) => one.disabled)`), true);
  for (const [is, words] of [
    ["stopped", "ходът беше спрян"], ["failed", "ходът завърши с грешка"], ["lost", "Папагалът спря по средата на хода"],
    ["asks", "нещо в него още чака теб"], ["closed", `${NAME} беше затворен`], ["left", "друг разговор"],
  ]) {
    await w.tell({ whole: true, top: { ...alive, queued: queued({ held: { is } }) } });
    await w.until(`document.querySelector("[data-is=queue]").innerText.includes(${JSON.stringify(words)})`);
    assert.match(await w.text("[data-is=queue] [role=status]"), /Не е изпратено: .*Чака теб\.$/);
  }
  assert.deepEqual(await sent(), was);
});

test("what waits is taken back into the line, before what is typed there", async () => {
  await w.tell({ top: { ...works, queued: queued() } });
  await w.click(LINE);
  await w.insert("и още");
  await w.click("[data-do=queue-change]");
  await w.until(`document.querySelector("${LINE}").value !== "и още"`);
  assert.equal(await typed(), "После виж това\nи още");
  assert.equal((await w.asked("unqueue")).length, 1);
  assert.deepEqual([await w.asked("add"), await w.asked("say")], [[], []]);
});

/** Puts what is typed on the queue, and the parrot says how it stands. */
async function waits(text, top = works, more = {}) {
  await stands(works);
  await w.click(LINE);
  await w.insert(text);
  await w.click("[data-do=queue]");
  await w.until(`document.querySelector("${LINE}").value === ""`);
  await w.tell({ top: { ...top, queued: queued({ text, ...more }) } });
  await w.until(`document.querySelector("[data-is=queue] li")`);
}

test("a press sends it now: into the turn that goes on, or as a new one", async () => {
  await waits("Сега едно");
  await w.click("[data-do=queue-now]");
  await w.until(`parrot.asked.some(([name]) => name === "add")`);
  assert.deepEqual(await w.asked("add"), [["Сега едно", [], [], []]]);
  await waits("Сега две", alive, { held: { is: "stopped" } });
  await w.click("[data-do=queue-now]");
  await w.until(`parrot.asked.some(([name]) => name === "say")`);
  assert.deepEqual(await w.asked("say"), [["Сега две", [], [], []]]);
});

const lines = (from) => w.js(`parrot.lines.slice(${from})`);
const told = () => w.js("parrot.lines.length");
/** So long that the page would have given its line by itself. */
const LATER = 1_300;
const pause = (ms) => new Promise((r) => setTimeout(r, ms));
/** What a key has changed is on the page: what is not there now does not come by itself. */
const drawn = (page = w) => page.js("new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(() => r())))");

test("the line is empty on the disk only after the queue has the message", async () => {
  await stands(works);
  await w.click(LINE);
  await w.insert("Да не се загуби");
  await w.until(`parrot.lines.at(-1)?.[0] === "Да не се загуби"`);
  await w.js(`parrot.slow("queue")`);
  const was = await told();
  await w.click("[data-do=queue]");
  await w.until(`document.querySelector("${LINE}").value === ""`);
  await pause(LATER);
  assert.deepEqual((await lines(was)).filter(([text]) => !text), []);
  await w.js(`parrot.answer("queue")`);
  await w.until(`parrot.lines.length > ${was} && parrot.lines.at(-1)[0] === ""`);

  // What is not taken is in the line, and was never off the disk.
  await w.insert("Върни се");
  await w.until(`parrot.lines.at(-1)[0] === "Върни се"`);
  await w.js(`parrot.refuse("Ходът току-що свърши.")`);
  const then = await told();
  await w.click("[data-do=queue]");
  await w.until(`document.querySelector("[data-is=why-not-added]")`);
  await w.js(`parrot.refuse("")`);
  await pause(LATER);
  assert.deepEqual((await lines(then)).filter(([text]) => !text), []);
  assert.equal(await typed(), "Върни се");
});

test("the bridge hears where a message from the queue stands when it is there", async () => {
  // In the line: together with it, and at once.
  await waits("Първо");
  await w.insert("и още");
  let was = await told();
  await w.click("[data-do=queue-change]");
  await w.until(`parrot.lines.slice(${was}).some(([, moved]) => moved)`, 700);
  assert.deepEqual((await lines(was)).find(([, moved]) => moved), ["Първо\nи още", true]);
  // Nowhere, and the line is as it was.
  await waits("Второ");
  was = await told();
  await w.click("[data-do=queue-off]");
  await w.until(`parrot.lines.length > ${was}`, 700);
  assert.deepEqual(await lines(was), [["", true]]);
  // In the conversation: not before the program has taken it.
  await waits("Трето");
  was = await told();
  await w.js(`parrot.slow("add")`);
  await w.click("[data-do=queue-now]");
  await w.until(`parrot.asked.at(-1)[0] === "add"`);
  await pause(LATER);
  assert.deepEqual(await lines(was), []);
  await w.js(`parrot.answer("add")`);
  await w.until(`parrot.lines.length > ${was}`, 700);
  assert.deepEqual(await lines(was), [["", true]]);
});

test("a slow disk gets the lines one after another, so the last one stays", async () => {
  await waits("Четвърто");
  await w.js(`parrot.slow("typed")`);
  const was = await told();
  await w.insert("бавно");
  await w.until(`parrot.lines.length > ${was}`);
  await w.click("[data-do=queue-change]");
  await w.until(`document.querySelector("${LINE}").value === "Четвърто\\nбавно"`);
  await pause(LATER);
  assert.deepEqual(await lines(was), [["бавно", false]]);
  await w.js(`parrot.answer("typed")`);
  await w.until(`parrot.lines.length > ${was + 1}`);
  assert.deepEqual((await lines(was)).at(-1), ["Четвърто\nбавно", true]);
});

test("after a press on Изпрати сега nothing else gets ahead of that message", async () => {
  await waits("От опашката", alive, { held: { is: "stopped" } });
  const [says, adds] = [(await w.asked("say")).length, (await w.asked("add")).length];
  await w.js(`parrot.slow("unqueue")`);
  await w.click("[data-do=queue-now]");
  await w.tell({ top: works });
  await w.click(LINE);
  await w.insert("Бързо след него");
  await drawn();
  assert.deepEqual(await w.js(`["add", "queue"].map((name) => document.querySelector("[data-do=" + name + "]").disabled)`), [true, true]);
  await w.tell({ top: alive });
  await w.key("Enter", { number: 13 });
  await pause(200);
  assert.equal((await w.asked("say")).length, says);
  assert.equal(await w.js(`document.querySelector("[data-do=say]").disabled`), true);
  await w.js(`parrot.answer("unqueue")`);
  await w.until(`parrot.asked.filter(([name]) => name === "say").length === ${says + 1}`);
  assert.equal((await w.asked("say")).at(-1)[0], "От опашката");
  // It is in the line, whole, and goes with the next press.
  assert.equal(await typed(), "Бързо след него");
  await w.until(`document.querySelector("[data-do=say]").disabled === false`);
  await w.key("Enter", { number: 13 });
  await w.until(`document.querySelector("${LINE}").value === ""`);
  assert.deepEqual([(await w.asked("say")).at(-1)[0], (await w.asked("add")).length], ["Бързо след него", adds]);
});

test("off the queue it is gone, and nothing is sent", async () => {
  await waits("Не ми трябва");
  const [off, adds, says] = [(await w.asked("unqueue")).length, (await w.asked("add")).length, (await w.asked("say")).length];
  await w.click("[data-do=queue-off]");
  await w.until(`parrot.asked.filter(([name]) => name === "unqueue").length === ${off + 1}`);
  await w.tell({ top: works });
  await w.until(`!document.querySelector("[data-is=queue] li")`);
  assert.deepEqual([await typed(), (await w.asked("add")).length, (await w.asked("say")).length], ["", adds, says]);
});

test("what the bridge does not take comes back into the line", async () => {
  await stands(works);
  await w.click(LINE);
  await w.insert("Върни се");
  await w.js(`parrot.refuse("Ходът току-що свърши.")`);
  await w.click("[data-do=queue]");
  await w.until(`document.querySelector("[data-is=why-not-added]")`);
  assert.deepEqual([await typed(), await w.text("[data-is=why-not-added]")], ["Върни се", "Ходът току-що свърши."]);
  await w.js(`parrot.refuse("")`);
});

/** Selects from these words to those in the answer, as the mouse does it. */
const select = (from, to = from) =>
  w.js(`(()=>{
    const walk = document.createTreeWalker(document.querySelector(".list"), NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    let begun = false;
    for (let n; (n = walk.nextNode()); ) {
      if (!begun && n.data.includes(${JSON.stringify(from)})) range.setStart(n, n.data.indexOf(${JSON.stringify(from)})), (begun = true);
      if (begun && n.data.includes(${JSON.stringify(to)})) { range.setEnd(n, n.data.indexOf(${JSON.stringify(to)}) + ${to.length}); break; }
    }
    getSelection().removeAllRanges();
    getSelection().addRange(range);
    return String(getSelection());
  })()`);

const TEXT = "Първото изречение. Второто е **важно** тук.\n\n- едно\n- две\n\n```js\nlet a = 1;\nlet b = 2;\nlet c = 3;\n```\n\nНакрая.";

test("a passage goes into the line as a quotation at the caret, and nothing is sent", async () => {
  await stands(alive, [person("Кажи"), answer(TEXT)]);
  await w.until(`document.querySelector(".answer strong")`);
  await w.click(LINE);
  await w.insert("Преди. След.");
  await w.js(`document.querySelector("${LINE}").setSelectionRange(7, 7)`);
  // With the mouse, as a person does it.
  const [from, to] = await w.js(`(()=>{
    const p = document.querySelector(".answer p"), range = document.createRange();
    const at = (node, n) => { range.setStart(node, n); range.setEnd(node, n); const b = range.getBoundingClientRect(); return [b.x, b.y + b.height / 2]; };
    return [at(p.firstChild, p.firstChild.data.indexOf("Второто")), at(p.lastChild, p.lastChild.data.length)];
  })()`);
  await w.drag(from, [to[0] + 2, to[1]]);
  await w.until(`document.querySelector("[data-do=quote]")`);
  assert.equal(await w.js("String(getSelection())"), "Второто е важно тук.");
  const button = (await w.heard()).find((one) => one.role === "button" && one.name === "Цитирай");
  assert.equal(button.keyshortcuts, "Control+Shift+Q");
  const was = [(await w.asked("say")).length, (await w.asked("add")).length, (await w.asked("queue")).length];
  await w.click("[data-do=quote]");
  await w.until(`document.querySelector("${LINE}").value.includes(">")`);
  assert.equal(await typed(), "Преди. \n> Второто е важно тук.\n\nСлед.");
  assert.equal(await w.js(`document.activeElement === document.querySelector("${LINE}")`), true);
  assert.deepEqual([(await w.asked("say")).length, (await w.asked("add")).length, (await w.asked("queue")).length], was);
});

test("the key does the same, by its place, and code stays code", async () => {
  await stands(alive, [person("Кажи"), answer(TEXT)]);
  await w.until(`document.querySelector(".answer pre")`);
  await select("let b = 2;");
  await w.until(`document.querySelector("[data-do=quote]")`);
  await w.key("KeyQ", { key: "Я", ctrl: true, shift: true, number: 81 });
  await w.until(`document.querySelector("${LINE}").value.includes("let b")`);
  assert.equal(await typed(), "> ```js\n> let b = 2;\n> ```\n\n");
});

test("whole blocks are quoted as they were written", async () => {
  await stands(alive, [person("Кажи"), answer(TEXT)]);
  await w.until(`document.querySelector(".answer pre")`);
  await select("Първото", "Накрая.");
  await w.until(`document.querySelector("[data-do=quote]")`);
  await w.click("[data-do=quote]");
  await w.until(`document.querySelector("${LINE}").value.includes(">")`);
  assert.equal(await typed(), `${TEXT.split("\n").map((line) => (line ? `> ${line}` : ">")).join("\n")}\n\n`);
});

test("only one answer is quoted: not the words of the person, and not two at once", async () => {
  await stands(alive, [person("Кажи ми"), answer("Ето едното."), answer("Ето другото.")]);
  await w.until(`document.querySelectorAll(".answer").length === 2`);
  await select("Ето едното.");
  await w.until(`document.querySelector("[data-do=quote]")`);
  await select("Кажи ми");
  await w.until(`!document.querySelector("[data-do=quote]")`);
  await select("Ето едното.");
  await w.until(`document.querySelector("[data-do=quote]")`);
  await select("едното", "другото");
  await w.until(`!document.querySelector("[data-do=quote]")`);
  await w.key("KeyQ", { ctrl: true, shift: true, number: 81 });
  assert.equal(await typed(), "");
});

/** What stands in the list at `/`, the chosen one with a star. */
const offered = () => w.js(`[...document.querySelectorAll("[data-slash]")].map((one) => one.dataset.slash + (one.ariaSelected === "true" ? "*" : ""))`);
const listed = async (rows) => {
  await w.until(`document.querySelectorAll("[data-slash]").length === ${rows.length}`);
  assert.deepEqual(await offered(), rows);
};
const nowhere = () => w.until(`!document.querySelector("[data-menu=slash]")`);
const sent = async () => [(await w.asked("say")).length, (await w.asked("add")).length, (await w.asked("queue")).length];
const ENTER = { number: 13 };
const [UP, DOWN, ESC, TAB] = [38, 40, 27, 9].map((number) => ({ number }));

test("the list of the panel opens at a / in an empty line, and a screen reader is told of it", async () => {
  await stands(alive);
  await w.click(LINE);
  await w.insert("/");
  await listed(["песен*", "пауза", "вик"]);
  assert.equal(await w.text("[data-slash=пауза]"), "/пауза [секунди] Мълчи толкова");
  assert.equal(await w.text("[data-slash=вик]"), "/вик силно Вика");
  const heard = await w.heard();
  assert.ok(heard.some((one) => one.role === "listbox" && one.name === "Команди на папагала"), "the list has no name");
  assert.deepEqual(heard.filter((one) => one.role === "option").map((one) => [one.name, one.selected]), [["/песен Изпява я докрай", true], ["/пауза [секунди] Мълчи толкова", false], ["/вик силно Вика", false]]);
  /** The list and the row that the line names, while the keyboard is in the line. */
  const named = () => w.js(`(()=>{
    const line = document.activeElement, of = (name) => document.getElementById(line.getAttribute(name));
    return [line.matches("${LINE}"), of("aria-controls")?.dataset.menu, of("aria-activedescendant")?.dataset.slash];
  })()`);
  assert.deepEqual(await named(), [true, "slash", "песен"]);
  await w.key("ArrowDown", DOWN);
  await listed(["песен", "пауза*", "вик"]);
  assert.deepEqual(await named(), [true, "slash", "пауза"]);
});

test("the arrows go round, more letters leave the choice where it is, and Enter puts it in the line", async () => {
  const was = await sent();
  await w.key("ArrowUp", UP);
  await w.key("ArrowUp", UP);
  await listed(["песен", "пауза", "вик*"]);
  await w.key("ArrowDown", DOWN);
  await w.key("ArrowDown", DOWN);
  await listed(["песен", "пауза*", "вик"]);
  await w.insert("п");
  await listed(["песен", "пауза*"]);
  await w.key("Enter", ENTER);
  await nowhere();
  assert.deepEqual([await typed(), await w.js(`document.activeElement.selectionStart`), await sent()], ["/пауза ", 7, was]);
  // As if it had been typed.
  await w.js(`document.execCommand("undo")`);
  assert.equal(await typed(), "/п");
});

test("Tab and a press of the mouse choose too, and the keyboard stays in the line", async () => {
  await stands(works);
  const was = await sent();
  await w.click(LINE);
  await w.insert("/ви");
  await listed(["вик*"]);
  await w.key("Tab", TAB);
  assert.equal(await typed(), "/вик ");
  await stands(works);
  await w.insert("/");
  await listed(["песен*", "пауза", "вик"]);
  await w.click("[data-slash=вик]");
  assert.deepEqual([await typed(), await w.js(`document.activeElement.matches("${LINE}")`), await sent()], ["/вик ", true, was]);
});

test("Esc closes the list until the next letter, and then Enter sends what is typed", async () => {
  await stands(alive);
  await w.click(LINE);
  await w.insert("/п");
  await listed(["песен*", "пауза"]);
  await w.key("Escape", ESC);
  await nowhere();
  assert.equal(await typed(), "/п");
  await w.insert("е");
  await listed(["песен*"]);
  await w.key("Escape", ESC);
  await nowhere();
  const was = await sent();
  await w.key("Enter", ENTER);
  await w.until(`document.querySelector("${LINE}").value === ""`);
  assert.deepEqual([(await w.asked("say")).at(-1)[0], await sent()], ["/пе", [was[0] + 1, was[1], was[2]]]);
  // The next one opens it again.
  await w.insert("/пе");
  await listed(["песен*"]);
});

test("a name that is written whole is sent with Enter, and so is one that is not in the list", async () => {
  await stands(alive);
  await w.click(LINE);
  await w.insert("/песен");
  await listed(["песен*"]);
  await w.key("Enter", ENTER);
  await w.until(`document.querySelector("${LINE}").value === ""`);
  await w.insert("/танц");
  await w.until(`document.querySelector("[data-menu=slash] p")`);
  assert.equal(await w.text("[data-menu=slash]"), "Папагалът не знае такава команда.");
  await w.key("Enter", ENTER);
  await w.until(`document.querySelector("${LINE}").value === ""`);
  assert.deepEqual((await w.asked("say")).slice(-2).map(([text]) => text), ["/песен", "/танц"]);
});

test("a row that is no longer in the list is not chosen, and nothing of it is left for the next list", async () => {
  await stands(alive);
  await w.click(LINE);
  await w.insert("/");
  await w.key("ArrowUp", UP);
  await listed(["песен", "пауза", "вик*"]);
  // With these letters it goes: the name is written whole, and Enter sends it.
  await w.insert("песен");
  await listed(["песен*"]);
  const was = await sent();
  await w.key("Enter", ENTER);
  await w.until(`document.querySelector("${LINE}").value === ""`);
  assert.deepEqual([(await w.asked("say")).at(-1)[0], await sent()], ["/песен", [was[0] + 1, was[1], was[2]]]);
  // The line is emptied by hand, or is sent after Esc.
  const sends = async () => {
    await w.key("Escape", ESC);
    await w.key("Enter", ENTER);
    await w.until(`document.querySelector("${LINE}").value === ""`);
  };
  for (const away of [() => stands(alive), sends]) {
    await stands(alive);
    await w.insert("/");
    await w.key("ArrowDown", DOWN);
    await listed(["песен", "пауза*", "вик"]);
    await away();
    await w.insert("/");
    await listed(["песен*", "пауза", "вик"]);
  }
});

test("Ctrl+Enter still puts on the queue, Shift+Enter chooses nothing, and Esc closes a list without rows", async () => {
  await stands(works);
  await w.click(LINE);
  await w.insert("/п");
  await listed(["песен*", "пауза"]);
  const was = await sent();
  await w.key("Enter", { ...ENTER, shift: true });
  assert.deepEqual([(await typed()).trim(), await sent()], ["/п", was]);
  await stands(works);
  await w.insert("/п");
  await listed(["песен*", "пауза"]);
  await w.key("Enter", { ...ENTER, ctrl: true });
  await w.until(`document.querySelector("${LINE}").value === ""`);
  assert.deepEqual([(await w.asked("queue")).at(-1)[0].text, await sent()], ["/п", [was[0], was[1], was[2] + 1]]);
  await stands(alive);
  await w.insert("/танц");
  await w.until(`document.querySelector("[data-menu=slash] p")`);
  await w.key("Escape", ESC);
  await nowhere();
  assert.equal(await typed(), "/танц");
});

test("when the panel has no list for these letters, there is none", async () => {
  await stands(alive);
  await w.click(LINE);
  await w.insert("/");
  await listed(["песен*", "пауза", "вик"]);
  await w.insert("!");
  await nowhere();
  assert.equal(await w.js(`document.querySelector("${LINE}").getAttribute("aria-controls")`), null);
});

test("the list is only for a line that begins with a / and has nothing else, and only while one types there", async () => {
  await stands(alive);
  await w.click(LINE);
  for (const text of ["виж /", " /п", "/песен още"]) {
    await stands(alive);
    await w.insert(text);
    await drawn();
    assert.deepEqual([await typed(), await count("[data-menu=slash]")], [text, 0]);
  }
  await stands(alive);
  await w.insert("/");
  await listed(["песен*", "пауза", "вик"]);
  await w.js("document.activeElement.blur()");
  await nowhere();
});

test("the panel says what the program gets of a file, and the common part claims nothing of it", async () => {
  await stands(alive);
  await w.click(LINE);
  await w.insert("виж @но");
  await w.until(`document.querySelector("[data-file]")`);
  await w.key("Enter", ENTER);
  await w.until(`document.querySelector("[data-is=files]")`);
  assert.equal(await w.text("[data-is=files] p"), "Папагалът изяжда този файл.");
  await w.insert("и @нр");
  await w.until(`document.querySelector("[data-file]")`);
  await w.key("Enter", ENTER);
  await w.until(`document.querySelectorAll("[data-is=files] li").length === 2`);
  assert.equal(await w.text("[data-is=files] p"), "Папагалът изяжда тези файлове.");
  await w.js("parrot.silent()");
  await w.until(`!document.querySelector("[data-is=files] p")`);
  assert.equal(await w.text("[data-is=files]"), "C:\\клетка\\ноти.md C:\\клетка\\нрави.md");
});

test("who speaks is heard before the words, by the name that the panel gives, and is not copied", async () => {
  await stands(alive, [person("Кажи"), answer("Ето едното.")]);
  await w.until(`document.querySelector(".answer")`);
  const words = (await w.heard()).filter((one) => one.role === "StaticText").map((one) => one.name);
  assert.deepEqual(["Кажи", "Ето едното."].map((one) => words[words.indexOf(one) - 1]), ["Ти каза:", "Жако каза:"]);
  assert.doesNotMatch(await select("Кажи", "едното."), /каза/);
  // `innerText` does not have it even when it is seen.
  const drawn = await w.js(`[".person", ".answer"].map((one) => { const s = getComputedStyle(document.querySelector(one), "::before"); return [s.position, s.width, s.height, s.clipPath].join(" "); })`);
  assert.deepEqual(drawn, Array(2).fill("absolute 1px 1px inset(50%)"));
});

test("a message that was refused after it had been taken stays in the conversation with its text", async () => {
  const refused = (more) => ({ ...person("махни и копията", true), sent: { how: "refused", why: "Няма го вече.", ...more } });
  await stands(alive, [person("Подреди"), refused({ late: true })]);
  await w.until(`document.querySelector("[data-middle=true]")`);
  assert.equal(await w.text("[data-middle=true]"), "изпратено, докато Папагалът работеше. Текстът е само тук, не е върнат в полето махни и копията Папагалът не го прие: Няма го вече.");
  assert.doesNotMatch(await w.text(".list"), /е върнат в полето\./);
  // At the sending: it is in the line, and is not said twice.
  await stands(alive, [person("Подреди"), refused({})]);
  await w.until(`document.querySelector("[data-is=not-added]")`);
  assert.equal(await w.text("[data-is=not-added]"), "Съобщение по средата на хода не беше добавено. Текстът му е върнат в полето.");
  assert.doesNotMatch(await w.text(".list"), /махни и копията/);
});

test("without them a caller has what it had: nothing is folded, no queue, no quotation, no list at /", async () => {
  const plain = await open();
  try {
    await plain.tell({ whole: true, top: works, entries: all([...TURN, { kind: "worked", turn: "т", ms: 5_000 }, person("Още"), answer("Ето.")]) });
    await plain.until(`document.querySelectorAll(".answer").length === 3`);
    assert.deepEqual(await plain.js(`[document.querySelectorAll("[data-do=work], [data-do=queue], [data-is=queue]").length, document.querySelector("[data-do=add]").innerText, document.querySelector(".list").innerText.includes("команда едно")]`), [0, "Добави към работата", true]);
    await plain.js(`getSelection().selectAllChildren([...document.querySelectorAll(".answer .page")].at(-1))`);
    await plain.key("KeyQ", { ctrl: true, shift: true, number: 81 });
    assert.deepEqual(await plain.js(`[document.querySelectorAll("[data-do=quote]").length, document.querySelector("${LINE}").value]`), [0, ""]);
    await plain.click(LINE);
    await plain.insert("/");
    await drawn(plain);
    assert.deepEqual(await plain.js(`[document.querySelector("${LINE}").value, document.querySelectorAll(".menu").length]`), ["/", 0]);
    // Who speaks is then the program, as the person calls it.
    const words = (await plain.heard()).filter((one) => one.role === "StaticText").map((one) => one.name);
    assert.equal(words[words.indexOf("Ето.") - 1], "Папагалът каза:");
    assert.deepEqual(plain.problems, []);
  } finally {
    await plain.close();
  }
});

test("nothing has failed in the page", () => assert.deepEqual(w.problems, []));
