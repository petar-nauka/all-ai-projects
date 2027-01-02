// The list „Друг модел“ in a session: `npm run test:page`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { faultsOf } from "desk-words/faults";
import { C } from "../src/lib/modelChoiceWords.ts";
import { AT_FIRST, groups, modelOf } from "../src/lib/modelList.ts";
import { isOnIn } from "../src/lib/modelPlaces.ts";

const place = (id, more = {}) => ({ id, name: id, connected: true, accounts: [`of-${id}`], ...more });
const model = (name, fits = "yes") => ({ name, title: null, context: 200_000, contextHere: null, tools: "yes", price: { kind: "unknown" }, otherCharges: false, storesNothing: false, fits });
const list = (...models) => ({ at: 1, models, leftOut: 0, notOffered: 0, away: 0, pricesReadOn: null });
const names = (all) => all.map((one) => [one.place.id, one.of, one.models.map((each) => each.name)]);
const none = () => [];

test("every text stands in both languages", () => assert.deepEqual(faultsOf(C), []));

test("a place shows a few models first, those that we know before all, and what is not for a session last", () => {
  const many = list(model("a", "noTools"), model("b"), model("c"), model("d", "unknown"), model("e"), model("f"), model("g", "shortContext"), model("h"));
  const lists = new Map([["one", many]]);
  const now = (words = "", open = []) => groups([place("one")], lists, words, new Set(open), () => ["h", "e"]);
  assert.deepEqual(names(now()), [["one", 8, ["h", "e", "b", "c", "f"]]]);
  assert.equal(now()[0].models.length, AT_FIRST);
  const all = now("", ["one"])[0].models.map((one) => one.name);
  assert.equal(all.length, 8);
  assert.deepEqual(all.slice(-2).sort(), ["a", "g"]);
});

test("the search goes through all places and leaves out those with nothing; a place without a list stands there", () => {
  const lists = new Map([["one", list(model("glm-5.3"), model("kimi-k3"))], ["two", list(model("z-ai/glm-5.3"))]]);
  const places = [place("one"), place("two"), place("three")];
  const now = (words) => names(groups(places, lists, words, new Set(), none));
  assert.deepEqual(now(""), [["one", 2, ["glm-5.3", "kimi-k3"]], ["two", 1, ["z-ai/glm-5.3"]], ["three", 0, []]]);
  assert.deepEqual(now("GLM"), [["one", 1, ["glm-5.3"]], ["two", 1, ["z-ai/glm-5.3"]]]);
  assert.deepEqual(now("qwen9"), []);
  assert.equal(modelOf(lists, { place: "two", model: "z-ai/glm-5.3" }).name, "z-ai/glm-5.3");
  assert.deepEqual([modelOf(lists, { place: "one", model: "z-ai/glm-5.3" }), modelOf(lists, null)], [null, null]);
});

test("a place is on where the project allows an account of it; this computer also before it has one", () => {
  assert.equal(isOnIn(place("one"), ["of-one"]), true);
  assert.equal(isOnIn(place("one"), ["claude-work"]), false);
  assert.equal(isOnIn(place("one", { connected: false }), ["of-one"]), false);
  assert.equal(isOnIn(place("one", { accounts: [] }), []), false);
  assert.equal(isOnIn(place("ollama-here", { accounts: [] }), []), true);
  assert.equal(isOnIn(place("ollama-here"), []), false);
});

test("the last one used stands over its place, and among the few not again", () => {
  const place = { id: "ollama-cloud" };
  const named = (name) => ({ name, fits: "yes", tools: "yes", price: { kind: "unknown" } });
  const lists = new Map([["ollama-cloud", { models: ["a", "b", "c", "d", "e", "f", "g"].map(named) }]]);
  const above = { place: "ollama-cloud", model: "b" };
  const names = (open, words = "") => groups([place], lists, words, new Set(open), () => [], above)[0].models.map((one) => one.name);
  assert.deepEqual(names([]), ["a", "c", "d", "e", "f"]);
  assert.ok(names(["ollama-cloud"]).includes("b") && names(["ollama-cloud"]).length === 7);
  assert.deepEqual(names([], "b"), ["b"]);
});
