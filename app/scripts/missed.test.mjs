// „Какво изпуснах?“ without a window: what is added up, when there is something to tell, and when the
// program is told that the user is there: node --test scripts/missed.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { openPages } from "../../panels/overview/scripts/pages.mjs";
import { bySession, failedChecks, joined, momentWords, tells } from "../src/lib/missed.ts";

const told = (more = {}) => ({ since: 100, to: 200, turns: [], whole: true, done: [], failed: [], checks: [], ...more });
const turn = (session, how, at) => ({ session, how, at, project: 1 });

test("the turns stand by session, the last one first, and an end that nobody named is an end", () => {
  const line = told({ turns: [turn(1, "done", 110), turn(2, "done", 120), turn(1, "unsaid", 130), turn(1, "failed", 140), turn(3, "broken", 150)] });
  assert.deepEqual(bySession(line, "turns"), [{ session: 1, turns: 2, last: 130 }, { session: 2, turns: 1, last: 120 }]);
  assert.deepEqual(bySession(line, "failedTurns"), [{ session: 1, turns: 1, last: 140 }]);
  assert.deepEqual(bySession(line, "broken"), [{ session: 3, turns: 1, last: 150 }]);
});

test("a line that was not taken off keeps its beginning, and a task counts once, as it stands last", () => {
  const was = told({ turns: [turn(1, "done", 110)], done: [1, 2], failed: [3] });
  const now = told({ since: 300, to: 400, turns: [turn(1, "done", 310)], whole: false, done: [3], failed: [2] });
  const both = joined(was, now);
  assert.deepEqual([both.since, both.to, both.turns.length, both.whole], [100, 400, 2, false]);
  assert.deepEqual([both.done, both.failed], [[1, 3], [2]]);
  assert.equal(joined(undefined, now), now);
});

test("a failed check counts from the beginning of the line, and as it stands when they come", () => {
  const check = (task, at) => ({ task, session: 1, at });
  assert.deepEqual(failedChecks(told({ checks: [check(1, 99), check(2, 100)] })), [check(2, 100)]);
  const both = joined(told({ checks: [check(1, 110), check(2, 120)] }), told({ since: 300, to: 400, checks: [check(2, 120)] }));
  assert.deepEqual(failedChecks(both), [check(2, 120)], "the first one was mended meanwhile");
  assert.equal(tells(told({ checks: [check(1, 99)] }), []), false);
  assert.equal(tells(told({ checks: [check(1, 150)] }), []), true);
});

test("nothing is told when nothing happened, and a question from before is nothing new", () => {
  assert.equal(tells(told(), []), false);
  assert.equal(tells(told({ files: { files: 0, more: false, commits: 0 } }), [50, null]), false);
  assert.equal(tells(told(), [50, 150]), true);
  for (const more of [{ done: [1] }, { failed: [1] }, { turns: [turn(1, "done", 1)] }, { files: { files: 0, more: false, commits: 1 } }]) assert.equal(tells(told(more), []), true);
});

test("an hour of another day has its date", () => {
  const now = new Date(2026, 11, 31, 17, 20);
  assert.equal(momentWords(new Date(2026, 11, 31, 14, 5).getTime(), now), "14:05");
  assert.equal(momentWords(new Date(2026, 11, 30, 9, 5).getTime(), now), "30 декември, 09:05");
});

let pages, asked, answers;
before(async () => {
  asked = [];
  const invoke = (name, given) => (asked.push([name, given]), answers[name]?.(given) ?? Promise.resolve(null));
  globalThis.window = { __TAURI_INTERNALS__: { invoke } };
  pages = await openPages(join(import.meta.dirname, ".."), {});
});
after(async () => {
  await pages?.close();
  delete globalThis.window;
});

test("the program hears of the user when they come, once a minute while they work, and when they go", async (t) => {
  t.mock.timers.enable({ apis: ["Date"], now: 1_000_000 });
  answers = {
    visit_project: ({ project }) => Promise.resolve(project === 7 ? told({ since: 1, to: 2 }) : null),
    files_missed: () => Promise.resolve({ files: 4, more: false, commits: 0 }),
  };
  const { missed } = await pages.load("lib/missed.svelte.ts");
  const visits = () => asked.filter(([name]) => name === "visit_project").length;
  missed.come(5);
  missed.touched(5);
  assert.equal(visits(), 1);
  t.mock.timers.setTime(1_000_000 + 60_000);
  missed.touched(5);
  missed.touched(5);
  assert.equal(visits(), 2);
  missed.leave(5);
  assert.equal(visits(), 3, "just touched: the hour is written");
  t.mock.timers.setTime(1_000_000 + 10 * 60_000);
  missed.leave(5);
  assert.equal(visits(), 3, "they were away already");
  await new Promise(setImmediate);
  assert.equal(missed.lines.size, 0);

  missed.come(7);
  await new Promise(setImmediate);
  await new Promise(setImmediate);
  assert.deepEqual(asked.at(-1), ["files_missed", { project: 7, since: 1, to: 2 }]);
  assert.equal(missed.lines.get(7).files.files, 4);
  missed.drop(7);
  assert.equal(missed.lines.size, 0);
});

test("the last place where they did something is asked once, and what they do now stands before it", async () => {
  asked = [];
  let answer;
  answers = {
    visit_project: () => Promise.resolve(told()),
    files_missed: () => Promise.resolve({ files: 0, more: false, commits: 0 }),
    last_work: () => new Promise((done) => (answer = done)),
  };
  const settle = () => new Promise((done) => setImmediate(() => setImmediate(done)));
  const { missed } = await pages.load("lib/missed.svelte.ts");
  missed.come(11);
  await settle();
  answer({ file: "a.md" });
  await settle();
  assert.deepEqual(missed.last.get(11), { file: "a.md" });
  missed.come(12);
  await settle();
  missed.did(12, { session: 3 });
  answer({ file: "a.md" });
  await settle();
  assert.deepEqual(missed.last.get(12), { session: 3 });
  missed.did(12, { session: 3 });
  assert.deepEqual(asked.filter(([name]) => name === "keep_last_work"), [["keep_last_work", { project: 12, work: { session: 3 } }]], "written once");
});
