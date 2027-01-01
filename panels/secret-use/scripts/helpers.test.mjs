// What the page and the question say of the helpers, without a page.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { askedNow } from "../src/asked.ts";
import { beginning, byDay, cost, endWords, H, HELPER_LINE, howWords, left, measured, noteWords, notKept, ownRefused, priceWords, readOn, tokenWords, whoWords, worksWords } from "../src/helperWords.ts";

const read = (file) => readFileSync(join(import.meta.dirname, "..", file), "utf8");
const root = (file) => read(`../../${file}`);
const models = (text) => [...text.matchAll(/name:\s*"([^"]+)",\s*input:\s*([\d_]+),\s*output:\s*([\d_]+)/g)].map(([, name, input, output]) => [name, +input.replace("_", ""), +output.replace("_", "")]);
const OURS = models(root("crates/desk-helper/src/prices.rs"));
const snake = (name) => name.replace(/(?<!^)[A-Z]/g, (letter) => `_${letter}`).toLowerCase();
/** The names in an enum of the library, as they come to the page. */
const names = (text, of) => {
  const inside = new RegExp(`pub enum ${of} \\{\\n([\\s\\S]*?)\\n\\}`).exec(text)[1];
  return [...inside.matchAll(/^ {4}(\w+)/gm)].map(([, name]) => snake(name));
};

test("every text stands in both languages", () => assert.deepEqual(faultsOf(H, ["price", "money"]), []));

test("a sum is never said to be less than it is, and what is left never more", () => {
  const sums = [0, 1, 1_000_000, 1_000_001, 1_999_999, 210_000_000, 1_000_000_000];
  assert.deepEqual(sums.map(cost), ["0 $", "под 0,001 $", "0,001 $", "0,002 $", "0,002 $", "0,21 $", "1 $"]);
  assert.deepEqual(sums.map(left), ["0 $", "под 0,001 $", "0,001 $", "0,001 $", "0,001 $", "0,21 $", "1 $"]);
  assert.equal(priceWords({ input: 950, output: 4000 }), "0,95 $ / 4 $");
});

test("a model that is also in „Друг модел“ has the same price in both", () => {
  const others = new Map(models(root("app/src-tauri/crates/desk-core/src/other_model.rs")).map((one) => [one[0], one]));
  const both = OURS.filter(([name]) => others.has(name));
  assert.ok(OURS.length === 7 && both.length >= 1, String(both));
  for (const one of both) assert.deepEqual(one, others.get(one[0]));
});

test("what was measured is said only of models that can be chosen", () => {
  const known = OURS.map(([name]) => name);
  for (const name of Object.keys(H.measured)) assert.ok(known.includes(name), name);
  assert.equal(measured("minimax-m3.1-flash"), H.notTried);
});

test("every end and every reason of the library has its words", () => {
  const library = root("crates/desk-secret-use/src/uses/helper.rs");
  const hows = names(root("crates/desk-helper/src/ledger.rs"), "How").filter((name) => name !== "refused");
  assert.ok(hows.length >= 5, String(hows));
  for (const how of hows) assert.ok(howWords(how), how);
  assert.equal(howWords({ refused: 402 }), "Ollama отказа, код 402.");
  for (const gone of names(library, "HelperGone")) assert.ok(noteWords({ sessionName: "А", what: { gone } }).includes("„А“"), gone);
  // Those that are for him: the bridge gives no other to the page.
  const his = /fn is_for_user[\s\S]*?matches!\(([\s\S]*?)\n {8}\)/.exec(library)[1];
  const reasons = [...his.matchAll(/\b([A-Z]\w+)( \{ \.\. \})?/g)].map(([, name]) => name).filter((name) => name !== "NoHelp" && name !== "Self");
  assert.ok(reasons.length >= 8, String(reasons));
  const facts = { left: 1, worst: 2, ahead: true, was: 2, shows: 1, least: 3, name: "К" };
  for (const name of reasons) {
    const says = [snake(name), { [snake(name)]: facts }].map((refused) => {
      try {
        return noteWords({ sessionName: "А", what: { refused } });
      } catch {
        return "";
      }
    });
    assert.ok(says.some((words) => words?.includes("„А“") && !words.includes("undefined")), name);
  }
});

test("no sentence ends with two full stops", () => {
  assert.ok(H.prices(readOn("2026-12-31")).includes("2026 г. До"), H.prices(readOn("2026-12-31")));
});

test("how a task ended is said also when nobody knows it", () => {
  const end = { how: "whole", into: 1200, out: 34, cost: 5, seconds: 2 };
  assert.equal(endWords({ works: false, end }), "Готов отговор.");
  assert.equal(tokenWords(end).replace(/\s/g, " "), "1 200 токена изпратени, 34 в отговора");
  assert.equal(tokenWords({ ...end, out: null }), "");
  assert.equal(endWords({ works: true, end: null }), H.how.works);
  assert.equal(endWords({ works: false, end: null }), H.how.unknown);
});

test("the list stands by days, the newest first as it came", () => {
  const at = (day, hour) => new Date(2026, 11, day, hour).getTime();
  const past = [at(31, 2), at(30, 23), at(30, 1), at(5, 9)].map((at, number) => ({ at, number }));
  const days = byDay(past, at(31, 3));
  assert.deepEqual(days.map(({ day, past }) => [day, past.length]), [["днес", 1], ["вчера", 2], [days[2].day, 1]]);
  assert.match(days[2].day, /5 декември 2026/);
});

