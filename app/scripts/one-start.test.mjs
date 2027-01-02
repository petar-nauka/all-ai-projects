// One press is one start at most, wherever the user goes before it: node --test scripts/one-start.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { openPages } from "../../panels/overview/scripts/pages.mjs";
import { bareRoom } from "./bare-room.mjs";

let pages, begin, theRoom;
before(async () => {
  globalThis.innerWidth = 1200;
  globalThis.deskGiven = {};
  globalThis.window = globalThis;
  pages = await openPages(join(import.meta.dirname, ".."), { files: bareRoom });
  ({ begin } = await pages.load("lib/oneStart.ts"));
  ({ room: theRoom } = await pages.load("lib/room.svelte.ts"));
});
after(async () => {
  await pages?.close();
  for (const name of ["innerWidth", "window", "__TAURI_INTERNALS__"]) delete globalThis[name];
});

const settle = async () => {
  for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r));
};

/** A program whose answers come when the test lets them, and a view that is an error to read once it
 * is gone, as that of Svelte is. */
function desk(session = {}, says = { say: "go-on" }) {
  const waits = [];
  const did = [];
  const one = { project: 1, id: 7, client: "claude-code", goesOn: false, asTalk: false, payer: null, inPanel: false, ...session };
  const panel = { rests: one.inPanel ? "returns" : null, start: () => did.push("panel start"), goOn: () => did.push("panel goes on") };
  let here = true;
  const held = (name, answer) => new Promise((go) => waits.push({ name, go: () => go(answer) }));
  const room = {
    waiting: new Map(),
    written: () => held("written", true),
    lookFor: () => held("version", { problem: null, warning: null }),
    checkFor: () => held("account", { seen: says, problem: "" }),
    isHere: (project, id) => here && project === 1 && id === 7,
    start: (id) => did.push(`start ${id}`),
    pressTalk: (id) => did.push(`talk ${id}`),
  };
  /** Each coming back makes another view of the same session. */
  const view = () => {
    let gone = false;
    const shown = Object.defineProperties({}, Object.fromEntries([...Object.keys(one), "above"].map((name) => [name, {
      enumerable: true,
      get() {
        if (gone) throw new TypeError("Cannot read properties of undefined (reading 'id')");
        return name === "above" ? panel : one[name];
      },
    }])));
    const own = { planned: () => held("plan", true), pay: async () => void did.push("paid"), isOnPage: () => !gone };
    return { press: (from = "form", fine = false) => begin(shown, from, fine, room, own), leave: () => (gone = true) };
  };
  const answer = async () => {
    await settle();
    while (waits.length) {
      waits.shift().go();
      await settle();
    }
  };
  return { room, view, did, waits, answer, panel, close: () => (here = false) };
}

const PAID = { payer: "Ollama" };
const NOT_PRESSED = { say: "held", held: { why: "not-pressed" } };

test("who goes to another page after the press has it started, and the button is free again", async () => {
  for (const [session, starts] of [[{}, ["start 7"]], [{ asTalk: true }, ["talk 7"]], [{ asTalk: true, client: "codex" }, ["talk 7"]]]) {
    const { room, view, did, answer } = desk(session);
    const one = view();
    const pressed = one.press();
    one.leave();
    await answer();
    assert.equal((await pressed).go, true);
    assert.deepEqual([did, room.waiting.size], [starts, 0]);
  }
});

test("away and back, and pressed again before the answer: one start", async () => {
  const { room, view, did, answer } = desk();
  const one = view();
  const first = one.press();
  one.leave();
  const [two, three] = [view(), view()];
  assert.equal(await two.press(), null);
  two.leave();
  assert.equal(await three.press("button"), null);
  await answer();
  await first;
  assert.deepEqual([did, room.waiting.size], [["start 7"], 0]);
});

test("away and back, and asked again when no answer came: both come, and it is one start", async () => {
  const { room, view, did, answer } = desk();
  const one = view();
  const pressed = one.press();
  one.leave();
  room.waiting.get(7).again();
  room.waiting.get(7).again();
  await answer();
  await pressed;
  assert.deepEqual([did, room.waiting.size], [["start 7"], 0]);
});

test("closed before the account is known: nothing starts, also when it is paid", async () => {
  for (const session of [{}, { asTalk: true }, { ...PAID, asTalk: true }]) {
    const { room, view, did, answer, close } = desk(session, session.payer ? NOT_PRESSED : undefined);
    const one = view();
    const pressed = one.press();
    one.leave();
    close();
    await answer();
    assert.equal((await pressed).go, false);
    assert.deepEqual([did, room.waiting.size], [[], 0]);
  }
});

