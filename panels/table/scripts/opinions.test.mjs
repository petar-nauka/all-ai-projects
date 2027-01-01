// What the page of the independent opinions decides before a press: whom a question may go to, and which signs are told.
import assert from "node:assert/strict";
import { test } from "node:test";
import { asksOf, hasUnseen } from "../src/opinions.ts";

const both = ["glm-5.3", "mimo-v2.6"];
const most = { most: "$0.01" };
const told = (...all) => {
  const { asks, waits } = asksOf(...all);
  return [asks, waits];
};

test("a ticked model goes only with the most of this very text beside it", () => {
  assert.deepEqual(told([], both, { of: "", all: {} }, "a"), [[], false], "none is ticked: nothing is awaited");
  assert.deepEqual(told(["glm-5.3"], both, { of: "", all: {} }, "a"), [[], true], "no price yet");
  const prices = { of: "a", all: { "glm-5.3": most, "mimo-v2.6": most } };
  assert.deepEqual(told(["glm-5.3"], both, prices, "a"), [["glm-5.3"], false]);
  assert.deepEqual(told(["glm-5.3"], both, prices, "a long text that was pasted"), [[], true], "the price of the text before");
  assert.equal(asksOf(["glm-5.3"], both, prices, "ab").price("glm-5.3"), undefined, "and it is not shown for this one");
  assert.deepEqual(told(both, both, { of: "a", all: { "glm-5.3": most } }, "a"), [["glm-5.3"], true], "one of two is not known");
});

test("one that cannot go is no reason to wait", () => {
  assert.deepEqual(told(both, both, { of: "a", all: { "glm-5.3": { no: "too much" }, "mimo-v2.6": most } }, "a"), [["mimo-v2.6"], false]);
  assert.deepEqual(told(["gone"], both, { of: "a", all: {} }, "a"), [[], false], "nor one that is no longer chosen for the project");
});

test("a tick from before waits until it is known which models there are", () => {
  assert.deepEqual(told(["glm-5.3"], undefined, { of: "", all: {} }, "a"), [[], true]);
  assert.deepEqual(told([], undefined, { of: "", all: {} }, "a"), [[], false]);
});

test("signs that nobody sees are told, and usual ones are not", () => {
  for (const text of ["a\u200bb", "a\u202eb", "\ufeffa", "a\u{e0041}b", "a\ufe0fb", "a\x1b[0m", "a\xadb", "a\u2028b", "1\ufe0f\u200d"]) assert.equal(hasUnseen(text), true, JSON.stringify(text));
  for (const text of ["Препоръка: в базата\r\n\tРиск: няма", "✔️ да ⚠️ не 1️⃣ #️⃣", "👩🏽‍💻 👨‍👩‍👧 👩🏽‍👧🏽‍👦🏽 ❤️‍🔥 🇧🇬 👍🏽", "10\u00a0000 €", "e\u0301", "„а“ — «б»"]) assert.equal(hasUnseen(text), false, text);
});
