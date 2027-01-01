// The words about the limits of an account: `npm test`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { faultsOf } from "desk-words/faults";
import { ago, askLimits, limitsOf, nameOf, nothingYet, rowOf, rowsOf, shortOf, stepOf } from "../src/lib/limits.ts";
import { W } from "../src/lib/limits-words.ts";

const NOW = new Date(2026, 11, 30, 16, 0).getTime();
const at = (day, hour, minute = 0) => new Date(2026, 11, day, hour, minute).getTime() / 1000;
const one = (with_) => ({ minutes: 300, model: null, used: 42, near: null, resetsAt: at(30, 18, 30), at: NOW - 60_000, from: "codex", ...with_ });
const said = (row) => `${row.before}${row.thick}${row.after}`;
const TALK = { program: "Claude Code", way: "conversation" };
const TERMINAL = { program: "Claude Code", way: "terminal" };
const known = (all, talk = "free", with_ = {}) => ({ all, none: false, why: null, line: { can: true, on: false, heard: false }, talk, ...with_ });
const week = (with_) => one({ minutes: 10_080, resetsAt: at(31, 9), ...with_ });

test("what is left comes first, and the number of the program stays beside it", () => {
  assert.equal(said(rowOf(one({}), NOW)), "5 часа: остават 58% (използвани 42%), отначало в 18:30");
  assert.equal(said(rowOf(one({ minutes: 10_080, used: 12, resetsAt: at(31, 9) }), NOW)), "Седмица: остават 88% (използвани 12%), отначало на 31.12. в 09:00");
  // The two always make a hundred, and the last part of a percent is not promised.
  assert.equal(rowOf(one({ used: 42.5 }), NOW).thick, "остават 57%");
  assert.match(rowOf(one({ used: 42.5 }), NOW).after, /^ \(използвани 43%\)/);
  assert.equal(rowOf(one({ used: 99.4 }), NOW).thick, "остават 0%");
});

test("a window that has begun anew since then shows no number, neither open nor folded", () => {
  const old = one({ resetsAt: at(30, 15, 30), at: NOW - 3 * 3_600_000 });
  assert.equal(said(rowOf(old, NOW)), "5 часа: започна отначало в 15:30, оттогава няма ново число");
  assert.doesNotMatch(JSON.stringify(rowOf(old, NOW)), /%/);
  assert.equal(shortOf([old, one({ minutes: 10_080, used: 12 })], NOW), "Седмица: още 88%");
});

test("without a number it says that there is none, what holds, and when it begins anew", () => {
  const words = (near, with_) => rowOf(one({ used: null, near, ...with_ }), NOW);
  const all = ["far", "little", "reached", null];
  assert.deepEqual(all.map((near) => said(words(near, { resetsAt: at(31, 4, 20) }))), [
    "5 часа: няма процент. Claude Code каза само, че лимитът не е стигнат. Започва отначало на 31.12. в 04:20.",
    "5 часа: остава малко. Claude Code не каза колко точно. Започва отначало на 31.12. в 04:20.",
    "5 часа: лимитът е стигнат. Започва отначало на 31.12. в 04:20.",
    "5 часа: няма процент. Започва отначало на 31.12. в 04:20.",
  ]);
  assert.deepEqual(all.map((near) => said(words(near, { resetsAt: null }))), [
    "5 часа: няма процент. Claude Code каза само, че лимитът не е стигнат.",
    "5 часа: остава малко. Claude Code не каза колко точно.",
    "5 часа: лимитът е стигнат.",
    "5 часа: няма процент.",
  ]);
  assert.deepEqual(all.map((near) => words(near).mark), ["", "little", "reached", ""]);
  assert.deepEqual(all.map((near) => shortOf([one({ used: null, near })], NOW)), ["5 часа: без процент", "5 часа: остава малко", "5 часа: стигнат", "5 часа: без процент"]);
  for (const near of all) assert.doesNotMatch(JSON.stringify(words(near)), /%/);
  // A word that came after the number says more than it.
  const both = rowOf(one({ used: 95, near: "reached" }), NOW);
  assert.deepEqual([both.thick, both.mark], ["стигнат е", "reached"]);
  assert.match(both.after, /използвани 95%/);
});

test("the week that nobody told is named, but only in a chat that has no percent at all", () => {
  const last = (all, session = TALK) => said(rowsOf(known(all), session, NOW).at(-1));
  const far = one({ used: null, near: "far" });
  assert.equal(last([far]), "Седмица: Claude Code още не е казал нищо.");
  assert.equal(rowsOf(known([far]), TALK, NOW)[1].age, "");
  assert.match(last([one({})]), /^5 часа: остават 58%/);
  assert.match(last([far, week({ used: null, near: "far" })]), /^Седмица: няма процент/);
  assert.match(last([far], TERMINAL), /^5 часа/);
  assert.deepEqual(rowsOf(known([]), TALK, NOW), []);
});

