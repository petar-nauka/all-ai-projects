// One press is one start, however many times it was asked: node --test scripts/first.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { join } from "node:path";
import { test } from "node:test";

const source = readFileSync(join(import.meta.dirname, "../src/lib/first.svelte.ts"), "utf8").replace("$state(false)", "false");
const { First, LATE_AFTER } = await import(`data:text/javascript,${encodeURIComponent(stripTypeScriptTypes(source, { mode: "transform" }))}`);

const settle = () => new Promise((r) => setImmediate(r));
/** A question whose answers come when the test says; every asking is one more in `asked`. */
function held() {
  const asked = [];
  const starts = [];
  const one = new First((again, over) => new Promise((give, fail) => asked.push({ again, over, give, fail })));
  void one.answer.then((answer) => starts.push(answer), (why) => starts.push(`no: ${why}`));
  return { one, asked, starts };
}

test("without an answer it is said after 15 seconds, and nothing is asked again by itself", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { one, asked, starts } = held();
  t.mock.timers.tick(LATE_AFTER - 1);
  assert.equal(one.late, false);
  t.mock.timers.tick(1);
  assert.equal(one.late, true);
  t.mock.timers.tick(LATE_AFTER * 20);
  assert.deepEqual([LATE_AFTER, asked.length, starts], [15000, 1, []]);
});

test("asked again, and both answers come: one start, by the one that was first", async () => {
  for (const order of [[0, 1], [1, 0]]) {
    const { one, asked, starts } = held();
    one.again();
    assert.deepEqual(asked.map((a) => a.again), [false, true]);
    asked[order[0]].give(order[0]);
    await settle();
    // The other one asks before each of its steps whether it still counts.
    assert.equal(asked[order[1]].over(), true);
    asked[order[1]].give(order[1]);
    await settle();
    assert.deepEqual(starts, [order[0]]);
  }
});

test("a refusal is an answer too, and a start that comes after it is none", async () => {
  const { one, asked, starts } = held();
  one.again();
  asked[0].fail("отказано");
  await settle();
  asked[1].give("start");
  await settle();
  assert.deepEqual(starts, ["no: отказано"]);
});

test("the 15 seconds begin anew with each asking, and end with the answer", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { one, asked } = held();
  t.mock.timers.tick(LATE_AFTER);
  one.again();
  assert.equal(one.late, false);
  t.mock.timers.tick(LATE_AFTER);
  assert.equal(one.late, true);
  asked[1].give(1);
  await settle();
  assert.equal(one.late, false);
  t.mock.timers.tick(LATE_AFTER);
  one.again();
  assert.deepEqual([one.late, asked.length], [false, 2]);
});
