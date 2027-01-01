import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { outsideOf } from "./outside.mjs";

const panel = join(import.meta.dirname, "..");

test("the panel loads nothing by path from outside its folder: the window reaches it through a link", () => {
  assert.deepEqual(outsideOf(panel), []);
});

test("the trial window loads the forms of the buttons, which the panel leaves to its window", () => {
  assert.match(readFileSync(join(panel, "trial/src/main.ts"), "utf8"), /^import "\.\.\/\.\.\/\.\.\/\.\.\/theme\/controls\.css";$/m);
});

for (const [what, file, line] of [
  ["a style", "index.ts", 'import "../../../theme/controls.css";'],
  ["a sign", "OverviewPanel.svelte", '<script module>\n  import Sign from "../../../theme/signs/Sign.svelte";\n</script>'],
  ["a file that is loaded later", "bridge.ts", 'export const later = () => import("../../tasks/src/marks");'],
  ["a style in a style", "OverviewPanel.svelte", '<style>\n  @import "../../../theme/letters.css";\n</style>'],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-outside-"));
    try {
      cpSync(join(panel, "src"), join(copy, "src"), { recursive: true });
      const path = join(copy, "src", file);
      const before = outsideOf(copy);
      writeFileSync(path, `${line}\n${readFileSync(path, "utf8")}`);
      const found = outsideOf(copy).filter((one) => !before.includes(one));
      assert.ok(found.some((one) => one.startsWith(`src/${file}:`)), found.join("\n"));
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
