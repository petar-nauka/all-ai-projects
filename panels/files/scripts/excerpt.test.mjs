// What is written for a session from a marked part of a text.
import assert from "node:assert/strict";
import { test } from "node:test";
import { EditorState } from "@codemirror/state";
import { excerpt } from "../src/excerpt.ts";

const doc = "първи\nвтори с ѝ, „кавички“ и №\nтрети\n\nпети";
const marked = (text, from, to) => EditorState.create({ doc: text, selection: { anchor: from, head: to } });
/** The part between two pieces of the text, both included. */
const between = (first, last) => marked(doc, doc.indexOf(first), doc.indexOf(last) + last.length);

test("the path, the lines and the marked text, as they are", () => {
  assert.deepEqual(excerpt("Статии/Водород №1.md", between("втори", "трети")), {
    text: "Файл: Статии/Водород №1.md\nРедове: 2–3\n\nвтори с ѝ, „кавички“ и №\nтрети",
    dropped: 0,
  });
});

test("a part of one line is that line, also when it was marked backwards", () => {
  const at = doc.indexOf("кавички");
  assert.equal(excerpt("а.md", marked(doc, at + 7, at)).text, "Файл: а.md\nРед: 2\n\nкавички");
});

test("a line whose beginning only is reached is not counted", () => {
  assert.equal(excerpt("а.md", between("първи", "и №\n")).text, "Файл: а.md\nРедове: 1–2\n\nпърви\nвтори с ѝ, „кавички“ и №\n");
  assert.equal(excerpt("а.md", marked(doc, 0, 6)).text, "Файл: а.md\nРед: 1\n\nпърви\n");
});

test("signs that would command a terminal are taken out and counted", () => {
  const text = "а\u001b[201~\u0003б\tв\u009bг\u007f\nд";
  assert.deepEqual(excerpt("а.md", marked(text, 0, text.length)), { text: "Файл: а.md\nРедове: 1–2\n\nа[201~б\tвг\nд", dropped: 4 });
});

test("nothing marked, nothing to send", () => {
  assert.equal(excerpt("а.md", marked(doc, 3, 3)), null);
});
