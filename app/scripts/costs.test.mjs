// „Колко струва“ without a window: the sums of 7 and 30 days, that nothing unknown becomes 0, and the table for a
// sheet. All numbers, projects and accounts are made up: node --test scripts/costs.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { firstOf, sumsOf } from "../src/lib/costs/costs.ts";
import { tableOf } from "../src/lib/costs/table.ts";
import { C, longWords, moneyWords, tokenWords } from "../src/lib/costs/words.ts";

const HOUR = 3_600_000;
const day = (more = {}) => ({ projects: {}, accounts: {}, sessions: [], spent: [], ...more });
const worked = (s, p, works, more = {}) => ({ s, p, a: "claude-work", g: "claude", works, waits: 0, turns: 2, heard: true, ...more });
const claude = (s, p, sent, answered, cached, more = {}) => ({ s, p, a: "claude-work", g: "claude", on: "claude", m: "opus", sent, answered, cached, ...more });
const paid = (s, p, whole, answered, cost, more = {}) => ({ s, p, a: "ollama", g: "opencode", on: "ollama-cloud", m: "glm", whole, answered, ...(cost !== null && { cost }), ...more });
const costs = (days, more = {}) => ({ today: "2027-02-01", since: { hours: "2026-12-20", tokens: "2026-12-31" }, counts: true, records: true, days, undated: [], trouble: null, ...more });
const of = (all, project, period = 7) => sumsOf(all, period).projects.find((one) => one.project === project);

test("a period has so many days with today, over the end of a month and of a year", () => {
  assert.equal(firstOf("2027-02-01", 7), "2027-01-26");
  assert.equal(firstOf("2027-01-05", 30), "2026-12-07");
  const all = costs({
    "2027-01-25": day({ projects: { 7: HOUR }, sessions: [worked(1, 7, HOUR)], spent: [claude(1, 7, 1, 1, 1)] }),
    "2027-01-26": day({ projects: { 7: HOUR }, sessions: [worked(1, 7, HOUR)], spent: [claude(1, 7, 10, 10, 10)] }),
  });
  assert.equal(of(all, 7, 7).tokens.n, 20);
  assert.equal(of(all, 7, 30).tokens.n, 22);
});

test("two sessions side by side count once in the project and each in the hours of the sessions", () => {
  const two = [worked(1, 7, 3 * HOUR), worked(2, 7, 2 * HOUR)];
  const all = costs({
    "2027-01-31": day({ projects: { 7: 3 * HOUR }, accounts: { 7: { "claude-work": 3 * HOUR } }, sessions: two, spent: [claude(1, 7, 1, 1, 1), claude(2, 7, 1, 1, 1)] }),
    "2027-02-01": day({ projects: { 7: HOUR }, accounts: { 7: { "claude-work": HOUR } }, sessions: [worked(1, 7, HOUR)], spent: [claude(1, 7, 1, 1, 1)] }),
  });
  const one = of(all, 7);
  assert.deepEqual([one.time, one.sessions, one.together, one.turns], [{ n: 4 * HOUR, least: false }, 2, { n: 6 * HOUR, least: false }, 6]);
  assert.deepEqual(one.parts.map((part) => [part.account, part.time.n, part.sessions]), [["claude-work", 4 * HOUR, 2]]);
});

test("the tokens of a subscription and of another model are never added up", () => {
  const all = costs({
    "2027-02-01": day({ sessions: [worked(1, 7, HOUR), worked(2, 7, HOUR, { a: "ollama", g: "opencode" })], spent: [claude(1, 7, 80, 20, 900), paid(2, 7, 5000, 100, 3e9)] }),
  });
  const one = of(all, 7);
  assert.deepEqual([one.tokens, one.cached, one.others], [{ n: 100, least: false }, { n: 900, least: false }, { n: 5100, least: false }]);
  assert.deepEqual(one.money, { n: 3e9, least: false, most: 0, free: false });
  // Another model inside Claude Code is not of the subscription either.
  const inside = of(costs({ "2027-02-01": day({ sessions: [worked(1, 7, HOUR)], spent: [paid(1, 7, 500, 10, null, { g: "claude", on: "openrouter" })] }) }), 7);
  assert.deepEqual([inside.tokens, inside.others.n], [null, 510]);
});

