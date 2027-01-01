import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { faultsOf } from "./forms.mjs";

const panel = join(import.meta.dirname, "../src");

test("every button of the panel has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(panel), []);
});

test("every button of the trial window has its kind", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial")), []);
});

// Each on a copy of the panel, and each must be told by its own words.
for (const [what, file, from, to, told] of [
  ["a button without a kind", "Editor.svelte", ' data-control="quiet" data-answer="drop"', ' data-answer="drop"', "a button without a kind"],
  ["a kind that is not one of the three", "Delete.svelte", 'data-control="quiet"', 'data-control="big"', "no such kind: big"],
  ["a sign alone without its name", "FileTree.svelte", ' aria-label={W.tree.newFolder}', "", "a sign alone without its name"],
  ["a sign alone without its hint", "Editor.svelte", ' title={W.editor.tabsBefore}', "", "a sign alone without its name"],
  ["a rule of the panel that wins", "Delete.svelte", "</style>", "  button {\n    padding: 4px 12px;\n  }\n</style>", "says padding"],
  ["a rule for one button that wins", "Editor.svelte", "</style>", '  .band [data-do="heard"] {\n    color: var(--soft);\n  }\n</style>', "says color"],
  ["a rule under the mouse that wins", "Compare.svelte", "</style>", "  .ways button:hover {\n    background: none;\n  }\n</style>", "says background"],
  ["a rule for a place of a button that wins", "Editor.svelte", "margin-right: 5px;", "margin-right: 5px;\n    border-radius: 0;", "says border-radius"],
  ["a sign on a button that must keep its words", "SearchInside.svelte", 'data-control="quiet" data-do="stop"', 'data-control="sign" aria-label="Спри" title="Спри" data-do="stop"', "must keep its words"],
  ["the sign of another action", "FileTree.svelte", '<Sign name="again" />', '<Sign name="search" />', "not the sign of its own: again"],
  ["a sign with the tone of danger", "Editor.svelte", 'class="close" data-control="sign"', 'class="close" data-control="sign" data-tone="danger"', "tone of danger"],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-forms-"));
    try {
      cpSync(panel, copy, { recursive: true });
      const source = readFileSync(join(copy, file), "utf8");
      assert.ok(source.includes(from), `${file} no longer has ${from}`);
      writeFileSync(join(copy, file), source.replace(from, () => to));
      const faults = faultsOf(copy);
      assert.equal(faults.length, 1, faults.join("\n"));
      assert.ok(faults[0].startsWith(file) && faults[0].includes(told), faults[0]);
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
