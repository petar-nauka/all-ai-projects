import assert from "node:assert/strict";
import test from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { W } from "../src/words.ts";

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W), []));
