import assert from "node:assert/strict";
import { join } from "node:path";
import test from "node:test";
// One check for this part and for the panels.
import { faultsOf } from "../../files/scripts/forms.mjs";

test("every button of the ideas has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../src"), {}), []);
});
