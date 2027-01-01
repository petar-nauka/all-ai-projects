import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
// One check for all the panels, from where the trial window takes its switch too.
import { faultsOf } from "../../files/scripts/forms.mjs";

/** No button of the tasks is a sign alone: each keeps its words. */
const NONE = {};
const panel = join(import.meta.dirname, "../src");

test("every button of the panel has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(panel, NONE), []);
});

test("every button of the trial window has its kind", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial/src"), NONE), []);
});

for (const [what, file, from, to, told] of [
  ["a button without a kind", "TaskView.svelte", ' data-control="quiet" data-do="stop"', ' data-do="stop"', "a button without a kind"],
  ["one of two kinds that is no kind", "TaskView.svelte", '? "main" : "quiet"} data-do="go"', '? "main" : "big"} data-do="go"', "no such kind: big"],
  ["a sign without its name", "TasksPanel.svelte", 'data-control="quiet" data-do="back"', 'data-control="sign" data-do="back"', "without its name"],
  ["a sign on a button that must keep its words", "TaskView.svelte", 'data-control="quiet" data-do="stop"', 'data-control="sign" aria-label="Спри задачата" title="Спри задачата" data-do="stop"', "must keep its words"],
  ["a shared rule that wins", "TasksPanel.svelte", ":where(input, select, textarea))", ":where(button, input, select, textarea))", "says border"],
  ["a rule of a part that wins", "TaskView.svelte", "</style>", "  .actions button {\n    padding: 4px 12px;\n  }\n</style>", "says padding"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-forms-"));
    try {
      cpSync(panel, copy, { recursive: true });
      const source = readFileSync(join(copy, file), "utf8");
      assert.ok(source.includes(from), `${file} no longer has ${from}`);
      writeFileSync(join(copy, file), source.replace(from, () => to));
      const faults = faultsOf(copy, NONE);
      assert.ok(faults.length && faults.every((f) => f.startsWith(file)) && faults.some((f) => f.includes(told)), faults.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
