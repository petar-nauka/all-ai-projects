// What is said when a session does not take a text: `npm test`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { refusal } from "../src/lib/hand.ts";

test("each refusal has words of its own, and a text that was taken has none", () => {
  assert.equal(refusal("pasted"), null);
  assert.equal(refusal("put"), null);
  assert.match(refusal("notUnderstood"), /не приема поставен текст/);
  assert.match(refusal("notRunning"), /не работи/);
});
