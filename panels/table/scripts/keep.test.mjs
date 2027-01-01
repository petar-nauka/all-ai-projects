import assert from "node:assert/strict";
import { test } from "node:test";
import { Keeper } from "../src/keep.ts";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
/** Waits for the thing itself: on a busy computer a set time can be too short. */
async function until(what) {
  for (const last = Date.now() + 10_000; !what(); await sleep(5)) assert.ok(Date.now() < last, `never: ${what}`);
}
/** A disk that writes down what it got; `fails` refuses so many times. */
function disk(fails = 0) {
  const got = [];
  const write = async (what) => {
    await sleep(5);
    if (fails-- > 0) throw new Error("дискът е пълен");
    got.push(what);
  };
  return { got, write };
}

test("only the last of what was typed is written, a moment after it", async () => {
  const [k, d] = [new Keeper(20, ""), disk()];
  for (const text of ["а", "аб", "абв"]) k.told(text, d.write);
  assert.deepEqual(d.got, []);
  await until(() => d.got.length);
  assert.equal(await k.settled(), "");
  assert.deepEqual(d.got, ["абв"]);
});
test("what is typed and taken away again leaves nothing behind", async () => {
  const [k, d] = [new Keeper(20, ""), disk()];
  k.told("а", d.write);
  k.told("", d.write);
  await sleep(80);
  assert.deepEqual(d.got, []);
  assert.equal(await k.settled(), "");
});
test("a window that closes waits for no moment, and for the disk", async () => {
  const [k, d] = [new Keeper(10_000, ""), disk()];
  k.told("а", d.write);
  assert.equal(await k.settled(), "");
  assert.deepEqual(d.got, ["а"]);
});
test("two writings do not change places", async () => {
  const k = new Keeper(1, "");
  const got = [];
  let begun = false;
  k.told("а", async (x) => ((begun = true), await sleep(40), got.push(x)));
  await until(() => begun);
  k.told("б", async (x) => got.push(x));
  await k.settled();
  assert.deepEqual(got, ["а", "б"]);
});
test("what could not be written is said, and is tried once more at the closing", async () => {
  const [k, d] = [new Keeper(1, ""), disk(1)];
  const said = [];
  k.told("а", d.write, (why) => said.push(why));
  await until(() => said.length);
  assert.deepEqual([said, d.got], [["дискът е пълен"], []]);
  assert.equal(await k.settled(), "");
  assert.deepEqual([said, d.got], [["дискът е пълен", ""], ["а"]]);
});
test("and a disk that refuses again is told to the window", async () => {
  const [k, d] = [new Keeper(1, ""), disk(9)];
  k.told("а", d.write);
  assert.equal(await k.settled(), "дискът е пълен");
});
