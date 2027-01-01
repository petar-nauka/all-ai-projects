import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
// One check for all the panels, from where the trial window takes its switch too.
import { faultsOf, ROWS } from "../../files/scripts/forms.mjs";

/** No button of the overview is a sign alone: each keeps its words. */
const NONE = {};
const panel = join(import.meta.dirname, "../src");

test("every button of the panel has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(panel, NONE), []);
});

test("every button of the trial window has its kind", () => {
  // The tabs, the sessions, the names of the projects and the notices stand for rows of the window.
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial/src"), NONE, [...ROWS, "data-tab", "data-session", "data-name", "data-notice"]), []);
});

for (const [what, file, from, to, told] of [
  ["a button without a kind", "OverviewPanel.svelte", ' data-control="quiet" data-group', " data-group", "a button without a kind"],
  ["a sign without its name", "OverviewPanel.svelte", 'data-control="quiet" data-group', 'data-control="sign" data-group', "without its name"],
  ["a sign on a button that must keep its words", "OverviewPanel.svelte", 'data-control="quiet" data-group', 'data-control="sign" aria-label="Чакат те" title="Чакат те" data-group', "must keep its words"],
  ["a rule of the panel that wins", "OverviewPanel.svelte", "</style>", "  header > button {\n    border: 1px solid var(--l);\n  }\n</style>", "says border"],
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
