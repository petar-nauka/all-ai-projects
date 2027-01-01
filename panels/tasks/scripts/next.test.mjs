import assert from "node:assert/strict";
import test from "node:test";
import { nextOf } from "../src/next.ts";

const row = (state, group, more = {}) => ({ state, group, answered: false, ...more });

for (const [what, given, may, gaps, next, left = false, stale = false] of [
  ["it may start", row("Queued", "mayStart"), true, [], "hand-over"],
  ["it waits its turn, and there is a place", row("Queued", "queued"), true, [], "hand-over"],
  ["it waits its turn, and there is no place", row("Queued", "queued"), false, [], null],
  ["handed over: Enter is pressed in the session", row("Queued", "handed"), false, [], "go"],
  ["the session works", row("Working", "works"), false, [], null],
  ["the session asks", row("Waiting", "waits"), false, [], "go"],
  ["the session answered", row("Working", "works", { answered: true }), false, [], "result"],
  ["a result with everything", row("Review", "review"), false, [], "accept"],
  ["a result that he has not checked", row("Review", "review"), false, [{ Proof: 0 }], "prove"],
  ["a result without a text", row("Review", "review"), false, ["Text", { Proof: 0 }], "result"],
  ["the session works: there is no text yet, and that is no news", row("Working", "works"), false, ["Text", { Proof: 0 }], null],
  ["a result whose files were changed after his check", row("Review", "review"), false, [], "prove-again", false, true],
  ["done, and a file was changed after his check", row("Done", "done"), false, [], "prove-again", false, true],
  ["it goes again: what was changed is of the last time", row("Queued", "queued"), false, [], null, false, true],
  ["stopped, or interrupted at the close", row("Interrupted", "failed"), false, [], "again"],
  ["failed", row("Failed", "failed"), false, [], "again"],
  ["interrupted, and what he typed is not saved", row("Interrupted", "failed"), false, [], "result", true],
  ["a result with everything, and what he changed is not saved", row("Review", "review"), false, [], "result", true],
  ["done", row("Done", "done"), false, [], null],
])
  test(`${what}: ${next ?? "nothing waits for the user"}`, () => assert.equal(nextOf(given, may, gaps, left, stale), next));
