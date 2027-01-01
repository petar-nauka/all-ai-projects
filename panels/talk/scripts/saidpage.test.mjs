// The search in what was said, on the page: the rows come in parts, it is called off, and a place
// is read at its passage. With the made-up program, in an Edge without a window.
import assert from "node:assert/strict";
import { after, before, beforeEach, test } from "node:test";
import { open } from "./page.mjs";

let w;
before(async () => (w = await open({ said: true })));
after(() => w?.close());

const FIELD = ".search input";
const one = (more = {}) => ({ place: "п-1", id: "р-1", at: 1_798_000_000_000, words: "Изпей ми нещо", entry: 1, person: false, parts: [["под старата ", false], ["Круша", true], [" цъфти", false]], before: true, after: false, ...more });
const part = (places, more = {}) => ({ places, unread: [], searched: places.length, end: null, ...more });
const give = (part) => w.js(`parrot.part(${JSON.stringify(part)})`);
const names = (from = 0) => w.js(`parrot.asked.slice(${from}).map((one) => one[0]).filter((one) => one !== "open")`);
const says = () => w.text("[data-is=said-says]");
const rows = () => w.js(`[...document.querySelectorAll("[data-said]")].map((one) => one.innerText.replace(/\\s+/g, " ").trim())`);
const waits = () => w.until(`parrot.asked.at(-1)?.[0] === "moreSaid"`);
/** The words that are drawn as marked, those of the passage apart. */
const marked = (name) => w.js(`[...(CSS.highlights.get(${JSON.stringify(name)}) ?? [])].map(String)`);
let round = 0;
/** Types these words, and waits until the page asks for the first part. */
async function look(words) {
  const from = await w.js("parrot.asked.length");
  await w.js(`(()=>{const f=document.querySelector("${FIELD}");f.focus();f.value=${JSON.stringify(words)};f.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await w.until(`parrot.asked.slice(${from}).some(([name]) => name === "moreSaid")`);
}
beforeEach(async () => {
  // Whatever the test before it left: the reading is closed, and the search is over.
  await w.js(`document.querySelector("[data-do=said-back]")?.click()`);
  await w.until(`!document.querySelector("[data-is=said-reading]")`);
  await w.js(`parrot.refuse("")`);
  round++;
});

test("one letter is not looked for, and what is typed quickly is one search", async () => {
  assert.match(await says(), /^Напиши дума, която помниш/);
  await w.js(`document.querySelector("${FIELD}").focus()`);
  for (const letter of "круша") await w.insert(letter);
  await waits();
  assert.deepEqual(await w.asked("findSaid"), [["круша"]]);
  assert.equal(await says(), "Търси се…");
  await give(part([], { searched: 0, end: "all" }));
  await w.until(`!document.querySelector("[data-do=said-stop]")`);
  assert.equal(await says(), "Още няма запазен разговор, в който да се търси.");
});

test("rows come while the rest is read, and each says where it is from", async () => {
  await look("круша дърво");
  await give(part([one()]));
  await w.until(`document.querySelectorAll("[data-said]").length === 1`);
  assert.equal(await says(), "Търси се…");
  await give(part([one({ place: "п-2", id: "р-2", person: true, before: false, after: true, words: "Дървото" })], { searched: 5, end: "all" }));
  await w.until(`document.querySelectorAll("[data-said]").length === 2`);
  assert.equal(await says(), "Намерени места: 2, разговори с тях: 2 от 5.");
  const [first, second] = await rows();
  assert.match(first, /^… под старата Круша цъфти Папагалът отговори · „Песента“ · \S/);
  assert.match(second, /^под старата Круша цъфти … ● стои тук сега · ти писа · „Дървото“ · \S/);
  assert.deepEqual(await w.js(`[...document.querySelectorAll("mark")].map((one) => one.textContent)`), ["Круша", "Круша"]);
  const heard = await w.heard();
  assert.ok(heard.some((one) => one.role === "status"));
  assert.ok(heard.some((one) => one.role === "button" && /под старата Круша цъфти.*Папагалът отговори.*Песента/.test(one.name)));
});

test("Escape and the button call it off, and what was found stays", async () => {
  for (const stop of [() => w.key("Escape", { number: 27 }), () => w.click("[data-do=said-stop]")]) {
    await look(`круша ${round++}`);
    await give(part([one()]));
    await w.until(`document.querySelectorAll("[data-said]").length === 1 && document.querySelector("[data-do=said-stop]")`);
    const from = await w.js("parrot.asked.length");
    await stop();
    await w.until(`!document.querySelector("[data-do=said-stop]")`);
    assert.equal(await says(), "Търсенето е спряно. Намерени дотогава: 1.");
    await w.until(`parrot.asked.length > ${from}`);
    assert.equal((await names(from)).at(-1), "saidOver");
    assert.equal((await names(from)).includes("findSaid"), false);
    await w.click("[data-do=said-again]");
    await waits();
    assert.deepEqual((await names(from)).slice(-2), ["findSaid", "moreSaid"]);
  }
});

test("Enter waits for no pause, and the keyboard goes to the first row when it comes", async () => {
  const from = await w.js("parrot.asked.length");
  const type = (words) => w.js(`(()=>{const f=document.querySelector("${FIELD}");f.focus();f.value=${JSON.stringify(words)};f.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await type("бърза дума");
  await w.enter();
  await waits();
  await w.sleep(400);
  assert.equal((await names(from)).filter((name) => name === "findSaid").length, 1, "the pause begins no second one");
  assert.equal(await w.js("document.activeElement.tagName"), "INPUT");
  await give(part([one()], { end: "all" }));
  await w.until(`document.activeElement.dataset.said`);
  // Who types on is not taken away from the field.
  await type("друга дума");
  await w.enter();
  await type("друга думичка");
  await w.until(`parrot.asked.filter(([name]) => name === "findSaid").at(-1)[2] === "друга думичка" && parrot.asked.at(-1)[0] === "moreSaid"`);
  await give(part([one()], { end: "all" }));
  await w.until(`document.querySelectorAll("[data-said]").length === 1 && !document.querySelector("[data-do=said-stop]")`);
  assert.equal(await w.js("document.activeElement.tagName"), "INPUT");
});

test("a part of an earlier search is not shown under the words of a later one", async () => {
  await look("стара дума");
  await w.js(`void (window.late = parrot.late())`);
  await w.js(`(()=>{const f=document.querySelector("${FIELD}");f.value="нова дума";f.dispatchEvent(new Event("input",{bubbles:true}))})()`);
  await w.until(`parrot.asked.filter(([name]) => name === "findSaid").at(-1)[2] === "нова дума" && parrot.asked.at(-1)[0] === "moreSaid"`);
  // It was called off before the new one was asked for.
  const asked = await names();
  assert.equal(asked[asked.lastIndexOf("findSaid") - 1], "saidOver");
  const from = await w.js("parrot.asked.length");
  await give(part([one({ parts: [["първа ", false], ["нова", true]] })]));
  await w.until(`document.querySelectorAll("[data-said]").length === 1 && parrot.asked.length > ${from}`);
  // The earlier one is answered only now, as on a busy computer.
  await w.js(`void late(${JSON.stringify(part([one({ place: "п-9", parts: [["Стара", true]] })]))})`);
  await give(part([one({ place: "п-2", parts: [["втора ", false], ["нова", true]] })], { end: "all" }));
  await w.until(`!document.querySelector("[data-do=said-stop]")`);
  assert.deepEqual((await rows()).map((row) => /(\S+) нова /.exec(row)?.[1]), ["първа", "втора"]);
});

test("what cannot be read is named by its place, a refusal is in words, and too many are said", async () => {
  await look("пълно");
  await give(part([one()], { unread: ["п-7"], searched: 3, end: "full" }));
  await w.until(`document.querySelector("[data-is=said-unread]")`);
  assert.equal(await w.text("[data-is=said-unread]"), "Един запазен разговор не се чете: п-7. Файлът му е оставен, както е.");
  assert.match(await says(), /^Показани са 1 места от най-новите разговори, а има и още/);
  await look("отказ");
  await w.js(`parrot.noPart("Няма как.")`);
  await w.until(`document.querySelector("[data-is=said-why]")`);
  assert.equal(await w.text("[data-is=said-why]"), "Няма как.");
  assert.deepEqual([await rows(), await says()], [[], ""]);
});

const answer = (text) => ({ kind: "answer", text, finished: true, by: null });
const person = (text) => ({ kind: "person", text, sent: { how: "yes" }, pictures: [], skills: [], files: [], middle: false });
const LONG = [...Array(40)].flatMap((_, n) => [person(`Въпрос ${n}`), answer(`Отговор ${n}. ${"Дълъг ред от думи. ".repeat(60)}`)]);
const entry = 41;
LONG[entry] = answer(`Първо една круша.\n\n${"Още нещо. ".repeat(200)}\n\nПосле **под старата Круша** цъфти \`трева\`.\n\n${"И още. ".repeat(200)}`);
LONG.splice(entry + 1, 0, { kind: "song", notes: "ла-ла" });
async function reads() {
  await w.js(`parrot.copies["п-1"] = ${JSON.stringify({ id: "р-1", at: 1_798_000_000_000, cut: true, entries: LONG })}`);
  // The same words again are no new search.
  await look(`Круша${" ".repeat(++round)}`);
  await give(part([one({ entry: 3, parts: [["Първо ", false], ["друга", false]] }), one({ entry, place: "п-2" }), one({ entry, before: true, parts: [["После **под старата ", false], ["Круша", true], ["** цъфти `тре", false]] })], { end: "all" }));
  await w.until(`document.querySelectorAll("[data-said]").length === 3`);
}
const inSight = (js) => w.js(`(()=>{const l=document.querySelector("[data-is=said-reading] .list").getBoundingClientRect(),r=${js}.getBoundingClientRect();return r.top>=l.top&&r.bottom<=l.bottom})()`);

test("Enter opens the conversation at the passage, marks it, and nothing else is asked", async () => {
  await reads();
  const from = await w.js("parrot.asked.length");
  await w.js(`[...document.querySelectorAll("[data-said]")].at(-1).focus()`);
  await w.enter();
  await w.until(`document.querySelector("[data-is=said-here]")`);
  assert.deepEqual(await names(from), ["readSaid"]);
  assert.deepEqual(await marked("desk-said-here"), ["Круша"]);
  assert.deepEqual(await marked("desk-said"), ["круша"]);
  const PASSAGE = `[...CSS.highlights.get("desk-said-here")][0]`;
  await w.until(`${PASSAGE}.startContainer.parentElement.closest("strong")`);
  assert.equal(await inSight(PASSAGE), true);
  assert.equal(await w.js(`document.activeElement.dataset.is`), "said-here");
  assert.equal(await w.js(`document.querySelector("${FIELD}").dataset.reading`), "true");
  assert.match(await w.text("[data-is=said-reading]"), /„Песента“ Запазено копие от .*само за четене/);
  assert.equal(await w.text("[data-is=song]"), "♪ ла-ла");
  assert.equal(await w.text("[data-do=other]"), "Друго за р-1");
  assert.ok((await w.heard()).some((one) => one.name === "Намереното място: Папагалът отговори"));
});

test("only a part is drawn at first, and what is in sight stays when more comes", async () => {
  await reads();
  await w.js(`[...document.querySelectorAll("[data-said]")].at(-1).click()`);
  await w.until(`document.querySelector("[data-is=said-here]")`);
  const has = (n) => w.js(`document.querySelector("[data-is=said-reading]").innerText.includes("Отговор ${n}.")`);
  assert.deepEqual([await has(0), await has(19), await has(39)], [false, true, false]);
  const top = () => w.js(`Math.round(document.querySelector("[data-is=said-here]").getBoundingClientRect().top)`);
  const was = await top();
  await w.js(`document.querySelector("[data-is=said-reading] .list").dispatchEvent(new WheelEvent("wheel"))`);
  await w.js(`document.querySelector("[data-do=said-older]").click()`);
  assert.ok(Math.abs((await top()) - was) <= 2);
  for (let i = 0; i < 9 && (await w.js(`!!document.querySelector("[data-do=said-older]")`)); i++) await w.js(`document.querySelector("[data-do=said-older]").click()`);
  for (let i = 0; i < 9 && (await w.js(`!!document.querySelector("[data-do=said-newer]")`)); i++) await w.js(`document.querySelector("[data-do=said-newer]").click()`);
  await w.until(`document.querySelector("[data-is=said-reading]").innerText.includes("Отговор 39.")`);
  assert.equal(await has(0), true);
  assert.match(await w.text("[data-is=said-reading]"), /Най-старата част на този разговор не е запазена/);
});

test("back goes to the row, and nothing stays marked", async () => {
  await reads();
  await w.js(`[...document.querySelectorAll("[data-said]")].at(-1).click()`);
  await w.until(`document.querySelector("[data-is=said-here]")`);
  await w.key("Escape", { number: 27 });
  await w.until(`!document.querySelector("[data-is=said-reading]")`);
  await w.until(`document.activeElement === [...document.querySelectorAll("[data-said]")].at(-1)`);
  assert.deepEqual([...(await marked("desk-said")), ...(await marked("desk-said-here"))], []);
});

test("a conversation that cannot be read is refused in words, and the list stays", async () => {
  await reads();
  await w.js(`parrot.refuse("Този разговор вече го няма сред запазените.")`);
  await w.js(`document.querySelector("[data-said]").click()`);
  await w.until(`document.querySelector("[data-is=said-refused]")`);
  assert.equal(await w.text("[data-is=said-refused]"), "Този разговор вече го няма сред запазените.");
  assert.equal((await rows()).length, 3);
});

test("when it leaves the page the search is called off", async () => {
  await look("последно");
  const from = await w.js("parrot.asked.length");
  await w.js("parrot.hide()");
  await w.until(`parrot.asked.length > ${from}`);
  assert.deepEqual(await names(from), ["saidOver"]);
  assert.deepEqual(w.problems, []);
});
