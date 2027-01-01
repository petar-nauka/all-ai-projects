// The names of the accounts on the page: `npm test`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { accountName, programAndAccount } from "../src/lib/desk.ts";

test("only the program goes from the label, whatever the user has put in the name", () => {
  assert.equal(accountName("Claude · Личен"), "Личен");
  assert.equal(accountName("Claude · Фирма · Б"), "Фирма · Б");
  assert.equal(accountName("claude-7"), "claude-7");
  assert.equal(programAndAccount({ program: "Codex" }, "Codex · А · Б"), "Codex · А · Б");
});
