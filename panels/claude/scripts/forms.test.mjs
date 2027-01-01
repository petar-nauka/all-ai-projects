// Every button of the panel has a kind and nothing of its look here.
import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
// One check for the panels, from where the trial window takes its switch too.
import { faultsOf } from "../../files/scripts/forms.mjs";
import { SIGNS } from "./signs.mjs";

const panel = join(import.meta.dirname, "../src");

test("every button of the panel has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(panel, SIGNS), []);
});

test("every button of the trial window has its kind", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial/src"), { close: "close" }), []);
});

for (const [what, file, from, to, told] of [
  ["a button without a kind", "TrustCard.svelte", ' data-control="quiet" data-do="trust-no"', ' data-do="trust-no"', "a button without a kind"],
  ["a rule of the panel that wins", "Head.svelte", "</style>", "  .line button {\n    padding: 4px 12px;\n  }\n</style>", "says padding"],
  ["a sign on a button that must keep its words", "Refusal.svelte", 'data-control="quiet" data-do="cannot"', 'data-control="sign" aria-label="Няма отговор" data-do="cannot"', "must keep its words"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-claude-forms-"));
    console.log(`folder: ${copy}`);
    try {
      cpSync(panel, copy, { recursive: true });
      const source = readFileSync(join(copy, file), "utf8");
      assert.ok(source.includes(from), `${file} no longer has ${from}`);
      writeFileSync(join(copy, file), source.replace(from, () => to));
      const faults = faultsOf(copy, SIGNS);
      assert.ok(faults.length && faults.every((f) => f.startsWith(file)) && faults.some((f) => f.includes(told)), faults.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