test("what is not known is said so, and is never 0", () => {
  const terminal = of(costs({ "2027-02-01": day({ projects: { 7: HOUR }, sessions: [worked(1, 7, HOUR)] }) }), 7);
  assert.deepEqual(terminal.tokens, { n: null, least: false });
  const both = of(costs({ "2027-02-01": day({ sessions: [worked(1, 7, HOUR), worked(2, 7, HOUR)], spent: [claude(1, 7, 5, 5, 0)] }) }), 7);
  assert.deepEqual(both.tokens, { n: 10, least: true });
  // The same session told its tokens yesterday, and worked in a terminal today.
  const moved = of(costs({ "2027-01-31": day({ sessions: [worked(1, 7, HOUR)], spent: [claude(1, 7, 5, 5, 0)] }), "2027-02-01": day({ sessions: [worked(1, 7, HOUR)] }) }), 7);
  assert.equal(moved.tokens.least, true);
  const deaf = of(costs({ "2027-02-01": day({ sessions: [worked(1, 7, 0, { heard: false, turns: 0 })] }) }), 7);
  assert.deepEqual([deaf.time, deaf.together], [{ n: null, least: false }, { n: null, least: false }]);
  const noDays = of(costs({ "2027-02-01": day({ spent: [claude(1, 7, 5, 5, 0)] }) }), 7);
  assert.deepEqual([noDays.time.n, noDays.sessions], [null, 1]);
  const noPrice = of(costs({ "2027-02-01": day({ spent: [paid(1, 7, 5, 5, null)] }) }), 7);
  assert.equal(noPrice.money.n, null);
  const half = of(costs({ "2027-02-01": day({ spent: [paid(1, 7, 5, 5, null, { m: "a" }), paid(1, 7, 5, 5, 10, { unknown: 1, most: 40 })] }) }), 7);
  assert.deepEqual(half.money, { n: 10, least: true, most: 40, free: false });
});

test("before the counting, and when it is switched off, nothing is called missing", () => {
  const days = { "2027-01-30": day({ sessions: [worked(1, 7, HOUR)] }), "2027-02-01": day({ sessions: [worked(1, 7, HOUR)], spent: [claude(1, 7, 5, 5, 0)] }) };
  assert.equal(of(costs(days, { since: { tokens: "2027-02-01" } }), 7).tokens.least, false);
  assert.equal(of(costs({ "2027-02-01": days["2027-01-30"] }, { counts: false }), 7).tokens, null);
});

test("a model on this computer is free, and what had been spent before is in no sum", () => {
  const all = costs({ "2027-02-01": day({ spent: [paid(1, 7, 5, 5, null, { on: "ollama-here" })] }) }, { undated: [paid(1, 7, 1000, 1, 9e9), paid(3, 8, 1, 1, 1)] });
  assert.deepEqual(of(all, 7).money, { n: 0, least: false, most: 0, free: true });
  assert.equal(of(all, 7).before[0].sum.cost, 9e9);
  assert.equal(of(all, 8).time.n, 0);
  assert.equal(sumsOf(all, 7).all.others.n, 10);
});

test("the sum of all says at least when one of them is not known", () => {
  const all = costs({
    "2027-02-01": day({ projects: { 7: HOUR, 8: 2 * HOUR }, sessions: [worked(1, 7, HOUR), worked(2, 8, 2 * HOUR), worked(3, 9, 0, { heard: false })], spent: [claude(1, 7, 1, 1, 0), claude(2, 8, 1, 1, 0)] }),
  });
  const { all: sum, projects } = sumsOf(all, 7);
  assert.deepEqual(projects.map((one) => one.project), [8, 7, 9]);
  assert.deepEqual([sum.time, sum.sessions, sum.tokens], [{ n: 3 * HOUR, least: true }, 3, { n: 4, least: true }]);
});

test("the numbers are said in both languages, and no cost becomes 0", () => {
  assert.deepEqual(faultsOf(C), []);
  for (const [language, expected] of [["bg", ["2 ч 5 мин", "под минута", "0,15 $", "0,0001 $", "0,00 $"]], ["en", ["2 h 5 min", "under a minute", "$0.15", "$0.0001", "$0.00"]]]) {
    globalThis.deskLanguage = () => language;
    assert.deepEqual([longWords(2 * HOUR + 5 * 60_000), longWords(1), moneyWords(150_000_000), moneyWords(1), moneyWords(0)], expected);
    assert.match(tokenWords(2_940_000), language === "bg" ? /^2,9\s?млн\.?$/ : /^2\.9\s?[mM]n?$/);
  }
  delete globalThis.deskLanguage;
});

