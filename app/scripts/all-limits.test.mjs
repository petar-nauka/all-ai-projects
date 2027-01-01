// The limits of all accounts on one page: `npm test`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { faultsOf } from "desk-words/faults";
import { cellOf, letLimitsLineOf, limitsOfAll, lineOf, readLimitsOf, shortOfAccount } from "../src/lib/all-limits.ts";
import { A } from "../src/lib/all-limits-words.ts";

const NOW = new Date(2026, 11, 31, 8, 0).getTime();
const HOUR = 3_600_000;
const at = (day, hour, minute = 0) => new Date(2026, 11, day, hour, minute).getTime() / 1000;
const one = (with_) => ({ minutes: 300, model: null, used: 42, near: null, resetsAt: at(31, 10, 30), at: NOW - 60_000, from: "codex", ...with_ });
const week = (with_) => one({ minutes: 10_080, used: 12, resetsAt: at(33, 9), ...with_ });
const words = (cell) => [cell.thick, cell.rest, cell.mark];

test("a cell says what is left and when it begins anew", () => {
  assert.deepEqual(words(cellOf(one({}), NOW)), ["остават 58%", "отначало в 10:30", ""]);
  assert.deepEqual(words(cellOf(week({}), NOW)), ["остават 88%", "отначало на 02.01. в 09:00", ""]);
  assert.deepEqual(words(cellOf(one({ used: 91 }), NOW)), ["остават 9%", "отначало в 10:30", "little"]);
  assert.deepEqual(words(cellOf(one({ used: 95, near: "reached" }), NOW)), ["стигнат е", "отначало в 10:30", "reached"]);
  assert.deepEqual(words(cellOf(one({ used: null, near: "far" }), NOW)), ["няма процент", "лимитът не е стигнат, отначало в 10:30", ""]);
  assert.deepEqual(words(cellOf(one({ used: null, near: "little" }), NOW)), ["остава малко", "отначало в 10:30", "little"]);
  assert.deepEqual(words(cellOf(one({ used: null, resetsAt: null }), NOW)), ["няма процент", "", ""]);
});

test("a window that begins anew while the page is open loses its number", () => {
  const five = one({ used: 100 });
  assert.equal(cellOf(five, NOW).mark, "reached");
  const later = cellOf(five, NOW + 2.5 * HOUR);
  assert.deepEqual(words(later), ["започна отначало в 10:30", "оттогава няма ново число", ""]);
  assert.doesNotMatch(JSON.stringify(later), /%/);
});

test("a row is old when something that still counts was told long ago", () => {
  assert.equal(lineOf([one({}), week({})], NOW).old, false);
  assert.equal(lineOf([one({}), week({ at: NOW - 16 * 60_000 })], NOW).old, true);
  // Its number is gone already, and that is said in its place.
  assert.equal(lineOf([one({ resetsAt: at(31, 7), at: NOW - 3 * HOUR })], NOW).old, false);
  assert.equal(lineOf([], NOW).old, false);
});

test("each limit has its place, one age stands once, and another window is not lost", () => {
  const all = [one({}), week({}), week({ model: "Fable", used: 2 }), one({ minutes: 43_200 })];
  const line = lineOf(all, NOW);
  assert.deepEqual([line.five.name, line.week.name, line.others.map((o) => o.name), line.age], ["5 часа", "Седмица", ["Седмица за Fable", "30 дни"], "преди 1 минута"]);
  assert.equal(lineOf([one({}), week({ at: NOW - HOUR })], NOW).age, "");
  const none = lineOf([], NOW);
  assert.deepEqual([none.five, none.week, none.others], [null, null, []]);
});

test("beside an account that is chosen stands the short form, with its age when it is old", () => {
  assert.equal(shortOfAccount([one({}), week({})], NOW), "5 часа: още 58% · Седмица: още 88%");
  assert.equal(shortOfAccount([one({ at: NOW - HOUR }), week({ at: NOW - 6 * HOUR })], NOW), "5 часа: още 58% · Седмица: още 88%, казано преди 6 часа");
  assert.equal(shortOfAccount([], NOW), "");
  // Of a window that has passed there is nothing to say.
  assert.equal(shortOfAccount([one({ resetsAt: at(31, 7), at: NOW - 6 * HOUR })], NOW), "");
});

test("no text of the page proposes another account", () => {
  const all = Object.values(A).map((text) => (typeof text === "function" ? text("x", "y") : text));
  for (const text of all) assert.doesNotMatch(text, /друг акаунт|премини|смени|избери|препоръ/i);
});

test("every text stands in both languages, and in English no Bulgarian letter is left", () => {
  assert.deepEqual(faultsOf(A), []);
  globalThis.deskLanguage = () => "en";
  const all = [one({}), week({ used: null, near: "far", at: NOW - HOUR })];
  const line = lineOf(all, NOW);
  const short = shortOfAccount(all, NOW);
  delete globalThis.deskLanguage;
  assert.deepEqual([words(line.five), words(line.week)], [["58% left", "resets at 10:30", ""], ["no percentage", "the limit is not reached, resets on 2 Jan at 09:00", ""]]);
  assert.equal(short, "5 hours: 58% left · Week: no percentage, reported 1 hour ago");
});

test("the program is asked by the names that it has", async () => {
  globalThis.window = { __TAURI_INTERNALS__: { invoke: (name, given) => Promise.resolve([name, given]) } };
  const all = [await limitsOfAll(), await readLimitsOf("codex-work"), await letLimitsLineOf("claude-work", true)];
  delete globalThis.window;
  assert.deepEqual(all, [["limits_of_all", {}], ["read_limits_of", { account: "codex-work" }], ["let_limits_line_of", { account: "claude-work", on: true }]]);
});
