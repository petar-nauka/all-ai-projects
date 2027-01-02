// „Край на деня“ without a window: what is said of a session after each thing that is known of it, who gets a
// tick, and in which order the program is told: node --test scripts/ending.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { hasRecord, kindOf, kindWords, ofToday, recent, wants, workedToday } from "../src/lib/ending/ending.ts";
import { E } from "../src/lib/ending/words.ts";

const NOTHING = { session: 1, began: null, worked: null, asked: null, mark: null, over: null, became: null, found: null, files: [] };
const rec = (more) => ({ ...NOTHING, ...more });
const FILE = { path: "work/NOW.md", inside: true };
const kind = (one, more = {}) => kindOf(one && rec(one), { runs: true, works: false, hears: true, since: 1000, ...more });
const RECORD = { began: 2000, worked: 2090, asked: 1990, over: 2100, became: "done", found: 2100, files: [FILE] };

test("a record is found only when a file was seen, and work after it makes it an earlier one", () => {
  assert.equal(kind(undefined), "idle");
  assert.equal(kind(undefined, { works: true }), "none");
  assert.equal(kind({ began: 2000, worked: 2100 }), "none");
  assert.equal(kind(RECORD), "found");
  assert.equal(kind({ ...RECORD, found: null, files: [] }), "unseen");
  for (const became of ["stopped", "failed", "ended"]) assert.equal(kind({ ...RECORD, became, found: 1500 }), became);
  assert.equal(kind({ ...RECORD, began: 2200 }), "later");
  assert.equal(kind({ ...RECORD, began: 2200, found: null }), "none");
  // Asked again, with nothing written, and worked after that: the record of before still stands.
  assert.equal(kind({ ...RECORD, began: 2200, found: 1500 }), "later");
  assert.equal(kind({ ...RECORD, found: 1500 }), "unseen");
});

test("what this window does not hear it does not tell", () => {
  assert.equal(kind(RECORD, { runs: false }), "off");
  assert.equal(kind(RECORD, { runs: false, shut: true }), "shut");
  assert.equal(kind(RECORD, { hears: false }), "deaf");
  const cut = { began: 900, asked: 890 };
  assert.equal(kind(cut), "closed", "the end of its turn was not heard");
  assert.equal(kind({ ...cut, began: 1100 }), "none", "it has worked here since");
  assert.equal(kind(cut, { runs: false }), "off");
});

test("while it is on its way the step says it, until its file was looked for", () => {
  for (const step of ["waiting", "given", "works", "asks", "put", "unclear", "not"]) assert.equal(kind(RECORD, { step }), "asked");
  assert.equal(kind({ ...RECORD, over: null }, { step: "done" }), "asked");
  assert.equal(kind(RECORD, { step: "done" }), "found");
});

test("a tick stands by itself only where there is something new to write down", () => {
  const all = ["asked", "off", "shut", "deaf", "closed", "found", "unseen", "stopped", "failed", "ended", "later", "none", "idle"];
  assert.deepEqual(all.filter(wants), ["later", "none"]);
});

test("the sessions of today are there, and those of the last day with work", () => {
  const at = (day, hour) => new Date(2026, 11, day, hour).getTime();
  const [today, friday, thursday, never] = [{ worked: at(28, 9) }, { began: at(25, 17) }, { worked: at(24, 9) }, {}].map(rec);
  const monday = recent([today, friday, thursday, never], at(28, 10));
  assert.deepEqual([today, friday, thursday, never, undefined].map((one) => monday(one)), [true, true, false, false, false]);
  assert.equal(recent([], at(28, 10))(undefined), false);
  assert.deepEqual([today, friday, undefined].map((one) => workedToday(one, at(28, 10))), [true, false, false]);
});

test("one that does not run any more counts as one with a record only when it ended with it", () => {
  for (const kind of ["off", "shut"]) {
    const found = { ...RECORD, over: 2000, found: 2000, began: 1500 };
    assert.equal(hasRecord(kind, rec(found)), true);
    assert.equal(hasRecord(kind, rec({ ...found, began: 2100 })), false, "it worked after it");
    assert.equal(hasRecord(kind, rec({ ...found, over: 2500 })), false, "it was asked again and wrote none");
    assert.equal(hasRecord(kind, undefined), false);
  }
  assert.deepEqual(["found", "later", "deaf"].map((kind) => hasRecord(kind, rec(RECORD))), [true, false, false]);
});

test("a record of today keeps the sessions that do not run open", () => {
  const at = (day, hour) => new Date(2026, 11, day, hour).getTime();
  const now = at(28, 10);
  assert.equal(ofToday(rec({ found: at(28, 0) }), now), true);
  assert.equal(ofToday(rec({ found: at(27, 23), worked: at(28, 9) }), now), false, "work of today is no record");
  assert.equal(ofToday(rec({}), now), false);
  assert.equal(ofToday(undefined, now), false);
});

