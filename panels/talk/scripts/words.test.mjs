// The two languages of a conversation: nothing missing, and the true pages in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test, after, before } from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { pieces } from "../../../words/both.ts";
import { bothLanguages, inLanguage } from "../../overview/scripts/pages.mjs";
import { fillOf, spanOf, W, whenOf } from "../src/words.ts";
import { openPages, pagesOf } from "./pages.mjs";

let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

test("every text in both languages has the two, with the same things put in it", () =>
  // Only signs around a name, and an hour that ends with its „ч.“ only in Bulgarian.
  assert.deepEqual(faultsOf(W, ["quotes"]), ["when: ends in another way"]));

test("not one Bulgarian letter of the common part is left on its English pages", async () => {
  const all = pagesOf();
  assert.ok(all.length > 150);
  await bothLanguages(pages, all);
});

test("the language is that of the window, also through the link of the package", async () => {
  assert.equal(W.copied, "Копирано");
  assert.equal(await inLanguage("en", () => W.copied), "Copied");
});

test("a moment, a span and a number are written as in each language", async () => {
  const { sizeOf } = await pages.load("pictures.ts");
  const at = new Date(2026, 11, 28, 9, 5).getTime();
  const say = () => [whenOf(at), spanOf(3_900_000), spanOf(303_000), spanOf(0), fillOf({ used: 1234, whole: 200_000 }), fillOf({ used: 7, whole: null }), sizeOf(2_400_000)].map((text) => text.replaceAll("\u00a0", " "));
  assert.deepEqual(await inLanguage("bg", say), ["28.12.2026 г. в 09:05 ч.", "1 ч 5 мин", "5 мин 3 с", "под 1 с", "1% (1 234 от 200 000 токена)", "7 токена", "2,3 MB"]);
  assert.deepEqual(await inLanguage("en", say), ["28/12/2026 at 09:05", "1 h 5 min", "5 min 3 s", "under 1 s", "1% (1,234 of 200,000 tokens)", "7 tokens", "2.3 MB"]);
});

test("a picture that is not taken is told in each language", async () => {
  const { refusal, tooMany } = await pages.load("pictures.ts");
  const say = () => [refusal("a.bmp", "kind"), refusal("a.png", "moon"), tooMany(1), tooMany(3)];
  assert.equal((await inLanguage("bg", say))[0], "a.bmp: не е добавен. Стават само картини PNG, JPEG, GIF и WebP.");
  assert.match((await inLanguage("bg", say))[3], / 3 картини не са добавени\.$/);
  assert.match((await inLanguage("en", say)).join("\n"), /^a\.bmp: not added\..*\na\.png: .* could not be read\.\n.* One picture was not added\.\n.* 3 pictures were not added\.$/);
});

test("a sentence with two things in it is in its pieces, in the order of each language", () => {
  assert.deepEqual(pieces(2, (a, b) => `From ${b} to ${a}.`), ["From ", 1, " to ", 0, "."]);
  assert.deepEqual(pieces(1, (a) => a), [0]);
});

test("no text of the common part stands outside words.ts", () => {
  const src = join(import.meta.dirname, "../src");
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const found = readdirSync(src).filter((name) => name !== "words.ts" && /[Ѐ-ӿ]/.test(code(readFileSync(join(src, name), "utf8"))));
  assert.deepEqual(found, []);
});
