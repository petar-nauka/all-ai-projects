// The letters and the rows that a look asks of a terminal, as the numbers that xterm.js takes.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { LETTERS, lettersOf } from "../src/letters.ts";

/** What xterm.js 6.0 makes of them: `DomRenderer._updateDimensions`, in the points of the screen. */
const drawn = (high, ratio, { lineHeight }) => Math.floor(Math.ceil(high * ratio) * lineHeight);
/** The height of the letters of Cascadia Mono, by its own file: 2380 of 2048 parts. */
const own = (size) => (size * 2380) / 2048;
const names = (given) => (name) => given[name] ?? "";

test("a look that says nothing leaves the terminal as it was", () => {
  assert.deepEqual(lettersOf(names({}), own, 1), { fontSize: 14, lineHeight: 1 });
  assert.deepEqual(LETTERS, { fontSize: 14, lineHeight: 1 });
});

test("what cannot be read is as nothing said", () => {
  for (const bad of ["", " ", "initial", "large", "0px", "-3px", "1.2em"])
    assert.deepEqual(lettersOf(names({ "--f-terminal-letters": bad, "--f-terminal-row": bad }), own, 1), { fontSize: 14, lineHeight: 1 }, bad);
});

test("the size of the letters is taken as it is written", () => {
  assert.equal(lettersOf(names({ "--f-terminal-letters": " 12.5px" }), own, 1).fontSize, 12.5);
});

test("a row is as high as the look says, to the point of the screen, at every size of Windows", () => {
  for (const ratio of [1, 1.25, 1.5, 1.75, 2, 2.25, 2.5, 3])
    for (const [size, row] of [[12.5, 18], [13, 20], [12, 18], [14, 20], [13, 17]]) {
      const said = lettersOf(names({ "--f-terminal-letters": `${size}px`, "--f-terminal-row": `${row}px` }), own, ratio);
      assert.equal(drawn(own(size), ratio, said), Math.round(row * ratio), `${size}/${row} at ${ratio}`);
    }
});

test("the user's half points are added to the letters of each look, and the rows grow with them", () => {
  const more = { "--terminal-letters-more": "1.5px" };
  assert.deepEqual(lettersOf(names(more), own, 1), { fontSize: 15.5, lineHeight: 1 });
  assert.equal(lettersOf(names({ "--terminal-letters-more": "-0.5px" }), own, 1).fontSize, 13.5);
  const look = { "--f-terminal-letters": "12.5px", "--f-terminal-row": "18px" };
  const larger = lettersOf(names({ ...look, "--terminal-letters-more": "12.5px" }), own, 1);
  assert.deepEqual([larger.fontSize, drawn(own(25), 1, larger)], [25, 36]);
});

test("a row is never lower than its letters: xterm.js refuses less than 1", () => {
  assert.equal(lettersOf(names({ "--f-terminal-row": "10px" }), own, 1).lineHeight, 1);
});

test("in every look the letters and the rows can be read, and the frame of a program stays whole", () => {
  // The upright line of a frame in Cascadia Mono, from its lower to its upper end: -891 to 2309 of 2048.
  const line = (2309 + 891) / 2048;
  const folder = join(import.meta.dirname, "../../../theme/looks/panels/terminal");
  const files = readdirSync(folder).filter((file) => file.endsWith(".css"));
  assert.equal(files.length, 7);
  for (const file of files) {
    const css = readFileSync(join(folder, file), "utf8");
    const said = lettersOf((name) => new RegExp(`${name}:([^;]+);`).exec(css)?.[1] ?? "", own, 1);
    assert.notDeepEqual(said, LETTERS, `${file}: xterm.js would get nothing from it`);
    for (const ratio of [1, 1.25, 1.5, 1.75, 2, 3]) {
      const { fontSize, lineHeight } = lettersOf((name) => new RegExp(`${name}:([^;]+);`).exec(css)?.[1] ?? "", own, ratio);
      const row = drawn(own(fontSize), ratio, { lineHeight }) / ratio;
      assert.ok(row <= fontSize * line, `${file} at ${ratio}: a row of ${row} with letters of ${fontSize} breaks the frame`);
    }
  }
});
