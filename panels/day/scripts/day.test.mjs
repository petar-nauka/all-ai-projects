// What the page of the day knows, with a program made up here.
import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { at, counted, made, MINUTE, NAMES, session, sources } from "./vite.mjs";
import { NAME } from "../../../words/both.ts";

let vite, d, w;
before(async () => {
  vite = await sources("state");
  d = await vite.ssrLoadModule("/day.svelte.ts");
  w = await vite.ssrLoadModule("/words.ts");
});
after(() => vite?.close());

const HOUR = 60 * MINUTE;
const DAY = counted({
  from: at(31, 9, 2),
  to: at(31, 18, 40),
  gaps: [{ from: at(31, 12, 10), to: at(31, 13, 5), why: "closed" }],
  sessions: [
    session(11, 1, { works: 2 * HOUR + 14 * MINUTE, turns: 9, waits: 25 * MINUTE, failed: 1 }),
    session(12, 1, { heard: false, open: 125 * MINUTE }),
    session(21, 2, { open: 3 * HOUR }),
    session(31, 3, { works: 30_000, underWay: true }),
  ],
  projects: { 1: 2 * HOUR + 14 * MINUTE, 3: 30_000 },
});
const TASKS = [{ number: 12, project: 1, session: 11, name: "Ranking" }];

async function open(given) {
  const program = made(given);
  const desk = new d.DayDesk(program.bridge);
  const over = desk.begin();
  await program.rest();
  return { ...program, desk, over };
}

test("the days one after another, and no further than what is kept", () => {
  assert.deepEqual([d.away("2026-12-31", 1), d.away("2027-01-01", -1), d.away("2028-02-28", 1), d.away("2026-03-29", 1), d.away("2026-10-25", -1)], ["2027-01-01", "2026-12-31", "2028-02-29", "2026-03-30", "2026-10-24"]);
});

test("a length of time", () => {
  const all = [0, 1, 59_999, MINUTE, 59 * MINUTE + 59_000, HOUR, 134 * MINUTE, 25 * HOUR];
  assert.deepEqual(all.map(w.longWords), ["0 мин", "под минута", "под минута", "1 мин", "59 мин", "1 ч", "2 ч 14 мин", "25 ч"]);
});

test("a session in words", () => {
  const says = (given, today = true) => d.sessionWords(session(1, 1, given), today);
  assert.equal(says({ works: 134 * MINUTE, turns: 9, waits: 25 * MINUTE }), "2 ч 14 мин, 9 хода, чака те 25 мин");
  assert.equal(says({ works: MINUTE, turns: 6, failed: 1, stopped: 2, broken: 1 }), "1 мин, 6 хода, 1 с грешка, 2 спрени от теб, 1 прекъснат");
  assert.equal(says({ works: MINUTE, underWay: true }), "1 мин, ходът още тече");
  assert.equal(says({ works: MINUTE, underWay: true }, false), "1 мин, един ход не свърши този ден");
  assert.equal(says({ heard: false, open: 125 * MINUTE }), "отворена 2 ч 5 мин; какво е правила, не се знае");
  // The check of the account waited for him before its program was there.
  assert.equal(says({ heard: false, open: 5 * MINUTE, waits: 2 * MINUTE }), "чака те 2 мин, отворена 3 мин; какво е правила, не се знае");
});

test("one that only stood open is not on the page, nor its project", async () => {
  const { desk } = await open({ days: { "2026-12-31": DAY }, accepted: TASKS });
  assert.deepEqual(desk.projects.map((p) => [p.id, p.sessions.map((s) => s.session), p.accepted.length]), [[1, [11, 12], 1], [3, [31], 0]]);
  desk.end();
});

test("Git is asked about one project after another, and never of one that is not shown", async () => {
  const { desk, answer, asked, over } = await open({ days: { "2026-12-31": DAY }, git: { 1: { files: 7, more: false, commits: 3 }, 3: "noRepository" } });
  assert.deepEqual([asked(), desk.git.get(1), desk.git.get(3)], [[[1, "2026-12-31"]], "asking", undefined]);
  await answer();
  assert.deepEqual([asked().length, desk.git.get(1), desk.git.get(3)], [2, { files: 7, more: false, commits: 3 }, "asking"]);
  await answer();
  await over;
  assert.equal(desk.git.get(3), "noRepository");
  await desk.look();
  await desk.ask();
  assert.equal(asked().length, 2, "what is known is not asked each minute");
  desk.end();
});

test("a page that is gone asks nothing more, and hears nothing", async () => {
  const { desk, asked, over, calls } = await open({ days: { "2026-12-31": DAY } });
  desk.end();
  await over;
  assert.deepEqual([asked().length, calls.at(-1), desk.git.size], [1, ["leave"], 0]);
  await desk.ask();
  assert.equal(asked().length, 1);
});

