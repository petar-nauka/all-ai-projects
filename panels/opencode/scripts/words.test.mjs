// Every card and every line of a conversation with OpenCode, drawn without a window: each is in both languages, and no button
// is without its words.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { bothLanguages, buttonsOf, noBlankButton } from "../../overview/scripts/pages.mjs";
import { W } from "../src/words.ts";
import { openPages, PAID, pagesOf } from "./pages.mjs";

let pages, all;
before(async () => {
  pages = await openPages();
  all = await pagesOf(pages);
});
after(() => pages?.close());

test("not one Bulgarian letter of the panel is left on its English pages", () => bothLanguages(pages, all));

test("every button has its words", () => noBlankButton(pages, all));

test("a button that starts says what it costs: in the words of the window, and without them in those of the panel", async () => {
  const names = { "go-on": ["goOn", "begin"], "fresh-now": ["fresh"], fresh: ["fresh"] };
  const seen = new Set();
  for (const page of all) {
    const words = PAID[page[0].split(", ")[1]]?.words ?? W.paid;
    for (const [what, said] of buttonsOf(await pages.draw(page))) {
      if (!names[what]) continue;
      assert.ok(names[what].some((one) => words[one] === said), `${page[0]}: „${what}“ says „${said}“`);
      seen.add(`${page[0].split(",")[0]} ${what}`);
    }
  }
  for (const one of ["return fresh", "ended go-on", "ended fresh", "endedFresh fresh", "returns go-on", "returns fresh-now", "new go-on"]) assert.ok(seen.has(one), `${one} was not drawn`);
});