test("in a chat without a percent it says the one step that may bring it", () => {
  const far = [one({ used: null, near: "far" })];
  const steps = (all, pressed = false, with_ = {}) => ["off", "free", "asks", "nothing"].map((talk) => stepOf(known(all, talk, with_), TALK, NOW, pressed));
  const words = ["Процентите идват, след като пуснеш разговора.", "Натисни „Прочети пак“, за да поискаш процентите.", "", "Този път Claude Code не даде проценти. Виж ги с /usage в сесия в терминал."];
  assert.deepEqual(steps(far), words);
  assert.deepEqual(steps([]), words);
  // A number of a window that has passed is none.
  assert.deepEqual(steps([one({ resetsAt: at(30, 15) })]), words);
  assert.deepEqual(steps([one({})]), ["", "", "", ""]);
  assert.deepEqual(steps([one({})], true), ["", "", "", words[3]], "a press that brought nothing is answered");
  assert.deepEqual(steps([], true, { none: true }), ["", "", "", ""], "it has no such limits: said already");
  for (const session of [TERMINAL, { program: "Codex", way: "conversation" }, { program: "OpenCode", way: "conversation" }]) assert.equal(stepOf(known(far, "nothing"), session, NOW, true), "");
});

test("the limit of one model has its name, and in the folded row only when it is near", () => {
  const fable = (with_) => week({ model: "Fable", ...with_ });
  assert.equal(said(rowOf(fable({ used: 2 }), NOW)), "Седмица за Fable: остават 98% (използвани 2%), отначало на 31.12. в 09:00");
  assert.equal(shortOf([one({}), week({ used: 8 }), fable({ used: 2 })], NOW), "5 часа: още 58% · Седмица: още 92%");
  assert.equal(shortOf([one({}), fable({ used: 93 })], NOW), "5 часа: още 58% · Седмица за Fable: още 7%");
  // The name comes from a server. It is text, and moves nothing of ours.
  const strange = rowOf(fable({ used: 2, model: "<b>x</b> 5%" }), NOW);
  assert.deepEqual([strange.before, strange.thick], ["Седмица за <b>x</b> 5%: ", "остават 98%"]);
});

test("each row says its own age when they differ, after a comma or as a sentence", () => {
  const hour = 3_600_000;
  assert.equal(rowOf(one({ at: NOW - hour }), NOW).told, ", казано преди 1 час");
  assert.equal(rowOf(one({ at: NOW - hour, used: null, near: "far" }), NOW).told, " Казано преди 1 час.");
});

test("the hour is missing when it was not told", () => {
  assert.equal(rowOf(one({ resetsAt: null }), NOW).after, " (използвани 42%)");
});

test("a number says how old it is", () => {
  const minute = 60_000;
  const words = [0, 1, 59, 60, 120, 24 * 60, 72 * 60].map((n) => ago(NOW - n * minute, NOW));
  assert.deepEqual(words, ["току-що", "преди 1 минута", "преди 59 минути", "преди 1 час", "преди 2 часа", "преди 1 ден", "преди 3 дни"]);
});

test("a window of another length is named by it", () => {
  assert.deepEqual([300, 10_080, 60, 1440, 43_200, 90, null].map((minutes) => nameOf({ minutes, model: null })), ["5 часа", "Седмица", "1 час", "1 ден", "30 дни", "90 минути", "Лимит"]);
});

test("a question that the program refuses is no answer, and has words of its own", async () => {
  const none = known([]);
  globalThis.window = { __TAURI_INTERNALS__: { invoke: () => Promise.reject("Command limits_of not allowed by ACL") } };
  assert.equal(await limitsOf(1), null);
  window.__TAURI_INTERNALS__.invoke = () => Promise.resolve(none);
  assert.equal(await limitsOf(1), none);
  window.__TAURI_INTERNALS__.invoke = (name, given) => Promise.resolve([name, given]);
  assert.deepEqual(await askLimits(4), ["ask_limits", { id: 4 }]);
  delete globalThis.window;
  for (const program of ["Codex", "Claude Code"]) assert.notEqual(nothingYet(none, { program, way: "terminal" }), W.failed);
});

test("where nothing is told it says why, for each kind of session", () => {
  const limits = (with_ = {}, line = {}) => known([], "off", { line: { can: true, on: false, heard: false, ...line }, ...with_ });
  const claude = (line, way = "terminal") => nothingYet(limits({}, line), { program: "Claude Code", way });
  const codex = (with_) => nothingYet(limits(with_), { program: "Codex", way: "terminal" });
  assert.equal(claude({}), "Claude Code в терминал не казва лимита.");
  const all = [claude({}), claude({ can: false }), claude({ on: true }), claude({ on: true, heard: true }), claude({}, "conversation"), nothingYet(limits({ none: true }), TALK), codex({}), codex({ none: true }), codex({ why: "Не успя." })];
  assert.equal(new Set(all).size, all.length);
  for (const words of all) assert.doesNotMatch(words, /\d|%/);
});

test("every text stands in both languages", () => {
  // Without a letter of their own: the hour alone, and what is made of a name and a number.
  assert.deepEqual(faultsOf(W), []);
});

test("in English the whole field is English", () => {
  globalThis.deskLanguage = () => "en";
  const all = [one({}), week({ used: null, near: "far" }), week({ model: "Fable", used: 100 })];
  assert.deepEqual(rowsOf(known(all), TALK, NOW).map(said), [
    "5 hours: 58% left (42% used), resets at 18:30",
    "Week: no percentage. Claude Code only said that the limit is not reached. It resets on 31 Dec at 09:00.",
    "Week for Fable: 0% left (100% used), resets on 31 Dec at 09:00",
  ]);
  const shown = [shortOf(all, NOW), stepOf(known([], "free"), TALK, NOW, false), nothingYet(known([]), TERMINAL), ago(NOW - 3_600_000, NOW)];
  delete globalThis.deskLanguage;
  assert.doesNotMatch(shown.join(" "), /[Ѐ-ӿ]/);
});