test("the words name the file and the hour, and a record from before stays in sight", () => {
  const now = new Date(2026, 11, 31, 18, 30);
  const at = (hour, minute) => new Date(2026, 11, 31, hour, minute).getTime();
  const one = rec({ worked: at(17, 40), found: at(18, 2), files: [FILE, { path: "б.md", inside: true }] });
  assert.equal(kindWords("found", one, false, now), "Записът е намерен: work/NOW.md, б.md, 18:02.");
  assert.equal(kindWords("later", one, false, now), "Записът (work/NOW.md, б.md) е от 18:02, след него е работила.");
  assert.equal(kindWords("off", one, false, now), "Не е пусната и не може да бъде питана. Последният ѝ запис е от 18:02: work/NOW.md, б.md.");
  assert.equal(kindWords("none", rec({ worked: at(17, 40) }), false, now), "Работила е до 17:40. Няма запис.");
  assert.equal(kindWords("none", undefined, true, now), "Работи. Няма запис.");
  assert.deepEqual(faultsOf(E), []);
});

// ---------------------------------------------------------------- the page

const list = "../../../../panels";
const files = {
  "": {
    "./room.svelte": "export const room = new Proxy({}, { get: (_, name) => globalThis.deskGiven.room[name] });",
    "../room.svelte": "export const room = new Proxy({}, { get: (_, name) => globalThis.deskGiven.room[name], set: () => true });",
    "../marks": `export const ownWord = (id) => globalThis.deskGiven.own?.[id] ?? { own: "over", rests: true }; export const endOf = (id) => globalThis.deskGiven.end?.[id] ?? ""; export const looksStopped = () => false;`,
    "../talks": `export const isClaude = (s) => s.program === "Claude Code"; export const isOpenCode = (s) => s.program === "OpenCode"; export const waits = (t) => t?.waiting ?? 0;`,
    "../terminals": "export const placeOf = (id) => `session-${id}`;",
    "../desk": "export const accountName = (label) => label;",
    "../ideas.svelte": "export const openIdeasFile = () => {};",
    "../messages/messages.svelte": `export const messages = { ready: [], heard: [], way: (s, text) => globalThis.deskGiven.way?.[s.id] ?? { how: "send" }, give: (...all) => globalThis.deskGiven.give(...all) };`,
    "./messages.svelte": `export { messages } from "../messages/messages.svelte";`,
    ...Object.fromEntries(["claude", "codex", "opencode"].map((one) => [`${list}/${one}/src/bridge`, `export const outcome = (...all) => globalThis.deskGiven.outcome("${one}", ...all);`])),
  },
};
let pages, asked, records;
before(async () => {
  globalThis.window = { __TAURI_INTERNALS__: { invoke: async (name, given) => (asked.push([name, given]), name === "records" ? records : null) } };
  pages = await openPages(join(import.meta.dirname, ".."), { files });
});
after(async () => {
  await pages?.close();
  delete globalThis.window;
});

const session = (id, more = {}) => ({ id, name: `s-${id}`, program: "Claude Code", profile: "p", way: "terminal", closed: false, ...more });
const roomWith = (sessions, more = {}) => ({
  ready: true,
  projects: Array.from({ length: Math.ceil(sessions.length / 3) }, (_, at) => ({ id: at + 1, name: `p-${at + 1}`, sessions: sessions.slice(at * 3, at * 3 + 3) })),
  talks: new Map(), takesText: (s) => !s.off, pays: (s) => !!s.pays, profileLabel: () => "Claude · p", ...more,
});
const settle = async () => {
  for (let i = 0; i < 5; i++) await new Promise(setImmediate);
};