const names = { project: (id) => `=Проект\t${id}`, account: () => "Работа", program: () => "Claude Code", platform: (id) => id ?? "" };
test("the table has a kind for each row, empty cells for what is not known, and no formula", () => {
  const all = costs({ "2027-02-01": day({ projects: { 7: 1.5 * HOUR }, accounts: { 7: { "claude-work": 1.5 * HOUR } }, sessions: [worked(1, 7, 1.5 * HOUR)], spent: [claude(1, 7, 80, 20, 900)] }) }, { undated: [paid(1, 7, 10, 1, 2e9)] });
  const rows = tableOf(sumsOf(all, 7), all.today, names).split("\r\n").map((row) => row.split("\t"));
  assert.ok(rows.every((row) => row.length === rows[0].length));
  assert.deepEqual(rows.slice(1).map((row) => row[0]), ["проект", "акаунт", "модел", "преди броенето", "всички"]);
  const at = (row, name) => rows[row][rows[0].indexOf(name)];
  assert.equal(at(1, "Проект"), " =Проект 7");
  assert.equal(at(1, "Часове"), "1,50");
  assert.deepEqual(["Изпратени", "Изпратени с повторените", "Отговорени", "Повторени от паметта", "Долари"].map((name) => at(3, name)), ["80", "", "20", "900", ""]);
  assert.deepEqual([at(4, "От"), at(4, "Долари")], ["", "2,0000"]);
  const terminal = costs({ "2027-02-01": day({ sessions: [worked(1, 7, 0, { heard: false })] }) });
  const row = tableOf(sumsOf(terminal, 7), all.today, names).split("\r\n")[1].split("\t");
  assert.deepEqual([row[8], row.at(-1)], ["", "часовете са поне; токените са поне"]);
});

let pages, costsDesk;
before(async () => {
  const files = { "": {
    "../AccountParts.svelte": "export default () => {};",
    "../desk": `export const clients = { "claude-code": "Claude Code", codex: "Codex", opencode: "OpenCode" }, accountName = (label) => label;`,
    "../modelPlaces": "export const titleOf = (place) => place.name;",
    "../room.svelte": `export const room = { projects: [{ id: 7, name: "First" }], places: [{ id: "ollama-cloud", name: "Ollama" }], profileLabel: (id) => id };`,
  } };
  pages = await openPages(join(import.meta.dirname, ".."), { files });
  ({ costsDesk } = await pages.load("lib/costs/desk.svelte.ts"));
});
after(() => pages?.close());

test("the page: the sums, what is inside a project, and its words in both languages", async () => {
  costsDesk.costs = costs(
    { "2027-02-01": day({ projects: { 7: HOUR }, accounts: { 7: { "claude-work": HOUR } }, sessions: [worked(1, 7, HOUR), worked(2, 7, HOUR)], spent: [claude(1, 7, 80, 20, 900), paid(3, 7, 5000, 100, 3e9, { unknown: 1, most: 1e9 }), { s: 1, p: 7, g: "helper", on: "ollama-cloud", m: "glm", whole: 5, answered: 5, cost: 1e7 }] }) },
    { undated: [paid(1, 7, 10, 1, 2e9)], records: false },
  );
  costsDesk.open = new Set([7]);
  const page = ["the costs", "lib/costs/CostsPage.svelte", { back: { words: "←", go() {} }, copy: async () => {} }, {}];
  const html = await pages.draw(page);
  const text = html.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ");
  for (const words of ["First", "поне 100", "поне 3,01 $", "и още най-много 1,00 $", "1 въпрос без брой", "Помощници", "Преди броенето", "Не е сметка за плащане", "Дните не се записват"]) assert.ok(text.includes(words), `${words}: ${text}`);
  await bothLanguages(pages, [page]);
  costsDesk.costs = costs({});
  assert.match(await pages.draw(page), /няма записана работа/);
  await bothLanguages(pages, [page]);
});
