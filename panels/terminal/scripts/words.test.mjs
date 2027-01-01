// The two languages of the panel: nothing missing, and the true pages in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { pieces } from "../../../words/both.ts";
import { faultsOf } from "../../../words/faults.mjs";
import { bothLanguages, inLanguage } from "../../overview/scripts/pages.mjs";
import { brought, divided, WENT } from "../src/starts.ts";
import { W } from "../src/words.ts";
import { openPages, pagesOf } from "./pages.mjs";

let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

test("every text is there in both languages, with the same things put in it", () =>
  // A date is only numbers, and an hour ends with its „ч.“ only in Bulgarian.
  assert.deepEqual(faultsOf(W, ["before.day"]), ["before.when: ends in another way"]));

test("not one Bulgarian letter of the panel is left on its English pages", () => bothLanguages(pages, pagesOf()));

test("the line under the text from before is in the language of the moment when it is written", async () => {
  const line = (before) => () => divided({ text: "", cut: false, at: 0, when: W.before.when("28", "14:55"), before });
  assert.equal(await inLanguage("bg", line("closing")), "──── Дотук е текст отпреди затварянето, 28 г. в 14:55 ч. ────");
  assert.equal(await inLanguage("bg", line("start")), "──── Дотук е текст отпреди пускането, 28 г. в 14:55 ч. ────");
  assert.equal(await inLanguage("en", line("start")), "──── Up to here: text from before the start, 28 at 14:55 ────");
});

test("the line of another computer is found in every language: it is one text", async () => {
  for (const language of ["bg", "en"]) assert.equal(await inLanguage(language, () => brought(`dir\n${WENT}\nmore`)), `dir\n${WENT}`);
});

test("a sentence is parted where something of it is drawn in its own way", async () => {
  assert.deepEqual(await inLanguage("en", () => pieces(2, W.link.openNetwork)), ["Open a page from ", 0, " (on the network: ", 1, ") in the browser?"]);
});

// What is read again: the word for a line in what a program prints, and the line that Rust writes in a kept text.
test("no text of the panel stands outside words.ts", () => {
  const src = join(import.meta.dirname, "../src");
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const found = readdirSync(src).filter((name) => name !== "words.ts" && /[Ѐ-ӿ]/.test(code(readFileSync(join(src, name), "utf8"))));
  assert.deepEqual(found, ["links.ts", "starts.ts"]);
});
