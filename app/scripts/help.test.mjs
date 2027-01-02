// „Помощ“: both languages say the same, and each name of a button is one that the program has:
// node --test scripts/help.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { asText, piecesOf, questionsFrom, search } from "../../portable/help.ts";
import { inLanguage } from "../../panels/overview/scripts/pages.mjs";
import { openPages } from "./pages.mjs";
import { wordsOf } from "./program-words.mjs";

const read = (name) => readFileSync(join(import.meta.dirname, "../../portable", name), "utf8");
const [BG, EN] = ["help-bg.txt", "help-en.txt"].map((name) => questionsFrom(read(name)));
/** Names that come with the work of another session: once the program has them, this test wants them out of here. */
const TO_COME = [];

let pages, words;
before(async () => {
  pages = await openPages();
  words = await wordsOf(pages);
});
after(() => pages?.close());

const linesOf = (one) => [one.about, ...one.steps, ...one.told, one.rare ?? ""];
const namesIn = (one) => linesOf(one).flatMap(piecesOf).filter(({ name }) => name).map(({ text }) => text.slice(1, -1));
/** Where the program has this name. */
const places = (name, language) => words.filter((one) => one[language].replace(/^● |^[✓] /, "") === name).map(({ where }) => where);

test("the two languages have the same questions, with the same page, steps and warnings", () => {
  const shape = (all) => all.map((one) => [one.id, one.page, one.part, one.steps.length, one.told.length, !!one.rare]);
  assert.deepEqual(shape(EN), shape(BG));
  assert.ok(BG.length >= 40 && BG.length <= 49, String(BG.length));
  for (const one of BG) assert.ok(one.steps.length >= 1 && one.steps.length <= 6, one.id);
  for (const one of EN) assert.doesNotMatch([one.group, one.title, one.also, ...linesOf(one)].join(" "), /[Ѐ-ӿ]/, one.id);
  // A key, a command and an address are the same in both.
  const same = (one) => linesOf(one).join(" ").match(/Ctrl\+(Shift\+)?\S|%\S+%|\/logout|\.env|ollama\.com|antigravity\.google\S+|\bagy\b(?: update)?|\/model|\b1\.6\.7\b|\b2\.6\.7\b|Project Harness/g) ?? [];
  BG.forEach((one, n) => assert.deepEqual(same(EN[n]).sort(), same(one).sort(), one.id));
});

test("each name between quotation marks is one that the program has, the same one in both languages", () => {
  const faults = [];
  BG.forEach((one, n) => {
    const [bg, en] = [namesIn(one), namesIn(EN[n])];
    if (bg.length !== en.length) return faults.push(`${one.id}: ${bg} / ${en}`);
    const left = [...en];
    for (const name of bg) {
      const coming = TO_COME.find(([first]) => first === name);
      const at = coming ? left.indexOf(coming[1]) : left.findIndex((other) => places(name, "bg").some((where) => places(other, "en").includes(where)));
      if (at < 0) faults.push(`${one.id}: „${name}“ ${places(name, "bg").length ? `is in the program, but not with one of ${left}` : "is not in the program"}`);
      else left.splice(at, 1);
    }
  });
  assert.deepEqual(faults, []);
});

test("a name that was to come is in the program no longer only here", () => {
  assert.deepEqual(TO_COME.filter(([bg]) => places(bg, "bg").length), []);
});

test("each page that an answer leads to is one of the program", async () => {
  const { FOUND_PAGES } = await pages.load("lib/pageNames.ts");
  assert.deepEqual(BG.filter((one) => one.page && !FOUND_PAGES.includes(one.page)).map(({ id, page }) => [id, page]), []);
});

test("the search finds by the words that one would type, in both languages, and first what the question is about", () => {
  for (const [typed, id] of [
    ["друг модел", "other-model"], ["как да пусна друг модел", "other-model"], ["hugging face", "other-model"], ["апи ключ", "key"], ["ключ", "key"], ["n8n", "tools"],
    ["кой ме чака", "waiting"], ["парола", "lock-keys"], ["безплатно", "free-model"], ["цена", "cost"], ["шрифт", "look"], ["големи букви", "look"], ["usb", "another-computer"],
    ["лимит", "limits"], ["бавно", "processes"], ["ъпдейт", "new-version"], ["прокси", "trouble"], ["къде е", "where"], ["снимка", "give"], ["gemini", "antigravity"], ["google", "antigravity"], ["agy", "antigravity"], ["antigravity", "antigravity"], ["абонамент от google", "antigravity"], ["изтриване на сесия", "close-session"],
  ]) assert.equal(search(BG, typed)[0]?.id, id, `${typed}: ${search(BG, typed).slice(0, 4).map((one) => one.id)}`);
  for (const [typed, id] of [["another model", "other-model"], ["api key", "key"], ["gemini subscription", "antigravity"], ["agy", "antigravity"], ["dark", "look"], ["who needs me", "waiting"], ["uninstall", "remove-all"], ["backup", "another-computer"]])
    assert.equal(search(EN, typed)[0]?.id, id, `${typed}: ${search(EN, typed).slice(0, 4).map((one) => one.id)}`);
  assert.deepEqual(search(BG, "кракозябра"), []);
  assert.equal(search(BG, "  ").length, BG.length);
  assert.deepEqual(search(BG, "", true), []);
});

test("the page: closed questions in their groups, one answer open, its way on, and the button to the page", async () => {
  const draw = (open) => pages.draw(["help", "lib/HelpPage.svelte", { back: { words: "← X", go() {} }, open, go() {} }, {}]);
  const closed = await draw(null);
  assert.equal(closed.match(/data-question=/g).length, BG.length);
  assert.doesNotMatch(closed, /aria-expanded="true"|class="answer/);
  const page = await draw("key");
  assert.equal(page.match(/aria-expanded="true"/g).length, 1);
  assert.match(page, /<b[^>]*>„Добави тайна“<\/b>/);
  assert.match(page, /data-do="to-page"[^>]*>Отвори „Тайни“</);
  assert.doesNotMatch(await draw("session"), /data-do="to-page"/);
  assert.match(await draw("data"), /„Прочети ме“, точка 6/);
  assert.doesNotMatch(await draw("start"), /\{\{/);
  await inLanguage("en", async () => assert.doesNotMatch((await draw("key")).replace("← X", ""), /[Ѐ-ӿ]/));
});

test("for „Прочети ме“ it is plain text, without what stands there whole elsewhere", () => {
  for (const all of [BG, EN]) {
    const text = asText(all);
    assert.doesNotMatch(text, /[„“”]|\n{3}|^[#?!~]/m);
    for (const one of all) assert.equal(text.includes(one.title), !one.part, one.id);
  }
});

test("a source that is written wrong stops the making", () => {
  const good = "# Г\n## a\nКак?\n? д\nЗа.\n1) Едно.\n";
  assert.equal(questionsFrom(good).length, 1);
  for (const [why, bad] of [["the same name", good + good.slice(4)], ["no other words", good.replace("? д\n", "")], ["a step is missing", good + "3) Три.\n"], ["two sentences", good + "Още.\n"], ["no group", good.slice(4)]])
    assert.throws(() => questionsFrom(bad), Error, why);
});
