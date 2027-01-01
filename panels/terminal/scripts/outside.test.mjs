import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { outsideOf } from "../../overview/scripts/outside.mjs";

const panel = join(import.meta.dirname, "..");

test("the panel loads nothing by path from outside its folder: the window reaches it through a link", () => {
  assert.deepEqual(outsideOf(panel), []);
});

test("the trial window loads the forms of the buttons, which the panel leaves to its window", () => {
  assert.match(readFileSync(join(panel, "trial/src/main.ts"), "utf8"), /^import "\.\.\/\.\.\/\.\.\/\.\.\/theme\/controls\.css";$/m);
});

for (const [what, file, line] of [
  ["a style", "index.ts", 'import "../../../theme/controls.css";'],
  ["a sign", "Sign.svelte", '<script module>\n  import One from "../../../theme/signs/Sign.svelte";\n</script>'],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-terminal-outside-"));
    console.log(`folder: ${copy}`);
    try {
      cpSync(join(panel, "src"), join(copy, "src"), { recursive: true });
      const path = join(copy, "src", file);
      writeFileSync(path, `${line}\n${readFileSync(path, "utf8")}`);
      const found = outsideOf(copy);
      assert.ok(found.length === 1 && found[0].startsWith(`src/${file}:`), found.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
