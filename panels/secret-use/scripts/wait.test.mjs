// The trial of this panel waits for what it expects: the rules are in `wait.mjs` of the terminal panel.
import assert from "node:assert/strict";
import { test } from "node:test";
import { faultsIn } from "../../terminal/scripts/wait.mjs";

test("no trial script of this panel reads after a pause", () => assert.deepEqual(faultsIn(import.meta.dirname), []));
