// The two languages of the day: nothing missing, and the true page in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import * as own from "../src/words.ts";
import { at, counted, made, MINUTE, NAMES, session, sources } from "./vite.mjs";

const src = join(import.meta.dirname, "../src");
const CYRILLIC = /[Ѐ-ӿ]/;
let vite, render, d, said = "bg";
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await sources("languages");
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  d = await vite.ssrLoadModule("/day.svelte.ts");
});
after(async () => {
  await vite?.close();
  delete globalThis.deskLanguage;
});

async function inBoth(what, name, props) {
  const { default: page } = await vite.ssrLoadModule(`/${name}`);
  const draw = (language) => {
    said = language;
    try {
      return render(page, { props }).body.replace(/<!--[^]*?-->/g, "");
    } finally {
      said = "bg";
    }
  };
  assert.match(draw("bg"), CYRILLIC, `${what} says something`);
  const english = draw("en");
  assert.doesNotMatch(english, CYRILLIC, what);
  return english;
}

test("no text stands outside words.ts", () => {
  for (const file of readdirSync(src).filter((name) => name !== "words.ts")) {
    const code = readFileSync(join(src, file), "utf8").replace(/<!--[^]*?-->|\/\*[^]*?\*\/|(?<!:)\/\/.*$/gm, "");
    assert.doesNotMatch(code, CYRILLIC, file);
  }
});

test("every text is there in both languages, with the same things put in it", () => {
  assert.deepEqual([...faultsOf(own.W)], []);
});

const nothing = () => {};
const page = { names: NAMES, back: { words: "Back", go: nothing }, waiting: 2, see: nothing, openSession: nothing, openTask: nothing, openChanges: nothing, takers: () => [], give: nothing, copy: nothing };
const TASKS = [{ number: 12, project: 1, session: 11, name: "Ranking" }];
const gaps = ["closed", "off", "unseen"].map((why, n) => ({ from: at(31, 10 + n), to: at(31, 10 + n, 30), why }));
const full = counted({
  from: at(31, 9), to: at(31, 18), gaps, damaged: true, projects: { 1: MINUTE },
  sessions: [session(11, 1, { works: MINUTE, turns: 4, failed: 1, stopped: 1, broken: 1, waits: MINUTE, underWay: true }), session(12, 1, { heard: false, open: MINUTE }), session(21, 2, { works: 61 * MINUTE, turns: 1 }), session(99, 3, { turns: 1 })],
});
async function opened(given, change) {
  const program = made(given);
  change?.(program.now);
  const desk = new d.DayDesk(program.bridge);
  const over = desk.begin();
  for (let i = 0; i < 4; i++) await program.answer();
  await over;
  return { desk, ...program };
}

test("the page: empty, full, not recorded, not written and not read", async () => {
  const empty = await opened();
  assert.match(await inBoth("empty", "DayPage.svelte", { ...page, day: empty.desk }), /saw no work on this day/);
  const { desk } = await opened({ days: { "2026-12-31": full }, accepted: TASKS, git: { 1: { files: 1, more: false, commits: 1 }, 2: "noGit", 3: "refused" } });
  const english = await inBoth("full", "DayPage.svelte", { ...page, day: desk });
  for (const part of ["Today, Thursday 31 December", "Recorded from 09:00 to 18:00.", "Between 10:00 and 10:30 the app was closed.", "the record was off", "the computer was asleep", "cannot be read", "The hours are those of the sessions, not yours", "Waiting for you now: 2", "1 h 1 min, 1 turn", "stopped by you", "open for 1 min; what it did is not known", "removed session", "removed project", "task 12 “Ranking”", "1 commit today", "Git was not found", "Git did not answer"])
    assert.ok(english.includes(part), part);
  const off = await opened({}, (now) => (now.on = false));
  assert.match(await inBoth("off", "DayPage.svelte", { ...page, day: off.desk }), /Record the days/);
  const full2 = await opened({}, (now) => (now.trouble = "Недостатъчно място"));
  assert.match(await inBoth("not written", "DayPage.svelte", { ...page, day: full2.desk }), /is not being written/);
  const shut = await opened({}, (now) => (now.refuses = true));
  assert.match(await inBoth("not read", "DayPage.svelte", { ...page, day: shut.desk }), /cannot be read/);
});

test("the box for an account: only the project of the session, until he says all", async () => {
  const { desk } = await opened({ days: { "2026-12-31": full }, accepted: TASKS });
  const box = { desk, names: NAMES, waiting: 2, give: nothing, close: nothing };
  assert.match(await inBoth("nobody", "Story.svelte", { ...box, takers: [] }), /No session is running/);
  const takers = [{ id: "9", project: 9, name: "Other", about: "" }, { id: "21", project: 2, name: "Session 1", about: "Magazine" }];
  const english = await inBoth("one", "Story.svelte", { ...box, takers });
  assert.ok(english.includes("Magazine: at least") || english.includes("Magazine\n"));
  assert.ok(!english.includes("Shop") && !english.includes("Ranking"));
});
