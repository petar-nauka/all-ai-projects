// What of a turn folds into its line, what stands outside it, how long it took in words, and what is
// said of a message for a turn that goes on.
import assert from "node:assert/strict";
import { test } from "node:test";
import { quoted, codeQuoted, placed } from "../src/quote.ts";
import { worksOf } from "../src/turns.ts";
import { middleOf, spanOf, stepsOf } from "../src/words.ts";

const person = (how = "yes", middle = false) => ({ kind: "person", text: "а", sent: { how }, middle });
const command = (status = "completed") => ({ kind: "command", command: "dir", status });
const files = (status = "completed") => ({ kind: "files", changes: [], status });
const did = { kind: "did", what: "webSearch", text: "" };
const answer = { kind: "answer", text: "б", finished: true };
const request = (state) => ({ kind: "request", state });
const worked = (ms) => ({ kind: "worked", turn: "1", ms });
const ended = (how) => ({ kind: "turnEnded", how, why: "" });
/** Each line: before which entry it stands, what it hides, how many steps, how long. */
const lines = (entries, going = false, says) => worksOf(entries, going, says).map((w) => [w.at, [...w.hides], w.steps, w.ms]);

test("the work between the words of the person and the answer is one line with its time", () => {
  const turn = [person(), command(), files(), did, request("accepted"), answer, worked(134_000)];
  assert.deepEqual(lines(turn), [[1, [1, 2, 3, 4], 3, 134_000]]);
  assert.deepEqual(lines([...turn, ...turn]), [[1, [1, 2, 3, 4], 3, 134_000], [8, [8, 9, 10, 11], 3, 134_000]]);
  // Words between two steps are of the answer.
  assert.deepEqual(lines([person(), command(), answer, command(), answer, worked(1)]), [[1, [1, 3], 2, 1]]);
  assert.deepEqual(lines([person(), answer, worked(1)]), [], "without steps there is no line");
});

test("a message that was refused says where its text is", () => {
  const said = (sent) => middleOf(sent, "Папагалът");
  assert.deepEqual(said({ how: "yes" }), { words: "добавено, докато Папагалът работеше", back: false });
  // At the sending: the page has put it back.
  assert.deepEqual(said({ how: "refused", why: "не" }), { words: "Съобщение по средата на хода не беше добавено. Текстът му е върнат в полето.", back: true });
  assert.equal(said({ how: "refused", why: "не", late: false }).back, true);
  // After it had been taken: nobody has put it back, and nobody says so.
  const late = said({ how: "refused", why: "не", late: true });
  assert.deepEqual([late.back, /не е върнат в полето$/.test(late.words), /добавено/.test(late.words)], [false, true, false]);
});

test("one from before the closing whose time was not kept has none", () => {
  assert.deepEqual(lines([person(), command(), answer]), [[1, [1], 1, null]]);
  // The time is of the turn before it.
  assert.deepEqual(lines([person(), command(), worked(5), person(), command(), answer]), [[1, [1], 1, 5], [4, [4], 1, null]]);
  assert.deepEqual(lines([person(), command(), { kind: "returned", turns: 1 }, command()]), [[1, [1], 1, null]]);
  assert.deepEqual(lines([person(), command(), { kind: "brought", knows: false, turns: 0 }, command()]), [[1, [1], 1, null]]);
});

test("a turn that goes on is open, and the ones before it are not", () => {
  const before = [person(), command(), answer, worked(1)];
  assert.deepEqual(lines([...before, person(), command()], true), [[1, [1], 1, 1]]);
  assert.deepEqual(lines([...before, person("sending")], true), [[1, [1], 1, 1]]);
  // What is added in the middle begins no turn.
  assert.deepEqual(lines([person(), command(), person("yes", true), command()], true), []);
  assert.deepEqual(lines([person(), command(), person("yes", true), command(), worked(3)]), [[1, [1, 3], 2, 3]]);
});

test("what needs the eyes of the person stands outside, in its place", () => {
  for (const one of [
    request("waiting"), request("declined"), request("cancelled"), request("gone"),
    { kind: "question", state: "answered" }, { kind: "question", state: "waiting" }, { kind: "cannot", state: "gone" },
    { kind: "trouble", why: "мрежа", goesOn: true }, answer, person("refused", true),
  ])
    assert.deepEqual(lines([person(), command(), one, command(), answer, worked(1)]), [[1, [1, 3], 2, 1]], JSON.stringify(one));
  // A step that did not go well is a step, and is seen.
  for (const status of ["failed", "declined", "inProgress", "endUnknown", "нещо ново"])
    for (const make of [command, files]) assert.deepEqual(lines([person(), command(), make(status), answer, worked(1)]), [[1, [1], 2, 1]], status);
});

test("a turn that failed or was cut is not folded at all", () => {
  for (const how of ["failed", "interrupted", "lost"]) assert.deepEqual(lines([person(), command(), ended(how), person(), command(), worked(2)]), [[4, [4], 1, 2]], how);
  for (const how of ["refused", "unsure"]) assert.deepEqual(lines([person(how), command(), answer]), [], how);
});

test("the kinds of a program are as its panel says, and without a word of it they are outside", () => {
  const [song, review] = [{ kind: "song" }, { kind: "review" }];
  const says = ({ kind, what }) => ({ song: "step", review: "begins" })[kind] ?? (what === "лошо" ? "apart" : undefined);
  assert.deepEqual(lines([person(), command(), song, worked(1)]), [[1, [1], 1, 1]]);
  assert.deepEqual(lines([person(), command(), song, worked(1)], false, says), [[1, [1, 2], 2, 1]]);
  // A review is a turn that nobody folds.
  assert.deepEqual(lines([person(), command(), review, command(), command()], false, says), [[1, [1], 1, null]]);
  assert.deepEqual(lines([person(), command(), { ...did, what: "лошо" }, worked(1)], false, says), [[1, [1], 2, 1]]);
});

test("a time in words", () => {
  const words = [[0, "под 1 с"], [999, "под 1 с"], [1_000, "1 с"], [59_999, "59 с"], [60_000, "1 мин"], [134_000, "2 мин 14 с"], [3_600_000, "1 ч"], [3_900_000, "1 ч 5 мин"]];
  for (const [ms, said] of words) assert.equal(spanOf(ms), said);
  assert.deepEqual([stepsOf(1), stepsOf(2), stepsOf(10)], ["1 стъпка", "2 стъпки", "10 стъпки"]);
});

test("a passage becomes a quotation, and code stays code", () => {
  assert.equal(quoted("едно\n\nдве\r\nтри"), "> едно\n>\n> две\n> три");
  assert.equal(codeQuoted("a = 1\nb = 2\n", "python"), "```python\na = 1\nb = 2\n```");
  assert.equal(codeQuoted("```\nx\n```", ""), "````\n```\nx\n```\n````");
});

test("it stands on lines of its own, and nothing that was typed goes", () => {
  assert.equal(placed("", 0, "> а"), "> а\n\n");
  assert.equal(placed("преди след", 5, "> а"), "\n> а\n\n");
  assert.equal(placed("преди\nслед", 6, "> а"), "> а\n\n");
});
