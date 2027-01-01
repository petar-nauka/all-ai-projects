// What of a conversation with Claude Code is folded into one line and what never is, how the limit is
// told, and which commands a line that begins with `/` finds.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { bothLanguages, buttonsOf, inLanguage, noBlankButton } from "../../overview/scripts/pages.mjs";
import { worksOf } from "../../talk/src/turns.ts";
import { toolSaid, W as common } from "../../talk/src/words.ts";
import { commandsFor, folds, limitLine, strangeOf, terminalOnly, W, wholeName } from "../src/words.ts";
import { openPages, PAID, pagesOf } from "./pages.mjs";
import { NAME } from "../../../words/both.ts";

let pages;
before(async () => (pages = await openPages()));
after(() => pages?.close());

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W, ["who.next"]), []));

test("not one Bulgarian letter of the panel is left on its English pages", async () => {
  const all = await pagesOf(pages);
  assert.ok(all.length > 100);
  await bothLanguages(pages, all);
});

test("every button has its words", async () => noBlankButton(pages, await pagesOf(pages)));

test("a button that starts says that it is paid, where it is", async () => {
  const seen = new Set();
  for (const page of (await pagesOf(pages)).filter(([, , { paid }]) => paid))
    for (const [what, said] of buttonsOf(await pages.draw(page))) {
      const paid = { fresh: PAID.words.fresh, "who-person": W.card.goOnPersonPaid }[what];
      if (!paid) continue;
      assert.equal(said, paid, page[0]);
      seen.add(what);
    }
  assert.deepEqual([...seen].sort(), ["fresh", "who-person"]);
});

// What is read again there: the end of a tool that Rust writes in its line.
test("no text of the panel stands outside words.ts, and there only one is read again", () => {
  const src = join(import.meta.dirname, "../src");
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const found = readdirSync(src).filter((name) => name !== "words.ts" && /[Ѐ-ӿ]/.test(code(readFileSync(join(src, name), "utf8"))));
  assert.deepEqual(found, []);
  assert.equal(code(readFileSync(join(src, "words.ts"), "utf8")).split("export const failedOf")[1].split("\n").filter((line) => /[Ѐ-ӿ]/.test(line)).length, 1);
});

const person = (how = "yes", middle = false) => ({ kind: "person", text: "а", sent: { how }, middle });
const command = (status = "completed") => ({ kind: "command", command: "dir", status });
const did = (text = "план.md", end) => ({ kind: "did", what: "Read", text, end });
const answer = { kind: "answer", text: "б", finished: true };
const worked = { kind: "worked", turn: "1", ms: 1000 };
/** What the lines hide. */
const hidden = (entries, going = false) => worksOf(entries, going, folds).flatMap((work) => [...work.hides]);
/** A turn with one good step, this, one more good step and its end. */
const with_ = (one, end = worked) => [person(), command(), one, command(), answer, end];

test("the steps of a turn that ended well are one line", () => {
  assert.deepEqual(hidden([person(), command(), did(), answer, worked]), [1, 2]);
  assert.deepEqual(hidden(with_({ kind: "request", state: "accepted" })), [1, 2, 3]);
});

