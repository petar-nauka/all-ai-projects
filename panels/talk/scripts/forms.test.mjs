// Every button of the common part has a kind and nothing of its look here.
import assert from "node:assert/strict";
import { join } from "node:path";
import test from "node:test";
// One check for the panels.
import { faultsOf } from "../../files/scripts/forms.mjs";
import { SIGNS } from "./signs.mjs";

test("every button has its kind, and its look comes from the theme", () => {
  assert.deepEqual(faultsOf(join(import.meta.dirname, "../src"), SIGNS), []);
});
