// The two languages of the panel: nothing missing, and the true pages in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { sinceShort, sinceWhen, viewOf } from "../src/drawn.ts";
import { W } from "../src/words.ts";
import { bothLanguages, inLanguage } from "./pages.mjs";
import { openPages, pagesOf } from "./screens.mjs";

let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W), []));

test("not one Bulgarian letter of the panel is left on its English pages", () => bothLanguages(pages, pagesOf()));

test("since when, in the language of the moment", async () => {
  const then = new Date(2025, 1, 3, 9, 5).getTime();
  const [same, other] = [new Date(2025, 1, 3, 20), new Date(2025, 1, 4)];
  const all = () => [sinceWhen(then), sinceShort(then, same), sinceShort(then, other), sinceWhen(null)];
  assert.deepEqual(await inLanguage("bg", all), ["от 3 февруари, 09:05", "от 09:05", "от 3.02", ""]);
  assert.deepEqual(await inLanguage("en", all), ["since 3 February, 09:05", "since 09:05", "since 3 Feb", ""]);
});

test("a session that is closed while it is drawn says so", async () => {
  const last = { group: "works", where: { project: 1, session: 2, task: null }, projectName: null, sessionName: "One", accountName: "Work", taskName: null, question: null, words: "", short: "", since: null, kept: false };
  const label = () => viewOf(undefined, last, undefined).label;
  assert.equal(await inLanguage("bg", label), "проект без име, One. Затворена. Work");
  assert.equal(await inLanguage("en", label), "project without a name, One. Closed. Work");
});

test("no text of the panel stands outside words.ts", () => {
  const src = join(import.meta.dirname, "../src");
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const found = readdirSync(src).filter((name) => name !== "words.ts" && /[Ѐ-ӿ]/.test(code(readFileSync(join(src, name), "utf8"))));
  assert.deepEqual(found, []);
});