for (const [what, one] of [
  ["a request that waits", { kind: "request", state: "waiting" }],
  ["a request that was refused", { kind: "request", state: "declined" }],
  ["a request that nobody answered", { kind: "request", state: "gone" }],
  ["a question", { kind: "question", state: "answered" }],
  ["a question that waits", { kind: "question", state: "waiting" }],
  ["a request that has no answer here", { kind: "cannot", state: "waiting" }],
  ["an error", { kind: "trouble", why: "x", goesOn: false }],
  ["a command that failed", command("failed")],
  ["a command that was refused", command("declined")],
  ["a command whose end is not known", command("endUnknown")],
  ["files that were not changed", { kind: "files", changes: [], status: "failed" }],
  ["a tool that failed", did("план.md (неуспешно)", "failed")],
  ["a tool that was refused", did("план.md (отказано)", "declined")],
  ["a tool whose end is not known", did("(започна, краят не се знае)", "endUnknown")],
  ["a tool that failed, from a record of before", did("план.md (неуспешно)")],
  ["a tool that was refused, from a record of before", did("план.md (отказано)")],
  ["a tool whose end is not known, from a record of before", did("(започна, краят не се знае)")],
  ["the words with a refusal", { kind: "words", words: "x" }],
  ["the words of a helper", { kind: "helper", text: "x" }],
  ["lines that are not understood", { kind: "strange", names: {}, broken: 1 }],
  ["a model that was refused", { kind: "refused", name: "x", words: "y" }],
  ["a mode that was refused", { kind: "stillAsks", words: "y" }],
  ["what Claude Code stopped by itself", { kind: "blocked", tool: "Bash", check: true, why: "y" }],
  ["what was not read before a stop", { kind: "notRead", text: "x" }],
  ["a step to a terminal", { kind: "handed", back: false }],
  ["that Claude knows more than what stands here", { kind: "unseen", other: true }],
])
  test(`never folded: ${what}`, () => assert.deepEqual(hidden(with_(one)), [1, 3]));

test("never folded: anything of a turn that failed, was cut or goes on", () => {
  for (const how of ["failed", "interrupted", "lost"]) assert.deepEqual(hidden(with_(did(), { kind: "turnEnded", how, why: "" })), []);
  assert.deepEqual(hidden([person(), command(), did()], true), []);
  assert.deepEqual(hidden([person("unsure"), command(), answer, worked]), []);
});

test("the ends that a tool can have are those of the bridge", async () => {
  const rust = readFileSync(join(import.meta.dirname, "../bridge/src/view.rs"), "utf8");
  const codes = [.../fn status\(self\)[\s\S]*?\n    \}/.exec(rust)[0].matchAll(/Self::(\w+) => "(\w+)"/g)].map(([, name, code]) => [name, code]);
  assert.deepEqual(codes.map(([name]) => name), ["Began", "Good", "Failed", "Refused", "Unknown"]);
  for (const [name, code] of codes.filter(([name]) => name !== "Good")) {
    assert.equal(folds(did("x", code)), name === "Began" ? undefined : "apart", code);
    for (const place of ["bg", "en"]) assert.equal(typeof (await inLanguage(place, () => common.entry.step[code])), "string", `${code} has no words in ${place}`);
  }
  // Until 0.6 the bridge writes them in the text too, as 0.4.0 did, and the page shows only the code.
  const before = [...rust.matchAll(/Self::(\w+) => " (\([^"]+\))"/g)].map(([, name, words]) => [name, words]);
  assert.deepEqual(before.map(([name]) => name), ["Began", "Failed", "Refused", "Unknown"]);
  for (const [name, words] of before) {
    const code = codes.find(([other]) => other === name)[1];
    for (const [text, about] of [[`x ${words}`, "x "], [words, ""]]) {
      assert.equal(await inLanguage("bg", () => toolSaid(text, code)), `: ${text}`);
      assert.equal(await inLanguage("en", () => toolSaid(text, code)), `: ${about}(${await inLanguage("en", () => common.entry.step[code])})`);
    }
  }
  // From a record of 0.4.0 or before.
  for (const words of ["неуспешно", "отказано", "започна, краят не се знае"]) assert.equal(folds(did(`x (${words})`)), "apart", words);
  assert.equal(folds(did("x (започна)")), undefined);
});

const NOW = new Date(2026, 11, 29, 12, 0).getTime();
const limit = (more = {}) => ({ status: "allowed", kind: "five_hour", used: 0.4, resetsAt: NOW / 1000 + 3600, needsCredits: false, ...more });

