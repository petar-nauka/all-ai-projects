// The two languages of the panel: nothing missing, and the true pages in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { bothLanguages, inLanguage, noBlankButton } from "../../overview/scripts/pages.mjs";
import { W, clockOf, dateOf, limitsLine, momentOf } from "../src/words.ts";
import { openPages, pagesOf } from "./pages.mjs";

let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

/** Names that are the same in both languages. */
const ALIKE = ["codex", "version", "commit", "reviewed.commit", "reviewed.commitNamed", "who.next"];
test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W, ALIKE), []));

test("not one Bulgarian letter of the panel is left on its English pages", async () => {
  const all = await pagesOf(pages);
  assert.ok(all.length > 200);
  await bothLanguages(pages, all);
});

test("every button has its words", async () => noBlankButton(pages, await pagesOf(pages)));

test("a moment is written as in each language", async () => {
  const at = new Date(2026, 11, 27, 9, 5);
  const seconds = at.getTime() / 1000;
  const say = () => [momentOf(seconds), dateOf(seconds)];
  assert.deepEqual(await inLanguage("bg", say), ["нд 27.12, 09:05", "27.12.2026, 09:05"]);
  assert.deepEqual(await inLanguage("en", () => [...say(), clockOf(at)]), ["Sun 27/12, 09:05", "27/12/2026, 09:05", "09:05"]);
  const primary = { usedPercent: 80, minutes: 300, resetsAt: seconds, at: seconds };
  const all = [{ id: "codex", name: null, primary, secondary: null, own: null, credits: null, reached: null, spendingReached: null }];
  assert.equal(
    await inLanguage("en", () => limitsLine({ all, none: false, why: null }).text),
    "Little is left. Used of the limit: 80% in 5 hours (resets on Sun 27/12, 09:05) · read on Sun 27/12, 09:05",
  );
});

test("no text of the panel stands outside words.ts", () => {
  const src = join(import.meta.dirname, "../src");
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const found = readdirSync(src).filter((name) => name !== "words.ts" && /[Ѐ-ӿ]/.test(code(readFileSync(join(src, name), "utf8"))));
  assert.deepEqual(found, []);
});
