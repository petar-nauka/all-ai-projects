import assert from "node:assert/strict";
import { join } from "node:path";
import test from "node:test";
import { faultsOf } from "../../files/scripts/forms.mjs";
import { SIGNS } from "./signs.mjs";

test("every button of the trial window has its kind", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../trial/src"), SIGNS), []);
});
