import assert from "node:assert/strict";
import test from "node:test";
import { signOf, sinceShort, viewOf } from "../src/drawn.ts";

const TODAY = new Date();
TODAY.setHours(14, 5, 0, 0);
const time = TODAY.getTime();
const asks = {
  key: "s3",
  group: "waits",
  where: { project: 1, session: 3, task: 1 },
  projectName: "Пробен магазин",
  sessionName: "Текстове",
  accountName: "Claude, служебен",
  taskName: "Класиране",
  question: "Да включим ли съвместими продукти?\nИ старите?",
  words: "Чака те: отговор",
  short: "Въпрос",
  since: time,
  kept: false,
};
const works = { ...asks, key: "s1", group: "works", question: null, words: "Работи", short: "Работи" };
const mark = (look, words, short) => ({ session: 3, class: look, look, kept: false, words, short, since: time, behind: [] });

test("a row says its state by a word and a sign, in the colour of its group", () => {
  const seen = viewOf(asks, asks, undefined);
  assert.deepEqual([seen.word, seen.sign], ["Въпрос", "?"]);
  assert.match(seen.colour, /--wait/);
  assert.match(viewOf({ ...asks, group: "failed" }, asks, undefined).colour, /--bad/);
  assert.deepEqual([viewOf({ ...asks, group: "review" }, asks, undefined).sign, viewOf(works, works, undefined).sign], ["✓", signOf("works")]);
});

test("one that only works says since when", () => {
  assert.equal(viewOf(works, works, undefined).word, "от 14:05");
  assert.equal(viewOf({ ...works, since: null }, works, undefined).word, "Работи");
  assert.equal(sinceShort(new Date(2026, 1, 3, 9, 7).getTime(), new Date(2026, 1, 4)), "от 3.02");
  assert.equal(sinceShort(new Date(2026, 1, 3, 9, 7).getTime(), new Date(2026, 1, 3, 23)), "от 09:07");
});

test("the tip has every name whole, the full words and the question with its lines", () => {
  assert.equal(
    viewOf(asks, asks, undefined).tip,
    "Пробен магазин\nТекстове · Класиране\nClaude, служебен\nЧака те: отговор, от 14:05\n\nДа включим ли съвместими продукти?\nИ старите?",
  );
});

test("a screen reader gets the project, the session and the full words", () => {
  assert.equal(viewOf(asks, asks, undefined).label, "Пробен магазин, Текстове, Класиране. Чака те: отговор, от 14:05. Claude, служебен");
});

test("a missing name is said to be missing", () => {
  const seen = viewOf({ ...asks, projectName: null, sessionName: null, accountName: null, taskName: null }, asks, undefined);
  assert.deepEqual([seen.project, seen.name, seen.task, seen.account], ["проект без име", "сесия без име", null, "акаунт без име"]);
});

test("one that needs him for an earlier result and works again says both", () => {
  const seen = viewOf({ ...asks, group: "review", words: "Резултат за преглед", short: "За преглед" }, asks, mark("works", "Работи", "Работи"));
  assert.equal(seen.word, "За преглед");
  assert.match(seen.tip, /Сега пак работи/);
  assert.match(seen.label, /Сега пак работи/);
  assert.doesNotMatch(viewOf(works, works, mark("works", "Работи", "Работи")).tip, /пак/);
});

test("one that has left the picture and still stands under his mouse says what it is now, and asks nothing", () => {
  const seen = viewOf(undefined, asks, mark("over", "Готово", "Готово"));
  assert.deepEqual([seen.word, seen.sign, seen.gone, seen.where], ["Готово", "✓", false, { project: 1, session: 3, task: null }]);
  assert.doesNotMatch(seen.tip, /Да включим/);
});

test("one that is closed says so, and leads nowhere", () => {
  const seen = viewOf(undefined, asks, undefined);
  assert.deepEqual([seen.word, seen.sign, seen.gone], ["Затворена", "–", true]);
  assert.match(seen.label, /^Пробен магазин, Текстове, Класиране\. Затворена/);
});

test("what is from before the closing has no colour, as in the overview", () => assert.equal(viewOf({ ...asks, kept: true }, asks, undefined).colour, undefined));
