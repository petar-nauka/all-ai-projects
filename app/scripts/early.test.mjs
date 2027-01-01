// The rules of the early text, without a window: node --test scripts/early.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { join } from "node:path";
import { stripTypeScriptTypes } from "node:module";

const source = readFileSync(join(import.meta.dirname, "../src/lib/early.svelte.ts"), "utf8").replace('$state("")', '""');
const { earlyAt, given, rest } = await import(`data:text/javascript,${encodeURIComponent(stripTypeScriptTypes(source, { mode: "transform" }))}`);

test("no Enter at either end goes in, and nothing else is taken away", () => {
  assert.equal(given("\nедин\n1\n\n"), "един\n1");
  assert.equal(given("ls "), "ls ");
  assert.equal(given("  x"), "  x");
  assert.equal(given("\n\n"), "");
});
test("what he wrote while the text was on its way stays", () => {
  assert.equal(rest("един два", "един"), " два");
  assert.equal(rest("един", "един"), "");
  assert.equal(rest("еди", "един"), "");
  // He has changed it: all of it stays, and nothing is guessed.
  assert.equal(rest("друго", "един"), "друго");
});
test("each session has its own", () => {
  earlyAt("session-1").is("за първата");
  assert.equal(earlyAt("session-2").text, "");
  assert.equal(earlyAt("session-1").text, "за първата");
});
test("its first letter counts from an empty field", () => {
  const one = earlyAt("session-3");
  one.is("а", 10);
  one.is("аб", 20);
  assert.deepEqual([one.first, one.last], [10, 20]);
  one.is("", 30);
  assert.deepEqual([one.first, one.last], [0, 0]);
});
