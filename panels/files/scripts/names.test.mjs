// What becomes of a typed name, without a window.
import assert from "node:assert/strict";
import { test } from "node:test";
import { oneEnding, refusal } from "../src/names.ts";

/** Typed letter by letter before the ending that the field keeps. */
function typed(words, kept) {
  let [value, caret] = [kept, 0];
  for (const letter of words) {
    value = value.slice(0, caret) + letter + value.slice(caret);
    value = oneEnding(value, ++caret, kept);
  }
  return value;
}

test("a file keeps one ending", () => {
  for (const [words, name] of [
    ["нова бележка", "нова бележка.md"],
    ["нова бележка.md", "нова бележка.md"],
    ["данни.txt", "данни.txt"],
    ["стр.html", "стр.html"],
    ["Версия 2.0", "Версия 2.0.md"],
    ["проф. Иванов", "проф. Иванов.md"],
    ["а.б", "а.б.md"],
    ["архив.tar.gz", "архив.tar.gz"],
  ])
    assert.equal(typed(words, ".md"), name);
  assert.equal(typed("друга.md", ".txt"), "друга.md");
  assert.equal(typed("проект.old", ""), "проект.old");
});

test("pasted whole, or written after the ending", () => {
  assert.equal(oneEnding("нова.md.md", 7, ".md"), "нова.md");
  assert.equal(oneEnding("нова.txt.md", 11, ".md"), "нова.txt.md");
  assert.equal(oneEnding("нова.md", 7, ".md"), "нова.md");
  assert.equal(oneEnding(".md.md", 3, ".md"), ".md.md");
});

test("a name that Windows refuses is said in words", () => {
  for (const name of ["", "  ", "а/б", "..\\вън", "а:б", "какво?", "а\tб", "край.", "край ", "CON", "nul.txt", "Com1.md", "lpt².x", "а".repeat(256)]) assert.ok(refusal(name), name);
  for (const name of ["а.md", ".gitignore", "Бележка „ѝ“ № 5.md", "конзола", "con-1.md", "common.txt", "а".repeat(255)]) assert.equal(refusal(name), null, name);
});
