import assert from "node:assert/strict";
import test from "node:test";
import { landing, moved, pull, stepTo } from "../src/place.ts";

/** Ten points each, side by side. */
const row = (names) => [...names].map((id, i) => ({ id, from: i * 10, to: i * 10 + 10 }));
const stays = (...all) => (id) => all.includes(id);

test("moved: the item stands at the place, the others keep their order", () => {
  assert.deepEqual(moved([..."abcd"], "a", 2).join(""), "bcad");
  assert.deepEqual(moved([..."abcd"], "d", 0).join(""), "dabc");
  assert.deepEqual(moved([..."abcd"], "b", 1).join(""), "abcd");
});

test("moved: an item that is not there, and a place out of the row", () => {
  assert.deepEqual(moved([..."abc"], "x", 1).join(""), "abc");
  assert.deepEqual(moved([..."abc"], "a", 9).join(""), "bca");
  assert.deepEqual(moved([..."abc"], "c", -3).join(""), "cab");
});

test("landing: past the middle of another, and not before", () => {
  assert.equal(landing(row("abcd"), "a", 14), null);
  assert.deepEqual(landing(row("abcd"), "a", 16), { to: 1, mark: 20 });
  assert.deepEqual(landing(row("abcd"), "a", 99), { to: 3, mark: 40 });
  assert.deepEqual(landing(row("abcd"), "d", 24), { to: 2, mark: 20 });
  assert.deepEqual(landing(row("abcd"), "d", -5), { to: 0, mark: 0 });
});

test("landing: over itself nothing changes, and there is no mark", () => {
  for (const at of [16, 20, 24]) assert.equal(landing(row("abcd"), "b", at), null);
});

test("landing: what the mark says is what the order becomes", () => {
  const all = row("abcdef");
  for (const { id } of all)
    for (let at = -3; at < 65; at++) {
      const where = landing(all, id, at);
      if (!where) continue;
      const now = moved(all.map((one) => one.id), id, where.to);
      const next = now[where.to + 1];
      const before = now[where.to - 1];
      const edge = next ? all.find((one) => one.id === next).from : 60;
      assert.equal(where.mark, edge, `${id} at ${at}`);
      assert.ok(!before || all.find((one) => one.id === before).to === where.mark);
    }
});

test("landing: with a space between the items the mark is in the middle of it", () => {
  const apart = [..."abc"].map((id, i) => ({ id, from: i * 14, to: i * 14 + 10 }));
  assert.deepEqual(landing(apart, "a", 20), { to: 1, mark: 26 });
  assert.deepEqual(landing(apart, "c", 15), { to: 1, mark: 12 });
  assert.deepEqual(landing(apart, "c", 0), { to: 0, mark: 0 });
});

test("an item that stays is not moved, and nothing lands before one that stands first", () => {
  assert.equal(landing(row("Xabc"), "X", 35, stays("X")), null);
  assert.deepEqual(landing(row("Xabc"), "c", 1, stays("X")), { to: 1, mark: 10 });
  assert.equal(stepTo([..."Xabc"], "X", 1, stays("X")), null);
  assert.equal(stepTo([..."Xabc"], "a", -1, stays("X")), null);
});

test("one that stays in the middle keeps its place: the others move on their side of it", () => {
  assert.deepEqual(landing(row("abXcd"), "a", 45, stays("X")), { to: 1, mark: 20 });
  assert.deepEqual(landing(row("abXcd"), "d", 1, stays("X")), { to: 3, mark: 30 });
  assert.equal(stepTo([..."abXcd"], "b", 1, stays("X")), null);
});

test("a step by a key goes one place, and stops at the ends", () => {
  assert.equal(stepTo([..."abc"], "b", 1), 2);
  assert.equal(stepTo([..."abc"], "b", -1), 0);
  assert.equal(stepTo([..."abc"], "c", 1), null);
  assert.equal(stepTo([..."abc"], "a", -1), null);
  assert.equal(stepTo([..."abc"], "x", 1), null);
});

test("an empty row, and one with a single item", () => {
  assert.equal(landing([], "a", 5), null);
  assert.equal(landing(row("a"), "a", 90), null);
});

test("the row goes on only near its ends, faster nearer to them, and no faster than all", () => {
  assert.equal(pull(500, 0, 1000), 0);
  assert.ok(pull(990, 0, 1000) > pull(970, 0, 1000) && pull(970, 0, 1000) > 0);
  assert.ok(pull(10, 0, 1000) < 0);
  assert.equal(pull(1400, 0, 1000), 1);
  assert.equal(pull(-400, 0, 1000), -1);
});

test("in a row narrower than the two ends together there is still a middle that rests", () => {
  assert.equal(pull(25, 0, 50), 0);
  assert.ok(pull(48, 0, 50) > 0 && pull(2, 0, 50) < 0);
});
