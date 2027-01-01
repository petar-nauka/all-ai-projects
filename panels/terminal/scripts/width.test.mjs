// The change of size without a window: what the console of Windows 10.0.26300 wrote is played again
// to xterm.js. `width.recorded.json` holds it: pieces of output, and the sizes the console was told
// between them. The numbered lines in it are made up.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import xterm from "@xterm/xterm";
import { Sizes } from "../src/width.ts";

const recorded = JSON.parse(readFileSync(join(import.meta.dirname, "width.recorded.json"), "utf8"));
const START = { cols: 60, rows: 12 };

/** The numbers of the lines, from the oldest to the newest, wrapped ones as one. */
function numbers(term) {
  const buffer = term.buffer.normal;
  const lines = [];
  for (let y = 0; y < buffer.length; y++) {
    const row = buffer.getLine(y);
    const text = row.translateToString(true);
    if (row.isWrapped && lines.length) lines[lines.length - 1] += text;
    else lines.push(text);
  }
  return (lines.join("\n").match(/n\d+:/g) ?? []).map((n) => Number(n.slice(1, -1)));
}
const upTo = (count) => Array.from({ length: count }, (_, i) => i + 1);
const terminal = () => new xterm.Terminal({ ...START, scrollback: 5000, allowProposedApi: true, windowsPty: { backend: "conpty" } });
const written = (sizes) => new Promise((done) => sizes.write("", done));

/** `cut` is the length of the pieces in which the output comes. */
async function play(events, cut = Infinity) {
  const term = terminal();
  const told = [];
  const sizes = new Sizes(term, ({ cols, rows }) => told.push([cols, rows]), () => {});
  const asked = [];
  for (const event of events) {
    if (typeof event !== "string") {
      await written(sizes);
      asked.push(event);
      sizes.want({ cols: event[0], rows: event[1] });
      continue;
    }
    const bytes = new TextEncoder().encode(event);
    for (let at = 0; at < bytes.length; at += cut) sizes.write(bytes.subarray(at, at + cut));
  }
  await written(sizes);
  await sizes.forget();
  assert.deepEqual(told, asked, "the console hears of each size once");
  assert.deepEqual([term.cols, term.rows], asked.at(-1), "and the terminal has the last one");
  return term;
}

for (const { what, lines, events } of recorded) {
  test(`${what}: every line once, in order`, async () => assert.deepEqual(numbers(await play(events)), upTo(lines)));
  test(`${what}: the same when the output comes in pieces of seven bytes`, async () =>
    assert.deepEqual(numbers(await play(events, 7)), upTo(lines)));
}

test("the records hold the fault: xterm.js alone loses lines or shows them twice", async () => {
  for (const { what, lines, events } of recorded) {
    const term = terminal();
    for (const event of events)
      if (typeof event === "string") await new Promise((done) => term.write(event, done));
      else term.resize(...event);
    assert.notDeepEqual(numbers(term), upTo(lines), what);
  }
});

test("a console that does not answer: the size is taken, and nothing is lost", async () => {
  const term = terminal();
  const text = upTo(40).map((n) => `n${n}: ${"ю".repeat((n % 5) * 25)}`).join("\r\n");
  const sizes = new Sizes(term, () => {}, () => sizes.now());
  sizes.write(new TextEncoder().encode(`${text}\x1b[`));
  sizes.want({ cols: 100, rows: 9 });
  await new Promise((done) => term.onResize(done));
  sizes.write(new TextEncoder().encode("1mкрай"));
  await written(sizes);
  assert.deepEqual([term.cols, term.rows], [100, 9]);
  assert.deepEqual(numbers(term), upTo(40));
  assert.match(term.buffer.normal.getLine(term.buffer.normal.length - 1).translateToString(true), /^n40:край$|край$/);
  await sizes.forget();
});

test("of sizes that come while the console has not answered only the last is told", async () => {
  const term = terminal();
  const told = [];
  const sizes = new Sizes(term, (size) => told.push(size.cols), () => {});
  const draws = "\x1b[?25l\x1b[H\x1b[K\x1b[?25h";
  for (const cols of [70, 80, 90]) sizes.want({ cols, rows: 12 });
  sizes.write(new TextEncoder().encode(draws));
  await written(sizes);
  await written(sizes);
  assert.deepEqual([told, term.cols], [[70, 90], 70]);
  sizes.write(new TextEncoder().encode(draws));
  await written(sizes);
  assert.equal(term.cols, 90);
  await sizes.forget();
});

for (const where of ["at the beginning of a line", "in the middle of a wrapped line"])
  test(`one who reads above, ${where}, stays at that line`, async () => {
    const { events } = recorded[0];
    const at = events.findLastIndex((event) => typeof event !== "string");
    const term = await play(events.slice(0, at));
    const buffer = term.buffer.normal;
    /** The number of the line of which a row is a part. */
    const line = (y) => {
      while (buffer.getLine(y).isWrapped) y--;
      return /^n\d+:/.exec(buffer.getLine(y).translateToString(true))?.[0];
    };
    const wrapped = where.includes("wrapped");
    term.scrollLines(-20);
    while (!line(buffer.viewportY) || buffer.getLine(buffer.viewportY).isWrapped !== wrapped) term.scrollLines(-1);
    const read = line(buffer.viewportY);
    const sizes = new Sizes(term, () => {}, () => {});
    for (const cols of [events[at][0], 110]) {
      sizes.want({ cols, rows: events[at][1] });
      sizes.write(new TextEncoder().encode(events[at + 1]));
      await written(sizes);
      assert.deepEqual([term.cols, line(buffer.viewportY)], [cols, read]);
    }
    await sizes.forget();
  });
