// The rules of `../../terminal/scripts/wait.mjs` in the trial of this panel.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { faultsOf } from "../../terminal/scripts/wait.mjs";

test("the trial waits for what it expects", () => {
  assert.deepEqual(faultsOf("trial.mjs", readFileSync(join(import.meta.dirname, "trial.mjs"), "utf8")), []);
});
