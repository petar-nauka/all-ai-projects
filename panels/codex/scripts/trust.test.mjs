// The question before Codex uses what a project has set for it: what stands there is shown as it is written,
// in both languages, drawn without a window.
import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { bothLanguages, inLanguage } from "../../overview/scripts/pages.mjs";
import { W as all } from "../src/words.ts";
import { much, openPages } from "./pages.mjs";

const W = all.trust;
let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

const none = { all: 0, first: [] };
const card = (name, inside, again = false) => [name, "TrustCard.svelte", { folder: "C:\\Trial\\Shop", inside, again, answer() {} }];
const draw = (language, page) => inLanguage(language, () => pages.draw(page));

test("the card has no Bulgarian letter in English", () => bothLanguages(pages, [card("much", much()), card("again", { ...much(), unread: none }, true)]));

test("what starts and what is let is named and counted, as text", async () => {
  const page = await draw("bg", card("much", { ...much(), unread: none }));
  for (const words of ["Външни програми и услуги (MCP): 60", "и още 58", "files: npx -y made-up", "&lt;img src=x>", "⟨U+202E⟩web", "SHOP_TOKEN", "Shop\\.codex", W.withYes, W.without, W.elsewhere])
    assert.ok(page.includes(words), `${words}\n${page}`);
  assert.ok(!page.includes("<img"));
  assert.ok(page.includes("trust-yes") && page.includes("trust-no"));
  assert.ok(!page.includes(W.again) && !page.includes(W.cannot));
});

test("a yes is not offered for what cannot be read", async () => {
  const page = await draw("bg", card("unread", much()));
  assert.ok(page.includes(W.cannot) && page.includes("hooks.json"));
  assert.ok(!page.includes("trust-yes") && page.includes("trust-no") && !page.includes(W.withYes) && !page.includes(W.only));
});

test("the person is told that something has changed", async () => assert.ok((await draw("bg", card("again", much(), true))).includes(W.again)));

test("the folders are named when it is not only the one of the project", async () => {
  assert.ok(!(await draw("bg", card("one", much()))).includes(W.folders));
  const page = await draw("bg", card("above", { ...much(), folders: ["C:\\Trial\\.codex"] }));
  assert.ok(page.includes(W.folders) && page.includes("C:\\Trial\\.codex"));
});