test("the limit is one line, with what Claude Code said and nothing else", () => {
  assert.deepEqual(limitLine([], NOW), null);
  assert.deepEqual(limitLine([limit()], NOW), { text: "Лимит за 5 часа: използвани 40%, отначало в 13:00", mark: "" });
  assert.deepEqual(limitLine([limit({ used: null, resetsAt: null })], NOW), { text: "Лимит за 5 часа: не е стигнат", mark: "" });
  const week = limit({ kind: "seven_day", used: 0.91, status: "allowed_warning", resetsAt: NOW / 1000 + 3 * 86_400 });
  assert.deepEqual(limitLine([limit(), week], NOW), {
    text: "Остава малко. Лимит за 7 дни: използвани 91%, отначало на 01.01. в 12:00 · Лимит за 5 часа: използвани 40%, отначало в 13:00",
    mark: "little",
  });
  assert.equal(limitLine([limit({ status: "rejected", used: 1 })], NOW).text, "Лимитът е стигнат. Лимит за 5 часа: използвани 100%, отначало в 13:00");
  assert.equal(limitLine([limit({ kind: "of_later" })], NOW).text, "Лимит „of_later“: използвани 40%, отначало в 13:00");
  assert.match(limitLine([limit({ status: "rejected", needsCredits: true })], NOW).text, /допълнително платено/);
});

test("the limit and what is not understood are told in English too", async () => {
  const week = limit({ kind: "seven_day", used: 0.91, status: "allowed_warning", resetsAt: NOW / 1000 + 3 * 86_400 });
  assert.equal(await inLanguage("en", () => limitLine([limit(), week], NOW).text), "Little is left. 7-day limit: 91% used, resets on 01/01 at 12:00 · 5-hour limit: 40% used, resets at 13:00");
  const strange = (names, broken) => strangeOf({ kind: "strange", names, broken });
  assert.equal(strange({ a: 1 }, 2), `ред от вид, който ${NAME} не познава и 2 реда, които не могат да се прочетат`);
  assert.equal(await inLanguage("en", () => strange({ a: 1 }, 2)), "a line of a kind that the app does not recognise and 2 lines that cannot be read");
});

test("a limit that has begun anew since then is not told", () => {
  assert.deepEqual(limitLine([limit({ status: "rejected", resetsAt: NOW / 1000 - 1 })], NOW), null);
});

const all = [
  { name: "compact", description: "", hint: "", terminal: false },
  { name: "context", description: "", hint: "", terminal: false },
  { name: "login", description: "", hint: "", terminal: true },
];
const names = (text) => commandsFor(text, all)?.map((one) => one.name) ?? null;

test("the commands are found by the letters after a `/` at the beginning, and only there", () => {
  assert.deepEqual(names("/"), ["compact", "context", "login"]);
  assert.deepEqual(names("/con"), ["context"]);
  assert.deepEqual(names("/TEX"), ["context"], "also by letters inside, and large ones");
  assert.deepEqual(names("/нещо"), []);
  for (const text of ["", "а /", "a", "/compact ", "/compact нещо", " /"]) assert.equal(names(text), null, text);
});

test("a name that is written whole is sent, also when the arrows were on a row that is not there any more", () => {
  const some = ["review-pr", "review", "release-notes"].map((name) => ({ name, description: "", hint: "", terminal: false }));
  const sent = (text, moved) => wholeName(text, commandsFor(text, some), moved);
  assert.equal(sent("/review", null), true);
  // The arrows were on it at "/re". The first row is now another command, and Enter must not choose it.
  assert.deepEqual(commandsFor("/review", some).map((one) => one.name), ["review-pr", "review"]);
  assert.equal(sent("/review", "release-notes"), true);
  assert.equal(sent("/review", "review-pr"), false, "the arrows are on a row: that one is chosen");
  assert.equal(sent("/review", "review"), false, "also when it is the same one");
  assert.equal(sent("/rev", null), false, "a part of a name is not sent");
  assert.equal(sent("/rev", "release-notes"), false);
});

test("one that needs a terminal is known also when it is written whole", () => {
  assert.equal(terminalOnly("/login", all), "login");
  assert.equal(terminalOnly("/login сега", all), "login");
  assert.equal(terminalOnly("/log", all), null);
  assert.equal(terminalOnly("/compact", all), null);
});
