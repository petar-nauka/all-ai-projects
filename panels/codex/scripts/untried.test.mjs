// A Codex that is newer than those that were tried: the question, and what is said when it speaks otherwise.
import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { bothLanguages, inLanguage } from "../../overview/scripts/pages.mjs";
import { W } from "../src/words.ts";
import { openPages } from "./pages.mjs";

let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

const card = (more = {}) => ["card", "UntriedCard.svelte", { found: "0.181.0", answer() {}, ...more }];
const draw = (page) => inLanguage("bg", () => pages.draw(page));

test("the card has no Bulgarian letter in English", () => bothLanguages(pages, [card({ terminal() {} })]));

test("the version is named, both ways are there, and a press that came too early decides nothing", async () => {
  const page = await draw(card({ terminal() {} }));
  assert.ok(page.includes("<b>0.181.0</b>") && page.includes(W.untried.yes) && page.includes(W.untried.terminal), page);
  assert.equal(page.match(/<button[^>]* disabled/g)?.length, 2);
});

test("where the window has no terminal none is offered", async () => assert.ok(!(await draw(card())).includes("in-terminal")));
