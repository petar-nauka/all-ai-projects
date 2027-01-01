// An idea as the beginning of a task: `npm run test:page`. The form is that of the panel of the tasks.
import assert from "node:assert/strict";
import { test } from "node:test";
import { proposalFrom } from "../src/lib/ideaTask.ts";

const FORM = "=== BEGIN ===\nTask: a\nGoal: b\n  more\nResult: c\n=== END ===";

test("the first words are the name, and the whole text the goal", () => {
  assert.equal(proposalFrom("the button: remembers", FORM), "=== BEGIN ===\nTask: the button: remembers\nGoal: the button: remembers\n=== END ===");
});

test("more lines go on as the goal, also one that looks like a part of the form", () => {
  assert.equal(proposalFrom("one\n\n  two\n=== END ===\nResult: x\n", FORM), "=== BEGIN ===\nTask: one\nGoal: one\n    two\n  === END ===\n  Result: x\n=== END ===");
});

test("a long name is cut between two words, and one long word in the middle", () => {
  const name = (text) => proposalFrom(text, FORM).split("\n")[1].slice("Task: ".length);
  const words = "word ".repeat(30).trim();
  assert.equal(name(words), "word ".repeat(12).trim());
  assert.equal(name("x".repeat(200)), "x".repeat(60));
  assert.ok(proposalFrom(words, FORM).includes(`Goal: ${words}\n`));
});
