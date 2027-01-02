// The page „Тайни“ in both languages, drawn without a window. Nothing here is a real key.
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, inLanguage, openPages } from "../../overview/scripts/pages.mjs";
import { faultsOf } from "../../../words/faults.mjs";
import { asideWords, changedWords, copiedWords, forWords, leftWords, paysWords, removeTitle, troubleWords, W } from "../src/words.ts";

const names = ["list", "keep", "remove", "show", "copy", "copied", "clear", "putAside", "unlock", "unlockByHello", "setHello", "lockNow", "lockAnew", "putLockedAside"];
const files = { "": { "./bridge": names.map((name) => `export const ${name} = async () => null;`).join("\n") } };
const said = (name, type, first = "") => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first || "undefined"})`];
const starts = {
  "Page.svelte": [
    said("page", ".raw<Page>"), said("trouble", ".raw<Trouble>"), said("form", ".raw<{ secret?: Secret }>"), said("leaving", ".raw<Secret>"), said("aside", "", "false"),
    said("copied", ".raw<Copied | null>", "null"), said("news", "", '""'),
  ],
  "Form.svelte": [said("all", "", "secret?.all ?? true"), said("value", "", '""')],
};
let pages;
before(async () => (pages = await openPages(join(import.meta.dirname, ".."), { files, starts })));
after(() => pages?.close());

const secret = (more = {}) => ({ number: 7, name: "K", address: "", note: "", all: false, projects: [], ask: false, changed: 1e12, valueSince: 0, accounts: [], ...more });
const books = { number: 3, folder: "D:\\Old\\books" };
const page = (secrets = [], more = {}) => ({ secrets, projects: [{ number: 1, name: "Shop", folder: "C:\\Trial" }], longestName: 80, longestNote: 200, lock: { state: "off" }, withWindows: true, hello: false, shortestPassword: 8, ...more });
const one = (name, given) => [name, "Page.svelte", { back: { words: "x", go() {} }, uses() {}, servers() {} }, given];
const all = () => [
  one("loading", {}),
  one("empty", { page: page() }),
  one("some", { page: page([secret({ ask: true, address: "https://n8n.example.com", note: "x" }), secret({ number: 8, all: true }), secret({ number: 9, projects: [books] })]), copied: { number: 7, left: 1000, late: false } }),
  one("copied, of nobody", { page: page(), copied: { number: 7, left: 1000, late: false } }),
  one("copied, late", { page: page([secret()]), copied: { number: 7, left: 0, late: true } }),
  one("locked", { page: page([secret()], { lock: { state: "locked", stays: 1 }, withWindows: false }) }),
  one("a trouble", { trouble: { kind: "damaged", more: "" } }),
  one("a new one", { page: page(), form: {} }),
  one("a new one, no projects", { page: page([], { projects: [] }), form: {}, all: false }),
  one("a new one, for all", { page: page(), form: {}, all: true, value: " x" }),
  one("a change", { page: page([secret()]), form: { secret: secret({ projects: [books], accounts: ["A"] }) } }),
  one("a removal", { page: page([secret()]), leaving: secret({ accounts: ["A"] }) }),
  one("aside", { page: page(), aside: true }),
];

test("every text of the page is there in both languages", () => assert.deepEqual(faultsOf(W, ["account"]), []));

test("not one Bulgarian letter is left on the English page", () => bothLanguages(pages, all()));

/** What comes only after an answer. */
const LATER = ["cleared", "stays", "copiedOne", "paysChanged"];
test("the page shows the texts, and not only others beside them", async () => {
  const missing = await inLanguage("en", async () => {
    let drawn = "";
    for (const one of all()) drawn += await pages.draw(one);
    return Object.keys(W).filter((name) => typeof W[name] === "string" && !drawn.includes(W[name]) && !LATER.includes(name));
  });
  assert.deepEqual(missing, ["didNotWork"]);
});

test("a new secret is for all projects until he says otherwise, and one that is there stays as it was", async () => {
  const whom = async (given) => !(await pages.draw(one("x", { page: page(), ...given }))).includes("data-project=");
  assert.deepEqual([await whom({ form: {} }), await whom({ form: { secret: secret() } })], [true, false]);
});

test("what is put together is in English too", () =>
  inLanguage("en", () => {
    const kinds = ["noName", "newer", "opens", "wrongPassword", "else"];
    const texts = [
      ...kinds.map((kind) => troubleWords({ kind, more: "" })), paysWords(secret({ accounts: ["A", "B"] }), true), paysWords(secret({ accounts: ["A"] }), false), removeTitle("K"), copiedWords("K"), copiedWords(), leftWords(29_001), asideWords("f"),
      forWords(secret(), []), forWords(secret({ all: true }), []), forWords(secret({ projects: [books] }), []),
    ];
    for (const text of texts) assert.doesNotMatch(text, /[Ѐ-ӿ]/);
    const [at, before] = [new Date(2026, 11, 29, 21, 5).getTime(), new Date(2026, 10, 3, 9, 7).getTime()];
    assert.equal(changedWords(secret({ changed: at, valueSince: before })), "changed on 29 December 2026, 21:05, the value is from 3 November 2026, 09:07");
    assert.equal(paysWords(secret({ accounts: ["A", "B"] }), false), "This secret pays for “A”, “B”. Without it no new sessions with it will start.");
    assert.equal(forWords(secret({ projects: [books] }), []), "for books (no longer in the list)");
  }));
