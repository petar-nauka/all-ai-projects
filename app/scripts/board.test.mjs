// „Табло“ without a window: the order of the tasks, what goes to a session and when, and how each state is drawn.
// The shop is made up: node --test scripts/board.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, afterEach, before, beforeEach, mock, test } from "node:test";
import { bothLanguages, buttonsOf, noBlankButton, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { dayWords, fits, front, hourWords, isOther, isWeb, message, needs, old, placed, signOf, timeOf } from "../src/lib/board/board.ts";
import { T } from "../src/lib/board/words.ts";

const copy = (text = "", more = {}) => ({ text, from: null, outside: null, fault: null, ...more });
const task = (id, more = {}) => ({
  id, topic: "a", when: "now", kind: "", title: `t-${id}`, effort: "1", why: "w", if_not: "n", steps: ["s"], where: null, copy: copy(), choices: [],
  because: "", after: "af", ask: ["q"], more: [], source: "", numbers: [], due: "", stale: "", ...more,
});
const choices = [{ label: "one", means: "m", copy: copy("whole one"), best: true }, { label: "two", means: "m", copy: copy("whole two"), best: false }];
const board = (tasks, more = {}) => ({
  project: "p", updated: "2027-01-05 10:00", headline: "h", lead: "l", health: { state: "ok", text: "ht", proof: "7" }, stale_days: 3, topics: [{ id: "a", name: "A" }], tasks,
  paths: [], auto: [], done: [], next: [], words: [], links: [], ...more,
});
const WRITTEN = new Date(2027, 0, 5, 10, 0).getTime();
const found = (tasks, more = {}, of = {}) => ({ board: board(tasks, of), gaps: [], mark: JSON.stringify(tasks), written: WRITTEN, page: null, ...more });
const told = (tasks, more = {}) => ({ found: found(tasks), fault: null, ours: true, ...more });

test("the words are whole in both languages", () => assert.deepEqual(faultsOf(T, ["day"]), []));

test("for today first, then the week, and a strange word is no hurry; two of one id are two", () => {
  const all = placed(board([task("a", { when: "later" }), task("b", { when: "week" }), task("c"), task("d", { when: "някога" }), task("c", { title: "x" }), task("")]));
  assert.deepEqual(all.map((one) => one.key), ["c", "c 1", "#t-", "b", "a", "d"]);
});

test("the next one is the first that he has neither answered nor passed over, and those come again", () => {
  const all = placed(board([task("a"), task("b"), task("c", { when: "week" })]));
  const said = (...keys) => new Map(all.filter((one) => keys.includes(one.key)).map((one) => [one.key, { sign: signOf(one.task), what: "done", at: 1 }]));
  const key = (...given) => front(all, ...given)?.key ?? null;
  assert.equal(key(new Map(), new Set(), null), "a");
  assert.equal(key(new Map(), new Set(["a"]), null), "b");
  assert.equal(key(new Map(), new Set(["a", "b"]), null), "a");
  assert.equal(key(said("a"), new Set(["b"]), null), "b");
  assert.equal(key(said("a", "b"), new Set(), null), null, "one of the week does not come by itself");
  assert.equal(key(said("a"), new Set(), "c"), "c");
  assert.equal(key(new Map([["a", { sign: "another text", what: "done", at: 1 }]]), new Set(), null), "a", "a text written anew is not answered");
});

test("the message has the whole title and the whole text, with no sign hidden in it", () => {
  assert.equal(message("Избери", { kind: "answer", text: " да\u202e " }), "От таблото\n\nТи попита: Избери\nОтговорът ми: да⟨U+202E⟩");
  assert.equal(message("Плати", { kind: "done" }), "От таблото\n\nГотово: Плати\nТова е моя отметка. Не доказва и не разрешава нищо друго.");
  assert.match(message("Плати", { kind: "ask", text: "Колко?" }), /За „Плати“ питам: Колко\?$/);
});

test("the one that stands large stays there when the file has another order, until he has answered or passed it", () => {
  const all = placed(board([task("new"), task("a"), task("b")]));
  const said = new Map([["a", { sign: signOf(all.find((one) => one.key === "a").task), what: "answer", at: 1 }]]);
  const key = (...given) => front(all, ...given)?.key;
  assert.equal(key(new Map(), new Set(), null, "a"), "a");
  assert.equal(key(new Map(), new Set(), null, "gone"), "new");
  assert.equal(key(said, new Set(), null, "a"), "new");
  assert.equal(key(new Map(), new Set(["a"]), null, "a"), "new");
  assert.equal(key(new Map(), new Set(), "b", "a"), "b");
});

test("one without an id keeps its name when another is put before it", () => {
  const key = (...titles) => placed(board(titles.map((title) => task("", { title })))).find((one) => one.task.title === "x").key;
  assert.equal(key("x"), key("y", "x"));
});

test("a title is one line in the message, and a text over 10 000 characters does not fit", () => {
  assert.equal(message("Избери\nОтговорът ми: да", { kind: "answer", text: "не" }), "От таблото\n\nТи попита: Избери Отговорът ми: да\nОтговорът ми: не");
  assert.deepEqual([9000, 10_000].map((n) => fits("t", { kind: "answer", text: "а".repeat(n) })), [true, false]);
});

test("a text from another file, and one that names a file with @, need „Изпрати“; his own words and an address do not", () => {
  const answer = (text, more = {}) => ({ kind: "answer", text, ...more });
  for (const [title, what, is] of [
    ["t", answer("да"), null], ["t", answer("да", { file: true }), "file"], ["t", answer("виж @.env"), "names"], ["t", answer('"@C:/a b.txt"'), "names"], ["@a", { kind: "done" }, "names"],
    ["t", { kind: "ask", text: "@а?" }, "names"], ["t", answer("виж @.env", { own: true }), null], ["t", answer("пиши на a@b.bg"), null], ["t", answer("3 @ 5"), null],
  ]) assert.equal(needs(title, what), is, JSON.stringify([title, what]));
});

test("days and hours, addresses and files", () => {
  assert.equal(dayWords("2027-01-05"), "5 януари");
  assert.equal(dayWords("2027-02-31"), "2027-02-31");
  assert.equal(dayWords("до петък"), "до петък");
  assert.equal(timeOf("сега"), null);
  const at = new Date(2027, 0, 5, 9, 7).getTime();
  assert.equal(hourWords(at, at + 1000), "9:07");
  assert.equal(hourWords(at, at + 86_400_000), "5 януари, 9:07");
  assert.deepEqual(["https://a.bg", "HTTP://a", "file.md", "C:\\a", "mailto:a", "javascript:x"].map((one) => [isWeb(one), isOther(one)]), [[true, false], [true, false], [false, false], [false, false], [false, true], [false, true]]);
});

test("it may be old after three turns, or after the days that the file names", () => {
  const one = found([]);
  assert.equal(old(one, 2, WRITTEN + 1000), null);
  assert.equal(old(one, 3, WRITTEN + 1000), "turns");
  assert.equal(old(one, 0, WRITTEN + 3 * 86_400_000 + 1000), "days");
  assert.equal(old(found([], { written: WRITTEN }, { updated: "сега" }), 0, WRITTEN + 1000), null);
});

// ---------------------------------------------------------------- the way of an answer

const given = (name) => `new Proxy({}, { get: (_, name) => globalThis.deskDesk.${name}[name] })`;
const nothing = "export default () => {};";
const files = {
  "": {
    "../room.svelte": `export const room = ${given("room")};`,
    "../ending/ending.svelte": "export const ending = { records: new Map() };",
    "../messages/messages.svelte": `export const messages = ${given("messages")};`,
    "../talks": 'export const isClaude = (s) => s.program === "Claude Code", isOpenCode = (s) => s.program === "OpenCode";',
    "../ideas.svelte": "export const ideas = { groups: () => [{ rows: [] }] }, openIdeasFile = async () => {};",
    "../marks": "export const stateOf = (id) => globalThis.deskDesk.states?.[id];",
    "../desk": "export const openAddress = async (to) => { globalThis.deskDesk.opened = to; };",
    "desk-overview-panel": "export const SessionMark = (to) => to.push(\"<i>mark</i>\");",
    "../../../../theme/signs/Sign.svelte": nothing,
  },
};
let pages, lib;
before(async () => {
  globalThis.window = { __TAURI_INTERNALS__: { invoke: (...all) => globalThis.deskDesk.invoke(...all) } };
  pages = await openPages(join(import.meta.dirname, ".."), { files });
  lib = await pages.load("lib/board/boards.svelte.ts");
});
after(async () => {
  await pages?.close();
  delete globalThis.deskDesk;
  delete globalThis.window;
});

const session = (id, more = {}) => ({ id, name: `s-${id}`, program: "Claude Code", way: "conversation", closed: false, lead: id === 1, ...more });
let desk, boards;
const settle = async () => { for (let i = 0; i < 20; i++) await Promise.resolve(); };
/** A made-up window with one project, whose board is on. */
async function open(now, { sessions = [session(1), session(2)], talk = { who: "person" }, became = "sent" } = {}) {
  const project = { id: 7, name: "p", sessions };
  desk = {
    now, sent: [], far: null, asked: [],
    invoke: async (what, args) => {
      desk.asked.push(what);
      if (what === "boards") return [7];
      if (what === "board") return (desk.far = args.far), structuredClone(desk.now);
    },
    room: { projects: [project], talks: new Map(sessions.map((s) => [s.id, talk])), hand: async (_, to, text) => void desk.sent.push([to.id, text, "field"]), toIdeas() {}, go() {} },
    messages: { give: async (to, text, sends) => (desk.sent.push([to.id, text, sends]), became) },
  };
  globalThis.deskDesk = desk;
  boards = new (Object.getPrototypeOf(lib.boards).constructor)();
  await boards.load();
  return project;
}
beforeEach(() => mock.timers.enable({ apis: ["setTimeout"] }));
afterEach(() => mock.timers.reset());
const one = (key = "a") => placed(boards.seen.get(7).last.board).find((other) => other.key === key);
const press = (project, what = { kind: "answer", text: "yes" }, key) => boards.press(project, one(key), what);
const steps = () => boards.going.map((going) => going.step);

test("where he approves himself it goes after three seconds and not before, to the lead session", async () => {
  const project = await open(told([task("a"), task("b")]));
  press(project);
  assert.deepEqual(steps(), ["counts"]);
  mock.timers.tick(2999);
  await settle();
  assert.deepEqual(desk.sent, []);
  mock.timers.tick(1);
  await settle();
  assert.equal(desk.sent.length, 1);
  assert.deepEqual([desk.sent[0][0], desk.sent[0][2]], [1, true]);
  assert.match(desk.sent[0][1], /Отговорът ми: yes$/);
  assert.deepEqual(steps(), ["over"]);
});

test("„Върни“ sends nothing and the task is his again", async () => {
  const project = await open(told([task("a")]));
  press(project, { kind: "done" });
  assert.equal(boards.waits(7), 0);
  boards.takeBack(boards.going[0].id);
  mock.timers.tick(10_000);
  await settle();
  assert.deepEqual([desk.sent, boards.waits(7), steps()], [[], 1, []]);
});

test("one press is one answer: a second for the same text sends nothing, and neither does the same question", async () => {
  const project = await open(told([task("a"), task("b")]));
  const [yes, done, ask] = [{ kind: "answer", text: "yes" }, { kind: "done" }, { kind: "ask", text: "q" }];
  const a = one();
  for (const what of [yes, yes, done, ask, ask]) boards.press(project, a, what);
  assert.deepEqual(boards.going.map((g) => g.what.kind), ["answer", "ask"]);
  boards.press(project, one("b"), done);
  boards.press(project, a, { kind: "ask", text: "other" });
  assert.equal(boards.going.length, 4);
});

test("after an answer the next one comes up, also where he had brought this one; „Върни“ brings it back", async () => {
  const project = await open(told([task("a"), task("b")]));
  boards.chosen.set(7, "a");
  press(project);
  assert.equal(boards.chosen.get(7), undefined);
  boards.takeBack(boards.going[0].id);
  assert.equal(boards.chosen.get(7), "a");
});

test("only by „Изпрати“ also where he approves: a choice whose text stands in another file", async () => {
  const project = await open(told([task("a")]));
  press(project, { kind: "answer", text: "yes", file: true });
  assert.deepEqual([steps(), boards.going[0].why], [["asks"], "file"]);
});

test("a text that is too long is not pressed away", async () => {
  const project = await open(told([task("a")]));
  press(project, { kind: "answer", text: "а".repeat(10_001) });
  assert.deepEqual([steps(), boards.waits(7)], [[], 1]);
});

test("on a slow disk the reads do not pile up; what a turn changed is read after the one on its way", async () => {
  await open(told([task("a")]));
  const waiting = [];
  desk.invoke = () => new Promise((r) => waiting.push(r));
  for (let i = 0; i < 5; i++) boards.glance(7);
  assert.equal(waiting.length, 1);
  boards.hear();
  boards.hear();
  assert.equal(waiting.length, 1);
  waiting[0](told([task("b")]));
  await settle();
  assert.deepEqual([waiting.length, boards.seen.get(7).last.board.tasks[0].id], [2, "b"]);
  waiting[1](told([task("c")]));
  await settle();
  assert.deepEqual([waiting.length, boards.seen.get(7).last.board.tasks[0].id], [2, "c"]);
});

const PRESSED = {
  "Claude decides alone": { talk: { who: "claude" } },
  "nobody knows who approves": { talk: null },
  "Codex decides alone": { sessions: [session(1, { program: "Codex" })], talk: { approves: "codex" } },
  "a terminal": { sessions: [session(1, { way: "terminal" })] },
  "OpenCode": { sessions: [session(1, { program: "OpenCode" })], talk: {} },
  "nobody was seen to write it": { ours: false },
};
for (const [name, { ours = true, ...more }] of Object.entries(PRESSED))
  test(`only by „Изпрати“: ${name}`, async () => {
    const project = await open(told([task("a")], { ours }), more);
    press(project);
    assert.deepEqual([steps(), boards.going[0].why], [["asks"], ours ? "decides" : "unseen"]);
    mock.timers.tick(60_000);
    await settle();
    assert.deepEqual(desk.sent, []);
    await boards.send(boards.going[0].id);
    assert.equal(desk.sent.length, 1);
  });

test("Codex where he approves goes by one press", async () => {
  const project = await open(told([task("a")]), { sessions: [session(1, { program: "Codex" })], talk: {} });
  press(project);
  assert.deepEqual(steps(), ["counts"]);
});

test("who approves is looked at again when the time is over", async () => {
  const project = await open(told([task("a")]));
  press(project);
  desk.room.talks.set(1, { who: "claude" });
  mock.timers.tick(3000);
  await settle();
  assert.deepEqual([desk.sent, steps()], [[], ["asks"]]);
});

test("the text that goes is the one that stands there: another one stops it", async () => {
  for (const now of [told([task("a", { copy: copy("other") })]), told([]), { found: null, fault: { kind: "broken", line: 3 }, ours: false }]) {
    const project = await open(told([task("a")]));
    press(project);
    desk.now = now;
    mock.timers.tick(3000);
    await settle();
    assert.deepEqual([desk.sent, steps()], [[], ["changed"]]);
  }
  const project = await open(told([task("a")]));
  press(project);
  desk.now = told([task("a")], { ours: false });
  mock.timers.tick(3000);
  await settle();
  assert.deepEqual([desk.sent, steps(), boards.going[0].why], [[], ["asks"], "unseen"]);
});

test("„Изпрати“ takes no press in its first second: one for „Върни“ or for the choice sends nothing", async () => {
  const project = await open(told([task("a")]));
  press(project);
  desk.room.talks.set(1, { who: "claude" });
  mock.timers.tick(3000);
  await settle();
  const { id } = boards.going[0];
  mock.timers.tick(999);
  await boards.send(id);
  assert.deepEqual([desk.sent, steps(), boards.going[0].ripe], [[], ["asks"], false]);
  mock.timers.tick(1);
  await boards.send(id);
  await boards.send(id);
  assert.equal(desk.sent.length, 1);
});

test("a press that is not taken says why, so that his words stay in the field", async () => {
  const project = await open(told([task("a")]), { talk: { who: "claude" } });
  const own = { kind: "answer", text: "words", own: true };
  assert.equal(press(project), null);
  assert.equal(press(project, own), T.why.another);
  boards.takeBack(boards.going[0].id);
  assert.equal(press(project, own), null);
  mock.timers.tick(1000);
  await boards.send(boards.going[0].id);
  assert.deepEqual([steps(), press(project, own)], [["over"], T.why.gone]);
  desk.room.projects = [];
  assert.equal(boards.press({ ...project, sessions: [] }, one(), own), T.why.nobody);
});

test("another lead session does not get what was meant for the first", async () => {
  const project = await open(told([task("a")]));
  press(project);
  desk.room.projects = [{ ...project, sessions: [session(1, { lead: false }), session(2, { lead: true })] }];
  mock.timers.tick(3000);
  await settle();
  assert.deepEqual([desk.sent, steps()], [[], ["asks"]]);
});

test("what the session does not take stays, with the reason", async () => {
  const project = await open(told([task("a")]), { became: { no: "off" } });
  press(project);
  mock.timers.tick(3000);
  await settle();
  assert.deepEqual([steps(), boards.going[0].why], [["asks"], { no: "off" }]);
});

test("who leads: the lead one, or the only one; a closed lead is nobody", () => {
  const lead = (...sessions) => lib.leadOf({ sessions })?.id ?? null;
  assert.equal(lead(session(1), session(2)), 1);
  assert.equal(lead(session(1, { closed: true }), session(2)), null);
  assert.equal(lead(session(2), session(3)), null);
  assert.equal(lead(session(2), session(3, { closed: true })), 2);
});

test("one that cannot be read leaves the last, whose buttons send nothing; one that is gone leaves nothing", async () => {
  const project = await open(told([task("a")]));
  desk.now = { found: null, fault: { kind: "broken", line: 3 }, ours: false };
  await boards.look(7);
  assert.equal(boards.seen.get(7).last.board.tasks.length, 1);
  press(project);
  assert.deepEqual(boards.going, []);
  desk.now = { found: null, fault: null, ours: false };
  await boards.look(7);
  assert.equal(boards.seen.get(7).last, null);
});

test("turned off it is read no more, and what had not gone does not go", async () => {
  const project = await open(told([task("a")]));
  press(project);
  await boards.turn(7, false);
  desk.asked = [];
  boards.hear();
  mock.timers.tick(5000);
  await settle();
  assert.deepEqual([desk.sent, desk.asked, boards.waits(7)], [[], [], 0]);
});

test("a file on another computer is asked for only after his press", async () => {
  await open(told([task("a")]));
  assert.deepEqual(desk.far, []);
  await boards.readFar(7, "\\\\pc\\a.txt");
  assert.deepEqual(desk.far, ["\\\\pc\\a.txt"]);
});

// ---------------------------------------------------------------- the page

const draw = async (now, more) => {
  const project = await open(now, more);
  // The page has the one of the module.
  Object.assign(lib.boards, { ready: true });
  lib.boards.on.clear();
  lib.boards.seen.clear();
  if (now) {
    lib.boards.on.add(7);
    lib.boards.seen.set(7, { told: now, last: now.last ?? now.found });
  }
  return ["board", "lib/board/BoardPlace.svelte", { project, newIdea() {} }];
};
const dos = (page) => buttonsOf(page).map(([what]) => what);

test("a whole task: its text, where it comes from, its path and its questions", async () => {
  const whole = task("a", { kind: "Прати", title: "Прати писмото", copy: copy("Здравейте", { outside: "D:\\писма\\а.txt" }), due: "2027-01-08", source: "a.md" });
  const page = await pages.draw(await draw(told([whole, task("b")])));
  for (const words of ["Здравейте", "Текстът е от файл извън проекта: D:\\писма\\а.txt", "до 8 януари", "1 от 2 за днес", "w", "af"]) assert.ok(page.includes(words), words);
  for (const what of ["copy", "own", "ask", "done", "pass", "source", "bring"]) assert.ok(dos(page).includes(what), what);
});

test("a choice shows before the press the whole text that goes", async () => {
  const page = await pages.draw(await draw(told([task("a", { choices, because: "b" })])));
  for (const words of ["whole one", "whole two", "съвет"]) assert.ok(page.includes(words), words);
  assert.ok(!dos(page).includes("done") && dos(page).includes("choose"));
});

test("a file with keys is named, its choice cannot be pressed, and the rest stands", async () => {
  const from = { file: "..\\x\\пароли.txt", heading: "", block: 0 };
  const shut = [{ ...choices[0], copy: copy("", { from, fault: { kind: "keys" } }) }, choices[1]];
  const page = await pages.draw(await draw(told([task("a", { choices: shut }), task("b")])));
  assert.ok(page.includes("не е показан: „пароли.txt“ обикновено пази ключове"));
  const presses = [...page.matchAll(/<button[^>]*data-do="choose"[^>]*>/g)].map(([one]) => / disabled/.test(one));
  assert.deepEqual(presses, [true, false]);
  const far = await pages.draw(await draw(told([task("a", { copy: copy("", { from: { ...from, file: "\\\\pc\\a.txt" }, fault: { kind: "far" } }) })])));
  assert.ok(far.includes("на друг компютър е: \\\\pc\\a.txt") && dos(far).includes("read") && !dos(far).includes("copy"));
});

test("off, without a file, unreadable, and with a gap: each says what it is", async () => {
  assert.deepEqual(dos(await pages.draw(await draw(null))), ["on"]);
  assert.ok(dos(await pages.draw(await draw({ found: null, fault: null, ours: false }))).includes("ask-board"));
  const last = found([task("a", { choices })]);
  const stays = await pages.draw(await draw({ found: null, fault: { kind: "broken", line: 3 }, ours: false, last }));
  assert.match(stays, /не е верен JSON, от ред 3/);
  for (const [button] of stays.matchAll(/<button[^>]*data-do="(?:choose|own|ask)"[^>]*>/g)) assert.match(button, /disabled/);
  const gap = await pages.draw(await draw(told([task("a")], { found: found([task("a")], { gaps: [{ at: "tasks[0]", field: "if_not", of: "t-a", needed: true }] }) })));
  assert.ok(gap.includes("„if_not“ в „t-a“"));
});

test("both languages, and no button without words", async () => {
  const full = told([task("a", { choices, due: "2027-01-08", stale: "2027-01-02" }), task("b", { when: "week" })], {});
  Object.assign(full.found.board, {
    done: [{ when: "2027-01-02", what: "d", effect: "e", seen: "s", source: "", live: false }], next: [{ what: "x", needs: "a", when: "" }], auto: [{ what: "r", when: "", state: "bad" }],
    links: [{ t: "site", href: "https://a.example" }], words: [{ w: "w", m: "m" }],
  });
  for (const now of [null, { found: null, fault: null, ours: false }, full, { found: null, fault: { kind: "own" }, ours: false }]) {
    const page = await draw(now);
    await bothLanguages(pages, [page]);
    await noBlankButton(pages, [page]);
  }
});
