// The question for a secret, what works with one and the page of the uses in both languages, drawn without a
// window. Nothing here is a real key.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, inLanguage, openPages } from "../../overview/scripts/pages.mjs";
import { faultsOf } from "../../../words/faults.mjs";
import { H } from "../src/helperWords.ts";
import { allowedWords, aloud, andWords, endWords, leftWords, mixedWords, othersWords, permissionWords, sinceWords, untilWords, usedWords, W, when } from "../src/words.ts";

const names = ["watch", "answer", "stop", "takeBack", "letAskAgain", "dismiss", "uses"];
const files = {
  "": {
    "./bridge": names.map((name) => `export const ${name} = async () => null;`).join("\n"),
    "./now.svelte": "export const told = { get now() { return globalThis.deskGiven.now; }, begin() {} };",
    "./own.svelte": "export const ownOf = () => globalThis.deskGiven.own;",
  },
};
const said = (name, type, first = "") => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first || "undefined"})`];
const starts = {
  "Corner.svelte": [said("folded", "", "false")],
  "UsesPage.svelte": [said("kept", ".raw<Kept>"), said("trouble", "", '""')],
};
let pages;
before(async () => (pages = await openPages(join(import.meta.dirname, ".."), { files, starts })));
after(() => pages?.close());

const wanted = { number: 1, name: "K", variable: "KEY" };
const command = [[{ text: "shop", mixed: false }], [{ text: "mixed", mixed: true }]];
const run = (more = {}) => ({ number: 1, session: "s", title: "T", secrets: [wanted], command, since: 1e12, not_asked: true, ...more });
const question = (number, more = {}) => ({ ...run({ number }), project: "Shop", folder: "C:\\Trial", signs: 9, files: [], warnings: [], code: false, until_the_end: true, until: Date.now() + 6e5, ...more });
const note = { session: "s", words: "x", closed: true, read: false };
const now = (more = {}) => ({ questions: [], running: [], ended: [], notes: [], helpers: { questions: [], waiting: [], running: [], ended: [] }, ...more });
const corner = (name, given, folded = false) => [`corner ${name}`, "Corner.svelte", {}, { now: now(given), folded }];
const ENDS = ["runs", "saidNo", "nobodyAnswered", "unknown", { notStarted: "x" }, ...[{ exit: 0 }, { exit: 3 }, "stopped_by_user", "session_over", "asker_gone", "window_closed", "server_changed"].map((how) => ({ ended: { how, seconds: 5 } }))];
const kept = (more = {}) => ({ past: [], more: false, allowed: [], why: null, ...more });
const uses = (name, given) => [`uses ${name}`, "UsesPage.svelte", { back: { words: "x", go() {} }, line: true, sessions: [{ id: 1, name: "S" }], tells: async () => "x" }, { now: now(), ...given }];
const end = { how: "whole", into: 1, out: 1, cost: 5, seconds: 1 };
const look = { signs: 4, unseen: false, worst: 5, left: 9 };
const chosen = { models: [], keys: [{ number: 1, name: "K", eachTime: false }], choice: { models: ["m", "n"], key: 1, asks: true, leastOfPlan: null }, day: 9 };
const his = (name, own = {}, { page = chosen, into = { name: "S", helped: true }, helpers = {} } = {}) => [
  `own ${name}`, "HelperOwn.svelte", { project: { number: 1, folder: "C:\\Trial", name: "P" }, page, into, copy: async () => {} },
  { now: now({ helpers: { questions: [], waiting: [], running: [], ended: [], ...helpers } }), own: { task: "", model: "", works: false, maySend: false, ...own } },
];
const own = () => [
  his("nothing chosen", {}, { page: { ...chosen, choice: { ...chosen.choice, models: [], key: null } } }),
  his("begins"),
  his("seen", { task: "t", model: "m", look, maySend: true }),
  his("too much, unseen", { task: "t", model: "m", look: { ...look, unseen: true, left: 1 }, why: "no_ledger" }),
  his("works", { task: "t", model: "m", look, works: true }),
  his("waits", { task: "t", model: "m", look, works: true }, { helpers: { waiting: [{ session: "" }] } }),
  his("answered", { task: "t", model: "m", look, answer: { model: "m", task: "t", text: "a", unseen: true, end } }),
  his("no session", { task: "t", answer: { model: "m", task: "t", text: "a", unseen: false, end } }, { into: null }),
  his("empty answer", { task: "t", answer: { model: "m", task: "t", text: " ", unseen: false, end } }),
];
const all = () => [
  corner("one", { questions: [question(1)] }),
  corner("many", { questions: [question(1, { secrets: [wanted, wanted] }), question(2), question(3)] }),
  corner("server", { questions: [question(1, { server: "Shop", until_the_end: false })] }),
  corner("folded", { questions: [question(1)] }, true),
  corner("works", { running: [run()], ended: [run({ number: 2, how: { exit: 0 }, at: Date.now() })], notes: [note] }),
  uses("loading", {}),
  uses("trouble", { trouble: "x" }),
  uses("empty", { kept: kept() }),
  uses("some", {
    now: now({ notes: [note] }),
    kept: kept({
      more: true, allowed: [{ session: "s", sessionName: "S", secret: 1, name: "K" }],
      past: ENDS.map((end, number) => ({ number, at: Date.now(), session: "S", project: "P", secrets: ["K"], command: ["a"], allowed: ["once", "until_the_end", "earlier", null][number % 4], end })),
    }),
  }),
];

test("every text of the panel is there in both languages", () => assert.deepEqual(faultsOf(W, ["said.name"]), []));

test("not one Bulgarian letter is left on the English pages", () => bothLanguages(pages, all()));

test("nor where he asks a helper himself, and every text of it is shown", async () => {
  await bothLanguages(pages, own());
  const drawn = await inLanguage("en", async () => (await Promise.all(own().map((one) => pages.draw(one)))).join(""));
  // These two come after a press.
  const missing = Object.keys(H.ask).filter((name) => typeof H.ask[name] === "string" && !["copied", "notCopied"].includes(name));
  await inLanguage("en", () => assert.deepEqual(missing.filter((name) => !drawn.includes(H.ask[name])), []));
});

test("„Изпрати“ opens only after the size and the most are seen", async () => {
  const button = async (name) => /<button[^>]*data-do="own-send"[^>]*>/.exec(await pages.draw(own().find(([one]) => one === `own ${name}`)))?.[0];
  assert.equal(await button("nothing chosen"), undefined);
  for (const name of ["begins", "too much, unseen", "works", "waits"]) assert.match(await button(name), / disabled/, name);
  assert.doesNotMatch(await button("seen"), / disabled/);
  const source = readFileSync(join(import.meta.dirname, "../src/own.svelte.ts"), "utf8");
  assert.match(source, /get maySend\(\): boolean \{\n    return !this\.works && !!this\.look && this\.look\.worst <= this\.look\.left;/);
  assert.match(source, /if \(!this\.maySend\) return;/);
  // It outlives the page in which it was made, and a derived value does not.
  assert.doesNotMatch(source, /= \$derived/);
});

test("the pages show the texts, and not only others beside them", async () => {
  const missing = await inLanguage("en", async () => {
    let drawn = "";
    for (const one of all()) drawn += await pages.draw(one);
    return Object.keys(W).filter((name) => typeof W[name] === "string" && !drawn.includes(W[name]));
  });
  // It comes only with the answer of the window.
  assert.deepEqual(missing, ["toldNothing"]);
});

test("what is put together is in English too", () =>
  inLanguage("en", () => {
    assert.deepEqual([0, 1, 2].map(othersWords), ["", "1 more question is waiting", "2 more questions are waiting"]);
    assert.equal(aloud("T", 3), "T. 3 questions are waiting.");
    assert.equal(andWords(["A", "B", "C"]), "“A”, “B” and “C”");
    assert.equal(leftWords(61_000), "If you do not answer, the session is refused in 2 min.");
    assert.equal(untilWords([wanted, wanted]), `“${W.untilTheEnd}”: the session will use these secrets in other commands too, without asking.`);
    assert.equal(endWords({ ended: { how: { exit: 3 }, seconds: 3 * 3600 + 120 } }), "Ended with an error (code 3) in 3 h 2 min.");
    assert.equal(endWords({ ended: { how: { exit: 0 }, seconds: 0 } }), "Finished in less than a second.");
    const at = new Date(2026, 11, 30, 2, 5).getTime();
    assert.deepEqual([when(at, at), when(at, new Date(2027, 0, 1).getTime()), sinceWords(at)], ["today, 02:05", "30 December 2026, 02:05", "since 02:05"]);
    for (const text of [...ENDS.map(endWords), ...["once", "until_the_end", "earlier"].map(allowedWords), mixedWords(["a"]), mixedWords(["a", "b"]), usedWords({ session: "S", project: "P" }), permissionWords({ sessionName: "S", name: "K" })])
      assert.doesNotMatch(text, /[Ѐ-ӿ]/);
  }));
