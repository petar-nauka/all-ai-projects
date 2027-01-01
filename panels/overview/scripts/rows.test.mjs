import assert from "node:assert/strict";
import test from "node:test";
import { sessionsOf, settle } from "../src/rows.ts";

const row = (key, group, session, more = {}) => ({ key, group, where: { project: 1, session, task: null }, ...more });
const at = (rows) => {
  const { top, works } = sessionsOf(rows);
  return { top: top.map((one) => one.where.session), works: works.map((one) => one.where.session) };
};

test("who needs him stands on top, in the order of the overview; who works stands below", () => {
  const rows = [row("s3", "waits", 3), row("s7", "failed", 7), row("s1", "works", 1), row("s2", "works", 2), row("s9", "review", 9)];
  assert.deepEqual(at(rows), { top: [3, 7, 9], works: [1, 2] });
});

test("a session has one row: the first that needs him", () => {
  const rows = [row("s3", "waits", 3), row("t5", "failed", 3), row("s1", "works", 1), row("t4", "review", 1), row("t6", "review", 1)];
  assert.deepEqual(at(rows), { top: [3, 1], works: [] });
  assert.deepEqual(sessionsOf(rows).top.map((one) => one.key), ["s3", "t4"]);
});

test("nothing gives nothing", () => assert.deepEqual(at([]), { top: [], works: [] }));

const was = { top: [3, 7], works: [1, 2] };

test("while nobody is in the part it is as it should be", () => {
  const now = { top: [1, 7], works: [2, 3] };
  assert.deepEqual(settle(was, now, false, true), now);
});

test("while he is in it every row that he sees keeps its place, and a new one comes after them", () => {
  // 3 was answered, 5 begins to wait before 7, 8 begins to work.
  assert.deepEqual(settle(was, { top: [5, 7], works: [1, 2, 3, 8] }, true, true), { top: [3, 7, 5], works: [1, 2, 8] });
});

test("one that he sees among those that work and that asks stays where it is until he leaves", () => {
  const now = { top: [1, 3, 7], works: [2] };
  assert.deepEqual(settle(was, now, true, true), was);
  assert.deepEqual(settle(was, now, false, true), now);
});

test("one that asks and that he does not see, because they are folded, comes up at once", () => {
  assert.deepEqual(settle(was, { top: [1, 3, 7], works: [2] }, true, false), { top: [3, 7, 1], works: [2] });
});

test("a session never stands twice, whatever happens while he is in the part", () => {
  let places = { top: [], works: [] };
  let n = 7;
  const next = (most) => (n = (n * 16807) % 2147483647) % most;
  for (let turn = 0; turn < 3000; turn++) {
    const all = [...Array(12).keys()].sort(() => next(3) - 1);
    const top = all.slice(0, next(6));
    const works = all.slice(6, 6 + next(6));
    places = settle(places, { top, works }, next(4) > 0, next(2) > 0);
    const drawn = [...places.top, ...places.works];
    assert.equal(new Set(drawn).size, drawn.length);
    for (const one of [...top, ...works]) assert.ok(drawn.includes(one));
  }
});
