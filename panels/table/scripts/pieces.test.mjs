import assert from "node:assert/strict";
import { test } from "node:test";
import { pieces } from "../src/blocks.ts";

const marks = (text, added) => pieces(text, added).map((p) => [p.text, p.added]);

test("a text without a new line is one piece", () => {
  assert.deepEqual(marks("а\n\nб", []), [["а\n\nб", false]]);
});
test("only the paragraph with the new line is new", () => {
  assert.deepEqual(marks("а\n\nб\nв\n\nг", [[3, 4]]), [["а\n", false], ["б\nв\n", true], ["г", false]]);
});
test("a block of code is never cut", () => {
  const code = "```\nа\n\n~~~\n\nб\n```";
  assert.deepEqual(marks(`${code}\n\nкрай`, [[5, 6]]), [[`${code}\n`, true], ["край", false]]);
});
test("a block of code that is not closed goes to the end", () => {
  assert.deepEqual(marks("```\nа\n\nб", [[3, 4]]), [["```\nа\n\nб", true]]);
});
test("new empty lines alone are nothing new", () => {
  assert.deepEqual(marks("а\n\n\nб", [[1, 3]]), [["а\n\n\nб", false]]);
});
test("more empty lines do not part what is new", () => {
  assert.deepEqual(marks("а\n\n\n\nб", [[0, 1], [4, 5]]), [["а\n\n\n\nб", true]]);
});
test("no line is lost", () => {
  const text = "а\n\n\n- б\n\n- в\n\n    г\n\n";
  assert.equal(pieces(text, [[3, 4]]).map((p) => p.text).join("\n"), text);
});