test("the page has every row in both languages, and the tick only where it may be", async () => {
  const today = Date.now() - 1000;
  asked = [];
  const all = [
    session(1), session(2), session(3, { off: true }), session(4, { pays: true }), session(5, { program: "Codex" }), session(6),
    session(7, { closed: true, off: true }), session(8, { off: true }), session(9, { closed: true, off: true }),
  ];
  records = [
    rec({ session: 1, began: today, worked: today }),
    rec({ session: 2, began: today - 9, worked: today - 5, asked: today - 10, over: today - 5, became: "done", found: today - 5, files: [FILE, { path: "D:\\copy\\a.md", inside: false }] }),
    rec({ session: 3, worked: today }), rec({ session: 4, worked: today }), rec({ session: 6, worked: today }), rec({ session: 7, began: today - 9, worked: today, asked: today - 10, over: today, became: "done", found: today, files: [FILE] }),
    rec({ session: 9, worked: today - 86_400_000 }),
  ];
  const given = { room: { ...roomWith(all), page: "ending" }, way: { 5: { how: "put", why: "codex" }, 6: { how: "put", why: "asks" } }, own: { 5: { own: "not-known", rests: false } } };
  globalThis.deskGiven = given;
  const { ending } = await pages.load("lib/ending/ending.svelte.ts");
  await ending.load();
  const page = await pages.draw(["the page", "lib/ending/EndingPage.svelte", { back: { words: "←", go() {} } }, given]);
  // It is the last part of „Денят“.
  assert.match(page, /<h1[^>]*>Денят<\/h1>/);
  assert.deepEqual([...page.matchAll(/data-part-of="(start-day|day|ending)" aria-pressed="(true|false)"/g)].map(([, part, on]) => [part, on]), [["start-day", "false"], ["day", "false"], ["ending", "true"]]);
  const kinds = Object.fromEntries([...page.matchAll(/<li data-session="(\d+)" data-kind="([a-z]+)"[^>]*>\s*<input([^>]*)>/g)].map(([, id, kind, box]) => [id, [kind, / checked/.test(box), / disabled/.test(box)]]));
  assert.deepEqual(kinds, { 1: ["none", true, false], 2: ["found", false, false], 3: ["off", false, false], 4: ["none", false, false], 5: ["deaf", false, false], 6: ["none", false, true], 7: ["shut", false, false] });
  const shut = page.match(/<li data-session="7".*?<\/li>/s)[0];
  assert.match(shut, /Затворена е и не може да бъде питана\. Последният ѝ запис е от/);
  assert.doesNotMatch(shut, /open-session/, "it has no tab to go to");
  assert.match(page, /2 от 7 сесии са със запис\./);
  assert.match(page, /Изпрати до 1 сесия/);
  assert.equal(page.match(/data-do="open-record"/g).length, 2, "a file outside of the project is only named");
  await bothLanguages(pages, [["the page", "lib/ending/EndingPage.svelte", { back: { words: "←", go() {} } }, given]]);
});

test("the program is told that it went, with the hour from before the giving and the name of the message", async () => {
  asked = [];
  records = [];
  const talk = session(21, { way: "conversation" });
  const talks = new Map([[21, { server: { stage: "alive" }, turn: null, last: null }]]);
  let gave;
  globalThis.deskGiven = {
    room: roomWith([talk], { talks }),
    give: async (_, text, sends, mark) => ((gave = { text, sends, mark }), "sent"),
  };
  const { ending } = await pages.load("lib/ending/ending.svelte.ts");
  await ending.load();
  ending.sending.text = "where";
  ending.sending.tick(talk, true);
  ending.sending.send();
  await settle();
  assert.match(gave.mark, /^day-\d+-21$/);
  assert.deepEqual(gave, { text: "where", sends: true, mark: gave.mark });
  const [name, went] = asked.at(-1);
  assert.deepEqual([name, went.session, went.mark], ["record_asked", 21, gave.mark]);
  assert.equal(went.at, Number(gave.mark.split("-")[1]), "the hour is that before the giving");
  assert.equal(ending.going(talk), true);
});

test("what became of a message from before the closing is asked of the panel of its own program", async () => {
  asked = [];
  const talk = (id, more) => session(id, { way: "conversation", ...more });
  const all = [talk(31), talk(32, { program: "Codex" }), talk(33, { program: "Codex" }), talk(34, { program: "Codex" }), session(35, { program: "Codex" }), talk(36, { program: "Codex" }), talk(37, { program: "OpenCode" })];
  records = [31, 32, 33, 34, 35, 36, 37].map((id) => rec({ session: id, asked: 5, mark: `day-5-${id}`, over: id === 36 ? 6 : null }));
  const questions = [];
  const stages = { 31: "done", 32: "limit", 33: "works", 37: "done" };
  globalThis.deskGiven = {
    room: roomWith(all),
    outcome: async (program, place, mark) => {
      questions.push([program, place, mark]);
      const stage = stages[place.split("-")[1]];
      if (!stage) throw "it cannot be read";
      return { stage, answer: null, wrote: [`${place}.md`] };
    },
  };
  const { ending } = await pages.load("lib/ending/ending.svelte.ts");
  await ending.load();
  await ending.fromBefore();
  assert.deepEqual(questions, [["claude", 31], ["codex", 32], ["codex", 33], ["codex", 34], ["opencode", 37]].map(([program, id]) => [program, `session-${id}`, `day-5-${id}`]), "not of a terminal, and not of one that is over");
  const over = asked.filter(([name]) => name === "record_over").map(([, given]) => given);
  assert.deepEqual(over, [
    { session: 31, became: "done", wrote: ["session-31.md"] },
    { session: 32, became: "failed", wrote: ["session-32.md"] },
    { session: 37, became: "done", wrote: ["session-37.md"] },
  ]);
});
