// The words of a search in a text that is on the page: which letters are marked, and which of several
// equal places is the one that was found.
import assert from "node:assert/strict";
import { test } from "node:test";
import { foundIn, here, reach, wordsOf } from "../src/said.ts";

const marked = (text, typed) => foundIn(text, wordsOf(typed)).map(([from, to]) => text.slice(from, to));
/** A passage as the Rust side gives it: the words that were found stand between brackets. */
const parts = (passage) => passage.split(/(\[[^\]]*\])/).filter(Boolean).map((one) => (one.startsWith("[") ? [one.slice(1, -1), true] : [one, false]));
const place = (text, typed, passage) => here(text, foundIn(text, wordsOf(typed)), parts(passage));

test("letter case hides nothing, also of Bulgarian letters", () => {
  assert.deepEqual(marked("Преходът е ЪГЪЛ, а ѝ", "ПРЕХОД ъгъл Ѝ"), ["Преход", "ЪГЪЛ", "ѝ"]);
  // One letter that becomes two when it is small.
  assert.deepEqual(marked("ab İİ Рила cd", "рила"), ["Рила"]);
  assert.deepEqual(marked("👨‍👩‍👧 Рила", "рила"), ["Рила"]);
  assert.deepEqual(marked("Рила", ""), []);
});

test("a word inside another, or beside it, is one mark", () => {
  assert.deepEqual(marked("подреждане", "ред подреждане"), ["подреждане"]);
  assert.deepEqual(marked("рила рила", "рила"), ["рила", "рила"]);
  assert.deepEqual(marked("абвг", "аб вг"), ["абвг"]);
});

test("of several equal words it is the one with the same words round it", () => {
  const text = "Рила на изток. Рила на запад. Рила на север.";
  assert.deepEqual(place(text, "рила", "изток. [Рила] на запад"), [1, 2]);
  assert.deepEqual(place(text, "рила", "[Рила] на север."), [2, 3]);
  assert.deepEqual(place(text, "рила запад", "изток. [Рила] на [запад]. [Рила] на север"), [1, 4]);
});

test("the signs of Markdown, which the page does not show, change nothing of that", () => {
  const text = "Първо Рила.\nПосле Рила и хижата.\nНакрая Рила.";
  assert.deepEqual(place(text, "рила", "1. **После** [Рила] и хижата(https://x)"), [1, 2]);
  assert.deepEqual(place("нищо", "рила", "[Рила]"), null);
});

test("as much is drawn round a place as is read at once", () => {
  const entries = Array.from({ length: 100 }, () => ({ kind: "did", what: "plan", text: "а".repeat(1_000) }));
  const [from, to] = reach(entries, 50);
  assert.ok(from > 20 && from < 45 && to > 55 && to < 80, `${from} ${to}`);
  assert.deepEqual(reach(entries, 0)[0], 0);
  assert.deepEqual(reach(entries, 99)[1], 100);
  assert.deepEqual(reach([{ kind: "answer", text: "а".repeat(1_000_000) }], 0), [0, 1]);
});
