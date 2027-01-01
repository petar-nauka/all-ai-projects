// What a proposal of a session becomes, without a window: `npm test`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { EditorState, Text } from "@codemirror/state";
import { applied, passage, received } from "../src/proposal.ts";

const doc = Text.of(["едно", "две", "три", "две", ""]);
const marked = (anchor, head) => passage(EditorState.create({ doc, selection: { anchor, head } }));
const offer = (given) => received({ path: "а.md", by: "Статия", ...given });

test("a marked part is known by its line, its place on it and its exact text", () => {
  assert.deepEqual(marked(6, 8), { line: 2, column: 1, text: "ве" });
  assert.deepEqual(marked(8, 6), { line: 2, column: 1, text: "ве" });
});

test("lines that are marked whole go without the last new line", () => {
  assert.deepEqual(marked(5, 9), { line: 2, column: 0, text: "две" });
  assert.deepEqual(marked(4, 5), { line: 1, column: 4, text: "\n" });
});

test("a proposal comes in place of its passage and of nothing else", () => {
  const instead = marked(5, 8);
  assert.equal(applied(doc, offer({ text: "ДВЕ\nи половина", instead })).toString(), "едно\nДВЕ\nи половина\nтри\nдве\n");
  assert.equal(applied(doc, offer({ text: "", instead })).toString(), "едно\n\nтри\nдве\n");
});

test("a passage that is not where it was is not looked for", () => {
  const instead = marked(5, 8);
  // The same words stand on line 4 too, and after a line was added on line 3.
  for (const lines of [["нов", "едно", "две", "три", "две"], ["едно", "дв", "две"], ["едно"], [""], ["едно", "две"].reverse()])
    assert.equal(applied(Text.of(lines), offer({ text: "ДВЕ", instead })), null, lines.join("|"));
  assert.equal(applied(doc, offer({ text: "ДВЕ", instead: { line: 0, column: 0, text: "" } })), null);
  assert.equal(applied(doc, offer({ text: "ДВЕ", instead: { line: 5, column: 3, text: "" } })), null);
});

test("a proposal for the whole file", () => {
  assert.equal(applied(doc, offer({ text: "друго" })).toString(), "друго");
  assert.equal(applied(doc, offer({ text: "друго", original: "едно\r\nдве\r\nтри\r\nдве\r\n" })).toString(), "друго");
  assert.equal(applied(doc, offer({ text: "друго", original: "едно" })), null);
});

test("the ends of lines become those of the editor, and hidden signs are left out and counted", () => {
  const got = offer({ text: "а\r\nб\rв\u001b[201~\u0007\tг", instead: { line: 1, column: 0, text: "x\r\ny" } });
  assert.deepEqual([got.text, got.dropped, got.instead.text], ["а\nб\nв[201~\tг", 2, "x\ny"]);
});
