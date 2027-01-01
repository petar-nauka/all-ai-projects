// The forms of the buttons in the sources of the window: `npm test`. How they look on the page is
// measured by the trials, see forms.mjs.
import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { faultsOf } from "../../panels/files/scripts/forms.mjs";
import { OTHERS, SIGNS } from "./forms.mjs";

const own = join(import.meta.dirname, "../src/lib");

test("every button of the window has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(own, SIGNS, OTHERS), []);
});

test("the window loads the forms itself, and not only through a panel", () => {
  assert.equal(readFileSync(join(own, "../main.ts"), "utf8").match(/^import "[^"]*\/theme\/controls\.css";$/gm)?.length, 1);
});

test("no rule for the look of a button is left in app.css", () => {
  assert.doesNotMatch(readFileSync(join(own, "../app.css"), "utf8"), /button[^{,]*:hover|\.main\b/);
});

// Each on a copy, and each must be told by its own words.
for (const [what, file, from, to, told] of [
  ["a button without a kind", "TasksPlace.svelte", ' data-control="quiet" data-do="request"', ' data-do="request"', "a button without a kind"],
  ["a sign alone without its name", "ProjectView.svelte", "    aria-label={W.project.foldOne(titles[i]!)}\n", "", "a sign alone without its name"],
  ["a sign alone without its hint", "Tabs.svelte", ' title={P.addProject}', "", "a sign alone without its name"],
  ["a rule of a component that wins", "Closing.svelte", "</style>", "  button {\n    padding: 7px 16px;\n  }\n</style>", "says padding"],
  ["a rule under the mouse that wins", "Tabs.svelte", "</style>", "  .close:hover {\n    color: red;\n  }\n</style>", "says color"],
  ["a sign on a button that must keep its words", "ProcessButtons.svelte", 'data-control="quiet" data-do="end"', 'data-control="sign" aria-label="Спри" data-do="end"', "must keep its words"],
  ["the sign of another action", "Tabs.svelte", '<Sign name="add" />', '<Sign name="new" />', "not the sign of its own: add"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "project-desk-forms-"));
    try {
      cpSync(own, copy, { recursive: true });
      const source = readFileSync(join(copy, file), "utf8").replaceAll("\r\n", "\n");
      assert.ok(source.includes(from), `${file} no longer has ${from}`);
      writeFileSync(join(copy, file), source.replace(from, () => to));
      const faults = faultsOf(copy, SIGNS, OTHERS);
      assert.equal(faults.length, 1, faults.join("\n"));
      assert.ok(faults[0].includes(told), faults[0]);
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