test("a paid start is paid once for one press, and going away and back presses nothing", async () => {
  for (const [session, says, starts] of [[PAID, undefined, ["paid", "start 7"]], [{ ...PAID, asTalk: true }, NOT_PRESSED, ["paid", "talk 7"]]]) {
    const { view, did, answer } = desk(session, says);
    view().leave();
    view().leave();
    await answer();
    assert.deepEqual(did, []);
    const one = view();
    const pressed = one.press();
    one.leave();
    assert.equal(await view().press(), null);
    await answer();
    await pressed;
    view().leave();
    await answer();
    assert.deepEqual(did, starts);
  }
});

test("what only its panel can go on with is neither started nor paid without the panel", async () => {
  const { room, view, did, answer, panel } = desk({ ...PAID, asTalk: true, goesOn: true, inPanel: true }, NOT_PRESSED);
  const one = view();
  const pressed = one.press("button");
  one.leave();
  panel.rests = null;
  await answer();
  assert.equal((await pressed).go, false);
  assert.deepEqual([did, room.waiting.size], [[], 0]);
  // Back, with the panel on the page again.
  panel.rests = "returns";
  const again = view().press("button");
  await answer();
  assert.equal((await again).go, true);
  assert.deepEqual(did, ["paid", "panel goes on"]);
  // From a button of the panel itself, which goes on by the answer.
  const two = view();
  const ofPanel = two.press("panel");
  two.leave();
  await answer();
  assert.equal((await ofPanel).go, false);
  assert.deepEqual(did, ["paid", "panel goes on"]);
});

test("a press for the conversation from before begins no new one, when that is all there is by the answer", async () => {
  for (const [onlyReturns, goes] of [[true, false], [undefined, true]]) {
    const { view, did, answer, panel } = desk({ ...PAID, asTalk: true, goesOn: true, inPanel: true, onlyReturns }, NOT_PRESSED);
    const pressed = view().press("button");
    panel.rests = "new";
    await answer();
    assert.equal((await pressed).go, goes);
    assert.equal(did.some((one) => one.startsWith("panel")), goes, did.join());
  }
});

test("whatever goes wrong, the button does not stay shut", async () => {
  const { room, view } = desk();
  room.written = async () => { throw new Error("no"); };
  const found = await view().press();
  assert.deepEqual([found.go, found.problem, room.waiting.size], [false, "Error: no", 0]);
  const other = desk();
  other.room.start = () => { throw new Error("no"); };
  const pressed = other.view().press();
  const refused = assert.rejects(pressed);
  await other.answer();
  await refused;
  assert.equal(other.room.waiting.size, 0);
});

/** The room itself with one session, over panels in which nothing is open. The program does what it is asked. */
function real(more = {}) {
  const put = (now) => (theRoom.projects = [{ id: 1, name: "Shop", folder: "C:/Shop", group: "", profile: "p", chosen: 7, panels: { folded: [false, false, false] }, sessions: [{ id: 7, name: "s", program: "Codex", profile: "p", way: "conversation", conversation: "none", closed: false, lead: false, ...more, ...now }] }]);
  globalThis.__TAURI_INTERNALS__ = { invoke: async () => theRoom.projects[0] };
  [theRoom.waiting, theRoom.talks, theRoom.pressedTalks] = [new Map(), new Map(), new Set()];
  put({});
  let let_;
  const own = { planned: () => new Promise((go) => (let_ = go)), pay: async () => {}, isOnPage: () => false };
  const shown = { project: 1, id: 7, client: "codex", goesOn: false, asTalk: true, payer: null, inPanel: false, above: { rests: null, start() {} } };
  const pressed = begin(shown, "button", false, theRoom, own);
  return { put, pressed, answer: async () => (await settle(), let_(true), pressed) };
}
const later = (ms) => new Promise((r) => setTimeout(r, ms));

test("a conversation that was pressed and left waits until its view is seen, however long", async () => {
  const { answer } = real();
  assert.equal((await answer()).go, true);
  await later(3500);
  assert.deepEqual([theRoom.pressedTalks.has(7), theRoom.talks.has(7)], [true, false]);
  theRoom.takePressedTalk(7);
  assert.deepEqual([theRoom.pressedTalks.has(7), theRoom.talks.has(7)], [false, true]);
  // Its view comes a second time: it was one press.
  theRoom.talks = new Map();
  theRoom.takePressedTalk(7);
  assert.equal(theRoom.talks.has(7), false);
});

test("closed, emptied or taken to a terminal before the answer, also when it is back by then: nothing starts", async () => {
  for (const does of [() => theRoom.changeSession(1, "close", 7), () => theRoom.changeSession(1, "fresh", 7), () => theRoom.changeWay(1, 7, "terminal")]) {
    const { put, answer } = real();
    await does().catch(() => {});
    put({});
    assert.equal(theRoom.isHere(1, 7), true);
    assert.equal((await answer()).go, false);
    assert.deepEqual([theRoom.pressedTalks.size, theRoom.talks.size, theRoom.waiting.size], [0, 0, 0]);
  }
});

