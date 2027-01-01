// What is marked in a part of a file before it goes to a session. The rules and the words are those
// of the tasks panel, which has their own tests; here is what a part of a file makes of them.
import assert from "node:assert/strict";
import { test } from "node:test";
import { EditorState } from "@codemirror/state";
import { look } from "../../tasks/src/marks.ts";
import { withMarks } from "../../tasks/src/words.ts";
import { excerpt } from "../src/excerpt.ts";

/** What stands in the window when the whole of a file is marked. */
const offered = (text, path = "Статии/а.md") => excerpt(path, EditorState.create({ doc: text, selection: { anchor: 0, head: text.length } })).text;
const marks = (text, program) => look(text, program).marks.map((m) => `${m.kind} ${m.text} ${m.line}`);
const C = "Claude Code";
const X = "Codex";

test("a command at the start of the part is not at the start of what goes: the name of the file is", () => {
  assert.deepEqual(marks(offered("/clear сега"), C), ["lineSkill /clear 4"]);
  assert.deepEqual(marks(offered("!del а"), C), ["line !del а 4"]);
  assert.deepEqual(marks(offered("/new\n!del а"), X), []);
});

test("without the lines of the panel it is", () => {
  assert.deepEqual(marks("/clear сега", C), ["command /clear 1"]);
  assert.deepEqual(marks("!del а", X), ["shell !del а 1"]);
});

test("a command later, and a file", () => {
  assert.deepEqual(marks(offered("Първо\nпосле /review и @docs/план.md."), C), ["skill /review 5", "file @docs/план.md 5"]);
});

test("a name with $ is a skill for Codex and nothing for Claude Code", () => {
  const text = offered("пусни $deploy-x");
  assert.deepEqual(marks(text, X), ["codexSkill $deploy-x 4"]);
  assert.deepEqual(marks(text, C), []);
});

test("a sign that hides inside a command hides neither the command nor itself", () => {
  const text = offered("виж\n/re\u200bview");
  assert.deepEqual(marks(text, C), ["lineSkill /review 5"]);
  assert.equal(look(text, C).signs, 1);
});

test("nothing to mark", () => {
  for (const program of [C, X, ""]) assert.deepEqual([marks(offered("Тя ѝ каза: „№ 5“.\n- точка\n"), program), look(offered("а"), program).signs], [[], 0]);
});

test("the name of the file is a part of what goes", () => {
  assert.deepEqual(marks(offered("текст", "Статии/за @docs.md"), C), ["file @docs.md 1"]);
});

test("without a program what either would read is marked, and nothing is said to be known", () => {
  const { marks: all } = look(offered("/review @docs/а.md $deploy"), "");
  assert.deepEqual(all.map((m) => [m.kind, m.known, m.text]), [["other", false, "/review"], ["other", false, "@docs/а.md"], ["other", false, "$deploy"]]);
});

test("the pieces that are drawn make up the text, letter for letter", () => {
  const text = offered("а /re\u200bview @б\u202e $x\u2028 !в\n\n\t/г\u{e0041} край ");
  for (const program of [C, X, ""]) assert.equal(look(text, program).pieces.map((p) => p.text).join(""), text);
});

test("the button says how many places and signs there are", () => {
  assert.equal(withMarks("Изпрати", 0, 0), "Изпрати");
  assert.equal(withMarks("Изпрати", 2, 0), "Изпрати с 2 отбелязани места");
  assert.equal(withMarks("Изпрати", 1, 1), "Изпрати с 1 отбелязано място и 1 скрит знак");
});
