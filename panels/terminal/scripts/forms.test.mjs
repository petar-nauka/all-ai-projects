// Every button of the panel has a kind, and nothing of its look is said here.
import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
// One check for the panels, from where the trial window takes its switch too.
import { faultsOf } from "../../files/scripts/forms.mjs";

const panel = join(import.meta.dirname, "../src");
/** The one button that is a sign alone, by its `data-do`. */
const SIGNS = { hush: "close" };

test("every button of the panel has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(panel, SIGNS), []);
});

test("every button of the trial window has its kind", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial/src"), {}), []);
});

for (const [what, from, to, told] of [
  ["a button without a kind", ' data-control="quiet" data-do="end"', ' data-do="end"', "a button without a kind"],
  ["a sign alone without its name", ' aria-label={W.hideWhat}', "", "a sign alone without its name"],
  ["a rule of the panel that wins", "</style>", "  .buttons button {\n    padding: 2px 10px;\n  }\n</style>", "says padding"],
  ["a sign on a button that must keep its words", 'data-control="quiet" data-do="interrupt"', 'data-control="sign" aria-label="Стоп" data-do="interrupt"', "must keep its words"],
  ["the sign of another action", 'name="close"', 'name="menu"', "not the sign of its own: close"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-terminal-forms-"));
    console.log(`folder: ${copy}`);
    try {
      cpSync(panel, copy, { recursive: true });
      const path = join(copy, "TerminalPanel.svelte");
      const source = readFileSync(path, "utf8");
      assert.ok(source.includes(from), `the panel no longer has ${from}`);
      writeFileSync(path, source.replace(from, () => to));
      const faults = faultsOf(copy, SIGNS);
      assert.ok(faults.length && faults[0].includes(told), faults.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