test("chosen, or made the lead, after the press: it starts all the same", async () => {
  for (const change of ["choose", "lead", "notLead"]) {
    const { answer } = real();
    await theRoom.changeSession(1, change, 7);
    assert.equal((await answer()).go, true, change);
    assert.equal(theRoom.pressedTalks.has(7), true, change);
  }
});

test("a file is brought into the project: what was pressed there before starts nothing of it", async () => {
  for (const keeps of [true, false]) {
    theRoom.keepTexts = keeps;
    const before = real();
    assert.equal(await theRoom.makeWay(1), true);
    assert.equal((await before.answer()).go, false, "before the answer");
    const after = real();
    await after.answer();
    assert.equal(await theRoom.makeWay(1), true);
    theRoom.takePressedTalk(7);
    assert.equal(theRoom.talks.size, 0, "after it");
  }
});

test("a press while it is being closed is none, and one after it is opened again is", async () => {
  const { put, answer } = real();
  let written;
  globalThis.__TAURI_INTERNALS__.invoke = () => new Promise((go) => (written = () => go({ ...theRoom.projects[0], sessions: [{ ...theRoom.projects[0].sessions[0], closed: true }] })));
  const closing = theRoom.changeSession(1, "close", 7);
  const own = { planned: async () => true, pay: async () => {}, isOnPage: () => false };
  const shown = { project: 1, id: 7, client: "codex", goesOn: false, asTalk: true, payer: null, inPanel: false, above: { rests: null, start() {} } };
  assert.equal(await begin(shown, "button", false, theRoom, own), null);
  while (!written) await settle();
  written();
  await closing;
  assert.equal((await answer()).go, false);
  put({});
  assert.equal((await begin(shown, "button", false, theRoom, own)).go, true);
});

test("the same after the answer, before its view is seen", async () => {
  for (const does of [() => theRoom.changeSession(1, "close", 7), () => theRoom.changeWay(1, 7, "terminal")]) {
    const { answer } = real();
    await answer();
    await does().catch(() => {});
    theRoom.takePressedTalk(7);
    assert.equal(theRoom.talks.size, 0);
  }
});

test("a press after the session is back is another press, and the old answer does not take its place", async () => {
  const { room, view, did, waits, answer } = desk();
  const old = view().press();
  room.waiting = new Map();
  const fresh = view().press();
  await settle();
  // The answers of the first one come first.
  waits.shift().go();
  await settle();
  assert.equal(room.waiting.size, 1);
  await answer();
  assert.deepEqual([(await old).go, (await fresh).go, did, room.waiting.size], [false, true, ["start 7"], 0]);
});

test("the key of a server: the start goes on after his word, and only once", async () => {
  const asked = [];
  real();
  let say;
  globalThis.__TAURI_INTERNALS__ = { invoke: (name, given) => (asked.push([name, given]), name === "ask_server_keys" ? new Promise((go) => (say = go)) : Promise.resolve()) };
  // The start takes the place of the press before the press goes: between the two the field that hears what he
  // types would be gone, and the button there to be pressed.
  let stood;
  const start = async () => {
    stood = theRoom.asksKey.has(7);
    await null;
    return "started";
  };
  const first = theRoom.askKeys(7, start);
  assert.equal(theRoom.asksKey.has(7), true);
  assert.equal(await theRoom.askKeys(7, start), false, "a second press while it waits is none");
  assert.equal(stood, undefined);
  say(true);
  assert.deepEqual([await first, stood, theRoom.asksKey.size], ["started", true, 0]);
  const second = theRoom.askKeys(7, () => assert.fail("it started"));
  say(false);
  assert.equal(await second, false, "no answer is no start");
  assert.deepEqual(asked.map(([name]) => name), ["ask_server_keys", "ask_server_keys"]);
});

test("a start that is called off while the key is asked for does not come, also when he presses anew", async () => {
  real();
  const says = [];
  const gone = [];
  globalThis.__TAURI_INTERNALS__ = { invoke: (name, given) => (name === "ask_server_keys" ? new Promise((go) => says.push(go)) : (gone.push([name, given]), Promise.resolve(theRoom.projects[0]))) };
  const never = () => assert.fail("it started");
  const first = theRoom.askKeys(7, never);
  theRoom.forgetKeys(7);
  const second = theRoom.askKeys(7, never);
  says[0](true);
  assert.equal(await first, false);
  assert.equal(theRoom.asksKey.has(7), true, "the later press waits on");
  await theRoom.changeSession(1, "close", 7).catch(() => {});
  says[1](true);
  assert.equal(await second, false, "the session was closed");
  assert.deepEqual(gone.filter(([name]) => name === "forget_server_keys").map(([, given]) => given), Array(2).fill({ id: 7, left: false }));
});
