import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
// One check for this part and for the panels, from where the trial window takes its switch too.
import { faultsOf } from "../../files/scripts/forms.mjs";
import { SIGNS } from "./signs.mjs";

const page = join(import.meta.dirname, "../src");

test("every button of the page has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(page, SIGNS), []);
});

for (const [what, from, to, told] of [
  ["a button without a kind", 'data-control="quiet" data-do="change"', 'data-do="change"', "a button without a kind"],
  ["a sign without its name", "aria-label={W.clear} title={W.clear}", "title={W.clear}", "without its name"],
  ["a rule of the page that wins", "</style>", "  button {\n    padding: 4px 12px;\n  }\n</style>", "says padding"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-forms-"));
    try {
      cpSync(page, copy, { recursive: true });
      const file = join(copy, "KeysPage.svelte");
      const source = readFileSync(file, "utf8");
      assert.ok(source.includes(from), `no longer has ${from}`);
      writeFileSync(file, source.replace(from, () => to));
      const faults = faultsOf(copy, SIGNS);
      assert.ok(faults.length && faults[0].includes(told), faults.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