test("a window that is hidden gives up the question, and asks it anew later", async () => {
  const { desk, asked, answer, over } = await open({ days: { "2026-12-31": DAY }, git: { 1: { files: 0, more: false, commits: 0 }, 3: "refused" } });
  await answer();
  desk.rest();
  await over;
  assert.deepEqual([[...desk.git.keys()], asked().length], [[1], 2]);
  const again = desk.ask();
  await answer();
  await again;
  assert.deepEqual([asked().map(([project]) => project), desk.git.get(3)], [[1, 3, 3], "refused"]);
  desk.rest();
  assert.equal(desk.git.size, 2, "nothing is asked, so nothing is given up");
});

test("from day to day, and back to today", async () => {
  const { desk, calls, now } = await open({ days: { "2026-12-30": counted({ from: at(30, 9), to: at(30, 10) }) } });
  assert.deepEqual([desk.isToday, desk.earlier, desk.later], [true, true, false]);
  await desk.go(1);
  assert.equal(desk.day.date, "2026-12-31");
  for (let i = 0; i < 20; i++) await desk.go(-1);
  assert.deepEqual([desk.day.date, desk.isToday, desk.earlier, desk.later], ["2026-12-18", false, false, true]);
  for (let i = 0; i < 20; i++) await desk.go(1);
  assert.deepEqual([desk.day.date, calls.filter(([what]) => what === "day").at(-1)], ["2026-12-31", ["day", null]]);
  // The page stands on today also when midnight passes.
  now.today = "2027-01-01";
  await desk.look();
  assert.deepEqual([desk.day.date, desk.isToday], ["2027-01-01", true]);
});

test("an answer about another day is not heard", async () => {
  const program = made({ days: { "2026-12-31": DAY } });
  const slow = [];
  const desk = new d.DayDesk({ ...program.bridge, day: (date) => new Promise((good) => slow.push(() => good(program.bridge.day(date)))) });
  const first = desk.begin();
  slow.shift()();
  await program.rest();
  const [back, on] = [desk.go(-1), desk.go(-1)];
  slow.pop()();
  slow.pop()();
  await Promise.all([back, on]);
  assert.equal(desk.day.date, "2026-12-30");
  desk.end();
  await first;
});

test("a record that cannot be read, or not erased, says so and breaks nothing", async () => {
  const { desk, now, asked } = await open();
  now.refuses = true;
  await desk.load();
  assert.deepEqual([desk.unread, desk.day, await desk.erase(), dayTextOf(desk)], [true, null, false, ""]);
  now.refuses = false;
  assert.equal(await desk.record(false), true);
  assert.deepEqual([desk.unread, desk.day.on, asked().length], [false, false, 0]);
});
const dayTextOf = (desk, ...rest) => d.dayText(desk, NAMES, ...rest);

test("the text of the day has all of the page, and of one project only its own", async () => {
  const { desk, answer, over } = await open({ days: { "2026-12-31": DAY }, accepted: TASKS, git: { 1: { files: 7, more: false, commits: 1 }, 3: "noRepository" } });
  await answer();
  await answer();
  await over;
  const text = dayTextOf(desk, 2);
  assert.equal(text, `Денят, четвъртък, 31 декември 2026 г.
Записвано от 09:02 до 18:40.
Между 12:10 и 13:05 програмата беше затворена.
Чакат те сега: 2

Shop: поне една сесия работи 2 ч 14 мин
- Session 1 · Claude Code · Work: 2 ч 14 мин, 9 хода, 1 с грешка, чака те 25 мин
- Session 2 · Codex: отворена 2 ч 5 мин; какво е правила, не се знае
- Приети: задача 12 „Ranking“
- Git: 7 променени файла, пипнати днес и незаписани; 1 записване днес. Кой ги е направил, не се знае.

премахнат проект: поне една сесия работи под минута
- премахната сесия: под минута, ходът още тече
- Не е в Git, затова не се знае кои файлове са променени.

Часовете са на сесиите, не твои: от твоето съобщение до края на хода. Дали работата е добра и за какво е била, ${NAME} не знае.`);
  const one = d.storyText(desk, NAMES, 2, 1);
  assert.ok(one.startsWith("Направи кратък разказ") && one.includes("Shop") && one.includes("Не променяй файлове."));
  assert.ok(!one.includes("премахнат проект") && !one.includes("Чакат те сега"));
  assert.ok(dayTextOf(desk, 0, 2).includes("не е видял работа"));
  desk.end();
});

test("of an earlier day only the commits are known", () => {
  assert.equal(d.gitWords({ files: 4, more: false, commits: 2 }, false), "Git: 2 записвания този ден.");
  assert.equal(d.gitWords({ files: 1, more: true, commits: 0 }, true), "Git: поне 1 променен файл, пипнат днес и незаписан; 0 записвания днес. Кой ги е направил, не се знае.");
});
