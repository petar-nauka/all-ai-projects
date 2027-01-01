// Every button of the panel has a kind and nothing of its look here: `npm run test:forms`.
import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
// One check for the panels, from where the trial window takes its switch too.
import { faultsOf } from "../../files/scripts/forms.mjs";
import { SIGNS } from "./signs.mjs";

const panel = join(import.meta.dirname, "../src");
/** What this panel shares with every conversation. */
const talk = join(import.meta.dirname, "../../talk/src");

test("every button of the panel has its kind, and its look comes from the theme", () => {
  assert.deepEqual([...faultsOf(panel, SIGNS), ...faultsOf(talk, SIGNS)], []);
});

test("every button of the trial window has its kind", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial/src"), { close: "close" }), []);
});

test("the button that is not in a component has its kind too", () => {
  const paper = readFileSync(join(talk, "paper.ts"), "utf8");
  assert.equal(paper.match(/createElement\("button"\)/g)?.length, 1);
  assert.match(paper, /one\.dataset\.control = "quiet";/);
});

for (const [what, folder, file, from, to, told] of [
  ["a button without a kind", talk, "RequestCard.svelte", ' data-control="quiet" data-do="decline"', ' data-do="decline"', "a button without a kind"],
  ["a sign alone without its name", panel, "Choices.svelte", ' aria-label={W.more}', "", "a sign alone without its name"],
  ["a rule of the panel that wins", panel, "Head.svelte", "</style>", "  .line button {\n    padding: 4px 12px;\n  }\n</style>", "says padding"],
  ["a shared rule that wins", talk, "Panel.svelte", "    :where(p) {", "    button {\n      background: none;\n    }\n\n    :where(p) {", "says background"],
  ["a sign on a button that must keep its words", talk, "Write.svelte", 'data-control="quiet" data-do="stop"', 'data-control="sign" aria-label="Спри" data-do="stop"', "must keep its words"],
  ["the sign of another action", talk, "Answer.svelte", 'name="copy"', 'name="close"', "not the sign of its own: copy"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-codex-forms-"));
    console.log(`folder: ${copy}`);
    try {
      cpSync(folder, copy, { recursive: true });
      const source = readFileSync(join(copy, file), "utf8");
      assert.ok(source.includes(from), `${file} no longer has ${from}`);
      writeFileSync(join(copy, file), source.replace(from, () => to));
      const faults = faultsOf(copy, SIGNS);
      assert.ok(faults.length && faults.every((f) => f.startsWith(file)) && faults[0].includes(told), faults.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
