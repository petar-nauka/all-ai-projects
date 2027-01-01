// What „Процеси“ says of the numbers that Windows gave, without a window.
import assert from "node:assert/strict";
import test from "node:test";
import { computer, lines, megabytes, share } from "../src/lib/load.ts";
import { whyNot } from "../src/lib/stops.ts";

const MB = 1024 * 1024;
const row = (place, memory, part, started = [], more = {}) => ({ place, memory: memory * MB, asked: memory * 2 * MB, part, started, left: [], client: null, ...more });
const names = { "session-1": { name: "Магазин · Сесия 1", of: "Claude Code · Служебен", now: "Работи" }, "session-2": { name: "Статии · Сесия 1", of: "Codex · Личен", now: "Приключи в 14:05" } };
const load = {
  computer: { memory: 21.44 * 1024 * MB, whole: 39.8 * 1024 * MB, part: 0.231 },
  places: [row("session-2", 310, 0), row("session-9", 5, 0.001), row("session-1", 420, 0.12, [{ name: "node.exe", count: 2 }, { name: "git.exe", count: 1 }])],
  seconds: [row("session-1", 700, 0.02, [], { client: "claude-code" })],
  rest: row("", 230, 0.01),
};
const said = (language, work) => {
  globalThis.deskLanguage = () => language;
  try {
    return work();
  } finally {
    delete globalThis.deskLanguage;
  }
};
const drawn = () => lines(load, ["session-1", "session-2"], (place) => names[place]);

test("a number is short, and one that is not nothing is not said to be nothing", () => {
  assert.deepEqual([0, 100, 1.4 * MB, 420 * MB].map(megabytes), ["0 MB", "1 MB", "1 MB", "420 MB"]);
  assert.deepEqual([null, 0, 0.004, 0.005, 0.126, 1].map(share), ["мери се", "0%", "под 1%", "1%", "13%", "100%"]);
  assert.equal(computer(load.computer), "21,4 от 40 GB памет, процесор: 23%");
  assert.equal(said("en", () => computer(load.computer)), "21.4 of 40 GB of memory, processor: 23%");
});

test("the rows stand in the order of the page, then what belongs to all, then the sum", () => {
  const rows = drawn();
  assert.deepEqual(rows.map((r) => r.key), ["session-1", "session-2", "session-9", "second session-1", "rest", "sum"]);
  assert.deepEqual([rows[0].name, rows[0].of, rows[0].memory, rows[0].part, rows[0].now], ["Магазин · Сесия 1", "Claude Code · Служебен", "420 MB", "12%", "Работи"]);
  assert.equal(rows[0].started, "пуснала е още 3: node.exe (2), git.exe");
  assert.equal(rows[1].started, "");
  assert.match(rows[0].asked, /^Поискала е от Windows общо 840 MB\./);
});

test("the sum is that of the rows", () => {
  assert.equal(drawn().at(-1).memory, megabytes((420 + 310 + 5 + 700 + 230) * MB));
  assert.equal(drawn().at(-1).part, "15%");
  const first = { ...load, rest: { ...load.rest, part: null } };
  assert.equal(lines(first, [], () => undefined).at(-1).part, "мери се");
});

test("a second Claude Code is not given to the session that started it", () => {
  const second = drawn().find((r) => r.kind === "second");
  assert.deepEqual([second.name, second.of, second.memory], ["Още един Claude Code", "пуснат от Магазин · Сесия 1", "700 MB"]);
  assert.match(second.now, /^Не се дели/);
});

const rests = { rests: true, behind: [], task: null, message: false, typed: false, goesOn: true, second: null, left: [] };
/** For each condition a session that fails only that one. */
const FAILS = [
  ["it works", { rests: false }, null],
  ["a command with a key", { behind: ["команда с ключ"] }, "команда с ключ"],
  ["a task", { task: 7 }, "има задача № 7"],
  ["a text that waits", { message: true }, "чака я текст от теб"],
  ["half a line in the terminal", { typed: true }, "в полето може да има написано"],
  ["no number of the conversation", { goesOn: false }, "разговорът няма как да се продължи"],
  ["a second program", { second: "Codex" }, "в нея работи и още един Codex"],
  ["what was left is not known", { left: null }, "не се знае какво още работи в нея"],
  ["a server that was left", { left: [{ name: "node.exe", count: 2 }] }, "още работи: node.exe (2)"],
];
test("a session can be stopped only when nothing at all stands in the way", () => {
  assert.equal(whyNot(rests), "");
  for (const [name, one, says] of FAILS) {
    assert.equal(whyNot({ ...rests, ...one }), says, name);
    assert.doesNotMatch(said("en", () => whyNot({ ...rests, ...one, behind: [] })) ?? "", /[а-я]/i, name);
  }
});

test("its row hears of the second program in its own group, and says why it stays", () => {
  const heard = [];
  const stays = (row, second) => (heard.push([row.place, second]), second ? "не" : "");
  const rows = lines(load, ["session-1", "session-2"], (place) => names[place] && { ...names[place], stays });
  assert.deepEqual(heard.sort(), [["session-1", "Claude Code"], ["session-2", null]]);
  assert.deepEqual(rows.map((r) => r.stays), ["не", "", null, null, null, null]);
});

test("in English no letter of the page is Bulgarian", () => {
  const own = said("en", () => lines({ ...load, places: [], seconds: [] }, [], () => undefined));
  assert.doesNotMatch(JSON.stringify(own), /[а-я]/i);
});
