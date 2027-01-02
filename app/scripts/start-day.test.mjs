// „Започни деня“ without a window: who is in the list, who has a tick, in which order they start, and that nothing
// starts or is sent by itself: node --test scripts/start-day.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, mock, test } from "node:test";
import { bothLanguages, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { cannot, dayOf, isOf, keep, lastDay, readKept } from "../src/lib/start-day/start-day.ts";
import { B } from "../src/lib/start-day/words.ts";

const at = (day, hour) => new Date(2026, 11, day, hour).getTime();
const rec = (session, worked) => ({ session, began: null, worked, asked: null, mark: null, over: null, became: null, found: null, files: [] });

test("the last day with work is the one before today, over a weekend too", () => {
  const all = [rec(1, at(25, 17)), rec(2, at(24, 9)), rec(3, at(28, 8)), rec(4, null)];
  assert.equal(lastDay(all, at(28, 10)), dayOf(at(25, 17)));
  assert.equal(lastDay([rec(1, at(28, 8))], at(28, 10)), null);
  assert.deepEqual(all.map((one) => isOf(one, dayOf(at(25, 1)), at(28, 10))), [true, false, true, false]);
  assert.equal(isOf(undefined, null, at(28, 10)), false);
  assert.equal(isOf(rec(4, null), null, at(28, 10)), false, "never worked");
});

test("one that cannot go on in its own conversation has a reason", () => {
  const fine = { conversation: "known", allowed: true, folder: true };
  assert.equal(cannot(fine), null);
  assert.deepEqual([{ conversation: "none" }, { conversation: "in-the-program" }, { allowed: false }, { folder: false }].map((more) => cannot({ ...fine, ...more })), ["none", "there", "account", "folder"]);
});

const store = (first) => {
  const all = new Map(first ? [["start-day", first]] : []);
  return { getItem: (key) => all.get(key) ?? null, setItem: (key, value) => void all.set(key, value), all };
};
test("what is kept can be read again, and what is damaged is nothing", () => {
  const one = store();
  keep(one, { day: 5, last: 4, ticks: { 1: false, 9: true }, text: "mine" }, new Set([1]));
  assert.deepEqual(readKept(one), { day: 5, last: 4, ticks: { 1: false }, text: "mine" });
  for (const bad of ["{", "null", '{"day":"x","ticks":{"1":"yes"},"text":" "}', "[]"]) assert.deepEqual(readKept(store(bad)), { day: 0, last: null, ticks: {} });
  assert.doesNotThrow(() => keep({ setItem: () => { throw new Error("full"); } }, readKept(one), new Set()));
});

test("the words are whole in both languages", () => assert.deepEqual(faultsOf(B), []));

// ---------------------------------------------------------------- the starting

const given = (name) => `new Proxy({}, { get: (_, name) => globalThis.deskGiven.${name}[name], set: (_, name, value) => ((globalThis.deskGiven.${name}[name] = value), true) })`;
const files = {
  "": {
    "./room.svelte": `export const room = ${given("room")};`,
    "../room.svelte": `export const room = ${given("room")};`,
    "../ending/ending.svelte": `export const ending = ${given("ending")};`,
    "../everyLimit.svelte": "export const allLimits = { all: new Map(), now: 0, watch: () => () => {} };",
    "../messages/messages.svelte": "export const messages = { give: (...all) => globalThis.deskGiven.give(...all) };",
    "../terminals": "export const placeOf = (id) => `session-${id}`;",
    "../desk": "export const accountName = (label) => label;",
    "desk-terminal-panel": "export const pasteInto = (...all) => globalThis.deskGiven.paste(...all);",
  },
};
let pages, startDay;
before(async () => {
  globalThis.localStorage = store();
  globalThis.window = { __TAURI_INTERNALS__: { invoke: async () => null } };
  pages = await openPages(join(import.meta.dirname, ".."), { files });
  ({ startDay } = await pages.load("lib/start-day/startDay.svelte.ts"));
});
after(async () => {
  await pages?.close();
  delete globalThis.window;
  delete globalThis.localStorage;
});

const session = (id, more = {}) => ({ id, name: `s-${id}`, program: "Claude Code", profile: "p", way: "conversation", conversation: "known", closed: false, ...more });
/** A made-up window. `press`: what the view of a session does with „Продължи“. */
function desk(sessions, { press = () => ({ go: true, why: "" }), ...more } = {}) {
  const log = [];
  const alive = new Set();
  const room = {
    projects: [{ id: 1, name: "p-1", allowed: ["p", "k"], sessions: sessions.slice(0, 3) }, { id: 2, name: "p-2", allowed: ["p"], sessions: sessions.slice(3) }],
    tabs: [1], missing: new Set(), profiles: [], asksKey: new Map(), seen: new Map(), terminals: new Map(), talks: new Map(), page: "start-day",
    takesText: (s) => alive.has(s.id), pays: (s) => s.profile === "k", serviceOf: (profile) => (profile === "k" ? { name: "Ollama", place: "ollama-cloud" } : null),
    isFromWindows: () => false, profileLabel: (id) => `Claude · ${id}`, isHere: (_, id) => !sessions.find((s) => s.id === id)?.gone,
    takeBack: () => {},
    openBehind: (id) => (log.push(`tab ${id}`), (room.tabs = [...room.tabs, id])),
    set goesOn(asked) {
      if (!asked) return;
      log.push(`press ${asked.session}`);
      const answer = press(asked.session, room, asked);
      if (answer?.go) alive.add(asked.session);
      if (answer) asked.tell(answer);
    },
    get goesOn() { return null; },
    ...more.room,
  };
  globalThis.deskGiven = {
    room, log,
    ending: { records: new Map(sessions.map((s) => [s.id, rec(s.id, s.worked ?? Date.now() - 1000)])), problem: "", load: async () => {} },
    give: async (s, text, sends) => (log.push(`give ${s.id} ${sends}`), more.became ?? "sent"),
    paste: async (place) => (log.push(`paste ${place}`), (more.pasted ?? (() => "pasted"))()),
  };
  return { log, room, alive };
}
/** Lets the made-up hours go by until the starting is over. */
async function over(run) {
  let done = false;
  void run.finally(() => (done = true));
  for (let i = 0; i < 5000 && !done; i++) {
    mock.timers.tick(200);
    for (let n = 0; n < 4; n++) await new Promise(setImmediate);
  }
  assert.ok(done, "the starting has an end");
}
const clock = (t) => {
  mock.timers.enable({ apis: ["setTimeout", "Date"], now: Date.now() });
  t.after(() => mock.timers.reset());
};
const steps = () => Object.fromEntries([...startDay.steps].map(([id, { step }]) => [id, step]));

test("only the chosen start, one after another, and without the tick nothing is sent", async (t) => {
  clock(t);
  const { log } = desk([session(1), session(2), session(3, { profile: "k" }), session(4), session(5, { conversation: "none" })]);
  assert.deepEqual(startDay.chosen.map(({ session }) => session.id), [1, 2, 4], "not the paid one, and not the one without a conversation");
  startDay.tick(session(2), false);
  assert.deepEqual(log, [], "looking at it starts nothing");
  await over(startDay.start());
  assert.deepEqual(log, ["press 1", "tab 2", "press 4"]);
  assert.deepEqual(steps(), { 1: "runs", 4: "runs" });
  assert.equal(startDay.started, 2);
  assert.deepEqual(JSON.parse(localStorage.getItem("start-day")).ticks, { 2: false }, "remembered for the next time");
});

test("the next one waits until the one before it is there", async (t) => {
  clock(t);
  const made = desk([session(11), session(12)], { press: (id) => ({ go: true, why: "" }), room: {} });
  const real = made.room.takesText;
  let asked = 0;
  // The first is there only after a while.
  made.room.takesText = (s) => (s.id === 11 && made.log.length && ++asked < 30 ? (assert.ok(!made.log.includes("press 12")), false) : real(s));
  made.room.talks = new Map([[11, null]]);
  await over(startDay.start());
  assert.deepEqual(made.log, ["press 11", "press 12"]);
});

test("one that is refused or does not answer is named, and the others go on", async (t) => {
  clock(t);
  const { log } = desk([session(21), session(22), session(23)], { press: (id) => (id === 21 ? { go: false, why: "the reason" } : id === 22 ? undefined : { go: true, why: "" }) });
  await over(startDay.start());
  assert.deepEqual(log, ["press 21", "press 22", "press 23"]);
  assert.deepEqual(steps(), { 21: "not", 22: "not", 23: "runs" });
  assert.deepEqual([21, 22].map((id) => startDay.steps.get(id).why), ["the reason", B.why.late]);
  assert.equal(startDay.started, 1);
});

test("a question about a key is waited for as long as he needs", async (t) => {
  clock(t);
  const made = desk([session(31)], { press: () => undefined });
  made.room.asksKey = new Map([[31, Symbol()]]);
  const run = startDay.start();
  for (let i = 0; i < 1000; i++) {
    mock.timers.tick(200);
    for (let n = 0; n < 2; n++) await new Promise(setImmediate);
  }
  assert.deepEqual(steps(), { 31: "asks" });
  made.room.asksKey = new Map();
  await over(run);
  assert.deepEqual(steps(), { 31: "not" });
});

test("a start that is not ready in time is not called a failed one, and a press without an answer is taken back", async (t) => {
  clock(t);
  const back = [];
  const room = { takesText: () => false, takeBack: (id) => back.push(id) };
  let wanted;
  const made = desk([session(71), session(72)], { press: (id, _, asked) => ((wanted = asked.wanted), assert.ok(wanted()), id === 71 ? { go: true, why: "" } : undefined), room });
  await over(startDay.start());
  assert.deepEqual(made.log, ["press 71", "press 72"]);
  assert.deepEqual(steps(), { 71: "late", 72: "not" });
  assert.deepEqual(back, [72]);
  assert.equal(wanted(), false, "a view that answers later starts nothing");
  assert.equal(startDay.started, 0);
});

test("a conversation that does not begin is named at once, and how it ended before is not taken for that", async (t) => {
  clock(t);
  const ended = { server: { stage: "ended", asked: true } };
  const room = { takesText: () => false, talks: new Map([[77, ended], [78, ended]]) };
  const made = desk([session(77), session(78), session(79)], {
    press: (id) => {
      // The next one is pressed long before a minute has gone.
      at.push(Date.now());
      const then = (stage, ms) => setTimeout(() => (made.room.talks = new Map(made.room.talks).set(id, { server: { stage } })), ms);
      if (id === 77) then("starting", 900), then("ended", 1900);
      else then("failed", 900);
      return { go: true, why: "" };
    },
    room,
  });
  const at = [];
  await over(startDay.start());
  assert.deepEqual(steps(), { 77: "not", 78: "not", 79: "not" });
  const waited = at.slice(1).map((now, i) => now - at[i]);
  assert.ok(waited.every((ms) => ms > 900 && ms < 10_000), waited.join());
});

test("one that he started himself gets no text, and one that is waiting for its turn is not called sent", async (t) => {
  clock(t);
  const { log, alive } = desk([session(73), session(74)], { press: (id) => (alive.add(74), { go: true, why: "" }), became: "queue" });
  startDay.withText = true;
  await over(startDay.start());
  assert.deepEqual(log, ["press 73", "give 73 true"]);
  assert.deepEqual(steps(), { 73: "queue", 74: "his" });
});

test("a tick given while a subscription paid does not hold for a key", () => {
  const one = session(75);
  desk([one]);
  startDay.tick(one, true);
  const paid = { ...one, profile: "k" };
  assert.deepEqual([startDay.ticked(one), startDay.ticked(paid)], [true, false]);
  startDay.tick(paid, true);
  startDay.tick(one, false);
  assert.deepEqual([startDay.ticked(one), startDay.ticked(paid)], [false, true]);
});

test("his own view is the one that is on the page, and not one in a folded column", () => {
  const { room } = desk([session(76)]);
  const project = { id: 1, panels: { folded: [false, false, false] } };
  Object.assign(room, { current: { id: 1 }, tabOf: () => "session-76", seesTwo: () => false });
  const seen = () => startDay.isSeen({ project, session: { id: 76 } });
  assert.equal(seen(), true);
  project.panels.folded[1] = true;
  assert.equal(seen(), false);
  room.current = undefined;
  assert.equal(seen(), false);
});

test("„Спри дотук“ lets the one on its way come, and the others stay as they were", async (t) => {
  clock(t);
  const { log } = desk([session(41), session(42)], { press: () => (startDay.stop(), { go: true, why: "" }) });
  await over(startDay.start());
  assert.deepEqual(log, ["press 41"]);
  assert.deepEqual(steps(), { 41: "runs" });
});

test("with the tick a conversation gets the text, and a terminal has it in its field", async (t) => {
  clock(t);
  let tries = 0;
  const { log } = desk([session(51), session(52, { way: "terminal" })], { pasted: () => (++tries < 3 ? "notUnderstood" : "pasted") });
  startDay.withText = true;
  await over(startDay.start());
  assert.deepEqual(log, ["press 51", "give 51 true", "press 52", "paste session-52", "paste session-52", "paste session-52"]);
  assert.deepEqual(steps(), { 51: "sent", 52: "put" });
  // A second press sends nothing by the tick of the first one.
  assert.equal(startDay.withText, false);
  const again = desk([session(54)]);
  await over(startDay.start());
  assert.deepEqual([again.log, steps()], [["press 54"], { 54: "runs" }]);
  startDay.withText = true;
  startDay.text = "  ";
  assert.ok(startDay.fault(), "an empty text is said");
  desk([session(53)]);
  await over(startDay.start());
  assert.equal(globalThis.deskGiven.log.length, 0, "and then nothing starts");
  startDay.text = B.first;
  startDay.withText = false;
});

test("the page says each of them, in both languages, and the line is there once a day", async () => {
  desk([session(61), session(62, { profile: "k" }), session(63, { conversation: "in-the-program" }), session(64, { profile: "x" })], { room: { tabs: [1, 2] } });
  const page = ["the page", "lib/start-day/StartPage.svelte", { back: { words: "←", go() {} } }, globalThis.deskGiven];
  const html = await pages.draw(page);
  const boxes = Object.fromEntries([...html.matchAll(/<li data-session="(\d+)"[^>]*>\s*<input([^>]*)>/g)].map(([, id, box]) => [id, [/ checked/.test(box), / disabled/.test(box)]]));
  assert.deepEqual(boxes, { 61: [true, false], 62: [false, false], 63: [false, true], 64: [false, true] });
  assert.match(html, /плаща се/);
  assert.match(html, /избира в самата програма/);
  assert.match(html, /не е разрешен в проекта/);
  assert.match(html, /Избрани: 1/);
  assert.match(html, /не е известно/, "a limit that nobody has told is not a number");
  assert.doesNotMatch(html, /<textarea/);
  await bothLanguages(pages, [page]);
  const line = ["the line", "lib/start-day/StartLine.svelte", {}, globalThis.deskGiven];
  startDay.asked = [];
  assert.doesNotMatch(await pages.draw(line), /start-line/);
  startDay.line = true;
  assert.match(await pages.draw(line), /Започни деня: 2 сесии могат да продължат/);
  await bothLanguages(pages, [line]);
});