test("of a task the beginning is shown, and whether there is more", () => {
  assert.deepEqual(beginning("а\nб\n"), { text: "а\nб", more: false });
  assert.deepEqual(beginning("1\n2\n3\n4\n5\n6\n7\n8\n9"), { text: "1\n2\n3\n4\n5\n6\n7\n8…", more: true });
  // Empty lines at the front would show an empty box.
  assert.deepEqual(beginning(" \n\t\n".repeat(9) + "  а\nб"), { text: "  а\nб", more: false });
  const long = beginning("😀".repeat(601));
  assert.ok(long.more && [...long.text].length === 601 && !long.text.includes("\ufffd"));
});

test("the size and the cost stand above the text, and „Да“ waits for what is after it", () => {
  const card = read("src/HelperTask.svelte");
  const order = ["data-worst", "data-signs", "data-marked", "data-beginning", "</details>", "{@render end()}"].map((one) => card.indexOf(one));
  assert.ok(order.every((at) => at > 0), String(order));
  assert.deepEqual(order, order.toSorted((a, b) => a - b));
  assert.match(card, /H\.task\(number\(question\.signs\)\)/);
});

test("questions for secrets and for helpers stand in one row, by who came first", () => {
  const secret = { number: 5, title: "т", until: 1, until_the_end: false, secrets: [] };
  const helper = (number, untilTheEnd) => ({ number, until: 1, untilTheEnd, sessionName: "А", projectName: "П", model: "м", most: 8000, worst: 1, left: 1, task: "", signs: 0, marked: false });
  const row = askedNow({ questions: [secret], helpers: { questions: [helper(4, true), helper(6, false)] } });
  assert.deepEqual(row.map((one) => [one.number, !!one.helper]), [[4, true], [5, false], [6, true]]);
  assert.match(row[0].untilTheEnd.replace(/\s/g, " "), /на м, .*до 8 000 токена/);
  assert.equal(row[2].untilTheEnd, "", "it is not offered");
});

test("the line for a session says what desk-helper does", () => {
  const client = root("crates/desk-secret-use/src/client.rs") + root("crates/desk-secret-use/src/bin/desk_helper.rs");
  for (const word of ["list", "ask", "--model", "--task"]) {
    assert.ok(HELPER_LINE.includes(word), word);
    assert.ok(client.includes(`"${word}"`), word);
  }
  assert.ok(!HELPER_LINE.includes("\n"));
});

test("what is not kept is said, also when the word is not known", () => {
  assert.equal(notKept("badDay"), H.notKept.badDay);
  assert.equal(notKept("else"), "else");
});

test("no word is left that nothing shows", () => {
  const files = ["HelperPage.svelte", "HelperOwn.svelte", "HelperTask.svelte", "HelpersToday.svelte", "Corner.svelte", "helperWords.ts", "asked.ts"].map((file) => read(`src/${file}`));
  const app = ["Closing", "ProjectRow"].map((file) => root(`app/src/lib/${file}.svelte`).replaceAll("helperWords.", "H."));
  const shown = [...files, ...app].join("\n");
  assert.deepEqual(Object.keys(H).filter((name) => !new RegExp(`\\bH\\.${name}\\b`).test(shown)), []);
});

test("why his own task has no answer is said for every reason of the library", () => {
  const all = names(root("crates/desk-secret-use/src/uses/helper.rs"), "NoHelp");
  // Those come only to a session: he is not asked, and names no length.
  const ofASession = ["not_its_own", "bad_most", "said_no", "nobody_answered", "three_in_a_row", "too_many_questions"];
  const own = all.filter((name) => !ofASession.includes(name));
  assert.equal(own.length, all.length - ofASession.length, String(all));
  const facts = { model: "м", ticked: [], name: "К", left: 1, worst: 2, ahead: false, was: 2, shows: 1, least: 3, status: 402, words: "no" };
  for (const name of own) {
    const says = [name, { [name]: facts }].map(ownRefused);
    assert.ok(says.some((words) => words !== name && !/undefined|object/.test(words)), `${name}: ${says}`);
  }
  assert.equal(ownRefused({ service: facts }), "Ollama отказа, код 402: no");
  assert.equal(ownRefused(new Error("else")), "else");
});

test("a task of his own is not said to be of a session", () => {
  assert.equal(worksWords({ sessionName: "", model: "м" }), "Твоя задача: помощник м");
  assert.equal(worksWords({ sessionName: "А", model: "м" }), "Сесия „А“: помощник м");
  assert.equal(whoWords({ session: "", project: "П" }), "твоя задача, проект „П“");
});

test("the text of nothing but these is taken from a session, and nothing is sent into one", () => {
  const own = read("src/HelperOwn.svelte") + read("src/HelperPage.svelte");
  assert.ok(!/sendTo|\bsay\w*\(.*Enter|pressEnter/.test(own));
  // The way into a field: the same as for an idea, a paste without Enter.
  assert.match(root("app/src/lib/Overview.svelte"), /put: \(text: string\) => room\.giveIdea\(/);
});

// The public copy has no way back: nobody outside had 0.5.1.
const noWayBack = !existsSync(new URL("../../../portable/back-to-051.cmd", import.meta.url));
test("the way back to 0.5.1 knows the newest form of the database", { skip: noWayBack }, () => {
  const forms = +/const CHANGES: \[&str; (\d+)\]/.exec(root("app/src-tauri/crates/desk-core/src/projects.rs"))[1];
  assert.equal(+/\$NEWEST_FORM = (\d+)/.exec(root("portable/back-to-051.cmd"))[1], forms);
  const ofTasks = +/const CHANGES: \[&str; (\d+)\]/.exec(root("crates/desk-tasks/src/store.rs"))[1];
  assert.equal(+/\$TASKS_NEWEST = (\d+)/.exec(root("portable/back-to-051.cmd"))[1], ofTasks);
});
