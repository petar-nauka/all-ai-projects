// Every card and every line of a conversation with OpenCode, drawn without a window: each is in both languages, and no button
// is without its words.
import assert from "node:assert/strict";
import { after, before, test } from "node:test";
import { bothLanguages, buttonsOf, noBlankButton } from "../../overview/scripts/pages.mjs";
import { costLine, isEnv, priceLine, W, wantedOf } from "../src/words.ts";
import { openPages, PAID, pagesOf } from "./pages.mjs";

let pages, all;
before(async () => {
  pages = await openPages();
  all = await pagesOf(pages);
});
after(() => pages?.close());

test("not one Bulgarian letter of the panel is left on its English pages", () => bothLanguages(pages, all));

test("a price that nobody knows is not called free, and only this computer is free without „by the word of“", () => {
  const none = { cost: 0, into: 0, out: 0, unknown: 0, unknownAtMost: 0 };
  const some = { ...none, into: 900, out: 100 };
  const model = { model: "m", service: "OpenRouter", here: false, price: null, priced: "" };
  const [unknown, free, here] = [model, { ...model, price: [0, 0] }, { ...model, service: "Ollama", here: true, price: [0, 0] }];
  assert.equal(priceLine(unknown), W.head.noPrice("OpenRouter"));
  assert.equal(priceLine(free), W.head.free("OpenRouter"));
  assert.equal(priceLine(here), W.head.here);
  assert.equal(costLine(some, unknown, false).at(-1), W.cost.noPrice);
  assert.equal(costLine(some, free, false).at(-1), W.cost.free);
  assert.deepEqual(costLine(none, unknown, false), [W.cost.nothing]);
  // What was paid with another model before stays in the line.
  assert.match(costLine({ ...some, cost: 2e9 }, unknown, false)[0], /2/);
  assert.match(costLine({ ...some, cost: 2e9 }, { ...model, price: [1, 1] }, false)[0], /2/);
});

test("what is asked is said in words, and never as something that this window does not know", async () => {
  const drawn = async (name) => (await pages.draw(all.find(([place]) => place.startsWith(`${name}, alone`)))).replace(/<[^>]*>/g, " ").replace(/\s+/g, " ");
  const [card, line] = [await drawn("asks"), await drawn("ready")];
  assert.match(card, /OpenCode иска да търси „n8n“ в текста на файловете чака теб Папка: C:\\p/);
  assert.match(card, /Търсенето прескача \.env и файловете, които обикновено пазят ключове/);
  for (const all of [card, line]) assert.doesNotMatch(all, /не познава: (?!2)/);
  assert.match(line, /ти разреши: търсене в текста на файловете: n8n/);
  assert.match(line, /Не е прочетен: тук \.env не се чете от модел\. config\/\.env/);
  assert.match(line, /Не е претърсен: .* не се търси\. config\/key\.pem/);
});

test("„until the end of the session“ stands only where it is offered, with what it means, and what was allowed can be taken back", async () => {
  const draw = async (name) => pages.draw(all.find(([place]) => place.startsWith(`${name}, alone`)));
  const cards = (await draw("asks")).split("data-request=").slice(1);
  const offered = cards.map((card) => card.match(/data-do="accept-session"[^>]*title="([^"]+)"/)?.[1] ?? null);
  assert.deepEqual(offered.slice(0, 4), [null, null, W.untilEnd.hint.command, W.untilEnd.hint.searches]);
  assert.deepEqual(cards.slice(0, 4).map((card) => card.includes(W.untilEnd.sameWords)), [false, false, true, false]);
  const text = (await draw("allowed")).replace(/<[^>]*>/g, " ").replace(/\s+/g, " ");
  assert.match(text, /Разрешено до края на сесията: 2 npm test C:\\p Питай пак Търсене на помощниците в проекта Питай пак/);
  assert.doesNotMatch(await draw("ready"), /until-end/);
});

test("a request that an earlier version kept reads as the new ones; a tool that nobody knows has no words", () => {
  const kept = { what: "търсене в текста на файловете", command: "n8n" };
  assert.deepEqual(wantedOf(kept).line, wantedOf({ ...kept, what: "grep" }).line);
  assert.equal(wantedOf({ what: "moon", command: null }), undefined);
  assert.equal(wantedOf({ what: "grep", command: "a\nb" }).whole, undefined);
});

test("only the files that OpenCode is told not to read are said to be such", () => {
  for (const path of [".env", "a/.ENV", "a\\.env.local", "prod.env", ".env/a.md", "a\\.ENV\\b.txt"]) assert.ok(isEnv(path), path);
  for (const path of [".env.example", "env", ".envrc", "a.md", "env/a.md", ".envrc/a.md"]) assert.ok(!isEnv(path), path);
});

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
