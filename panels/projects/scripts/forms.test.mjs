import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
// One check for this panel and for the files, from where the trial window takes its switch too.
import { faultsOf } from "../../files/scripts/forms.mjs";
import { SIGNS } from "./signs.mjs";

const panel = join(import.meta.dirname, "../src");

test("every button of the panel has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(panel, SIGNS), []);
});

test("every button of the trial window has its kind", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial/src"), SIGNS), []);
});

for (const [what, file, from, to, told] of [
  ["a button without a kind", "ProjectsPanel.svelte", 'data-control="sign" data-do="add"', 'data-do="add"', "a button without a kind"],
  ["a sign without its name", "ProjectsPanel.svelte", "aria-label={W.add} title={W.add}", "title={W.add}", "without its name"],
  ["the sign of another", "ProjectsPanel.svelte", '<Sign name="add" />', '<Sign name="close" />', "not the sign of its own"],
  ["a rule of the panel that wins", "Question.svelte", "</style>", "  button {\n    padding: 4px 12px;\n  }\n</style>", "says padding"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-forms-"));
    try {
      cpSync(panel, copy, { recursive: true });
      const source = readFileSync(join(copy, file), "utf8");
      assert.ok(source.includes(from), `${file} no longer has ${from}`);
      writeFileSync(join(copy, file), source.replace(from, () => to));
      const faults = faultsOf(copy, SIGNS);
      assert.ok(faults.length && faults.every((f) => f.startsWith(file)) && faults[0].includes(told), faults.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
