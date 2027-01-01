// What the window knows of the ideas, with a program made up here.
import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { made, PROJECTS, sources } from "./vite.mjs";

let vite, IdeasDesk, hourOf;
before(async () => {
  vite = await sources("state");
  ({ IdeasDesk } = await vite.ssrLoadModule("/ideas.svelte.ts"));
  ({ hourOf } = await vite.ssrLoadModule("/words.ts"));
});
after(() => vite?.close());

const NOW = new Date(2026, 11, 31, 14, 5);
const AT = "2026-12-31 14:05";
const rest = (ms = 60) => new Promise((r) => setTimeout(r, ms));
const rows = (desk, only) => desk.groups(PROJECTS, only).map((g) => [g.project?.name ?? null, g.rows.map((r) => r.text), g.waits]);
async function desk(given) {
  const program = made(given);
  const ideas = new IdeasDesk(program.bridge);
  await ideas.open();
  return { ...program, ideas };
}

test("the hour is that of the clock on the wall", () => {
  assert.equal(hourOf(NOW), AT);
  assert.equal(hourOf(new Date(2027, 0, 2, 3, 4)), "2027-01-02 03:04");
});

test("an idea is kept for its project, and the field is empty after it", async () => {
  const { ideas, now } = await desk();
  ideas.begin(1);
  ideas.typed.text = "one";
  await ideas.keep(NOW);
  assert.deepEqual(now.ideas.map(({ project, at, text }) => [project, at, text]), [[1, AT, "one"]]);
  assert.deepEqual(ideas.told, { project: 1, why: null });
  ideas.begin(2);
  assert.deepEqual({ ...ideas.typed }, { project: 2, text: "" });
  ideas.hush();
});

test("a draft that is still being written does not come back after its idea", async () => {
  const { ideas, now, calls } = await desk();
  ideas.begin(1);
  ideas.typed.text = "hal";
  ideas.keepDraft(true);
  ideas.typed.text = "half";
  ideas.keepDraft();
  await ideas.keep(NOW);
  await rest(500);
  assert.deepEqual(calls.map(([what]) => what), ["draft", "add"]);
  assert.deepEqual([now.draft.text, ideas.kept.draft.text], ["", ""]);
  ideas.hush();
});

test("what was typed is there at the next opening, for the project of that time", async () => {
  const { ideas, bridge } = await desk();
  ideas.begin(1);
  ideas.typed.text = "half";
  ideas.keepDraft(true);
  ideas.begin(2);
  assert.deepEqual({ ...ideas.typed }, { project: 1, text: "half" });
  await rest();
  const again = new IdeasDesk(bridge);
  await again.load();
  again.begin(null);
  assert.deepEqual({ ...again.typed }, { project: 1, text: "half" });
});

test("what is refused stays in the field", async () => {
  const { ideas } = await desk();
  ideas.begin(null);
  ideas.typed.text = "  ";
  await assert.rejects(ideas.keep(NOW), { kind: "empty" });
  assert.equal(ideas.typed.text, "  ");
  assert.equal(ideas.told, null);
});

test("of two in one minute the later is first", async () => {
  const { ideas } = await desk();
  for (const text of ["first", "second"]) {
    ideas.typed = { project: 1, text };
    await ideas.keep(NOW);
  }
  assert.deepEqual(rows(ideas), [["Shop", ["second", "first"], 0]]);
  ideas.hush();
});

test("the file gets it after it is kept; one that is refused waits with its reason", async () => {
  const { ideas, files, now, refuse } = await desk({ kept: { files: { 1: "ideas.md" } }, files: { 1: { items: [{ at: "2026-12-30 09:00", text: "old" }], other: true } } });
  assert.deepEqual(rows(ideas), [["Shop", ["old"], 0]]);
  ideas.begin(1);
  ideas.typed.text = "new";
  await ideas.keep(NOW);
  await rest();
  assert.deepEqual([files[1].items.length, now.ideas.length], [2, 0]);
  assert.deepEqual(rows(ideas), [["Shop", ["new", "old"], 0]]);

  refuse("no-right");
  ideas.typed = { project: 1, text: "waits" };
  await ideas.keep(new Date(2026, 11, 31, 15, 0));
  await rest();
  assert.deepEqual(ideas.told, { project: 1, why: "no-right" });
  const [group] = ideas.groups(PROJECTS);
  assert.deepEqual([group.waits, group.why, group.rows[0].text], [1, "no-right", "waits"]);
  refuse(null);
  await ideas.again(1);
  assert.deepEqual(rows(ideas), [["Shop", ["waits", "new", "old"], 0]]);
  ideas.hush();
});

test("one that a sudden end left in both is seen once and waits for nothing", async () => {
  const both = { at: AT, text: "both" };
  const { ideas } = await desk({ kept: { files: { 1: "ideas.md" }, ideas: [{ number: 1, project: 1, why: null, ...both }] }, files: { 1: { items: [both], other: false } } });
  assert.deepEqual(rows(ideas), [["Shop", ["both"], 0]]);
});

test("a file that is not read says why, and hides none of what waits", async () => {
  const why = { kind: "file", why: "gone" };
  const { ideas } = await desk({ kept: { files: { 1: "ideas.md" }, ideas: [{ number: 1, project: 1, why: "gone", at: AT, text: "a" }] }, files: { 1: { why } } });
  const [group] = ideas.groups(PROJECTS);
  assert.deepEqual([group.read, group.waits], [{ why }, 1]);
});

test("the projects in their order, then those for none and of a project that is gone", async () => {
  const one = (number, project, text, at = AT) => ({ number, project, at, text, why: null });
  const { ideas } = await desk({ kept: { ideas: [one(1, null, "none"), one(2, 2, "early", "2026-12-30 09:00"), one(3, 2, "late"), one(4, 77, "of a gone one")] } });
  assert.deepEqual(rows(ideas), [["Magazine", ["late", "early"], 0], [null, ["of a gone one", "none"], 0]]);
  assert.deepEqual(rows(ideas, 1), [["Shop", [], 0]], "one alone is there without an idea: there he chooses a file");
  assert.deepEqual(rows(ideas, null)[0][0], null);
});

test("removed, and given back with its own hour", async () => {
  const { ideas, files, now } = await desk({ kept: { files: { 1: "ideas.md" }, draft: { project: null, text: "typed" } }, files: { 1: { items: [{ at: "2026-12-30 09:00", text: "old" }], other: true } } });
  const [row] = ideas.groups(PROJECTS)[0].rows;
  await ideas.remove(row);
  assert.deepEqual([files[1].items.length, ideas.removed.item.text], [0, "old"]);
  await ideas.undo();
  assert.deepEqual(files[1].items, [{ at: "2026-12-30 09:00", text: "old" }]);
  assert.equal(now.draft.text, "typed", "the field keeps what is typed in it");
  assert.equal(ideas.removed, null);
  files[1].items[0].text = "changed meanwhile";
  await assert.rejects(ideas.remove(row), { kind: "changed" });
});

test("those that were in the program go into the file that he has chosen, and new ones stay after he stops it", async () => {
  const { ideas, files } = await desk();
  ideas.typed = { project: 1, text: "before" };
  await ideas.keep(NOW);
  await ideas.keepIn(1, "ideas.md", true);
  assert.equal(files[1].items.length, 1);
  await assert.rejects(ideas.keepIn(1, "ideas.md", true), { why: "taken" });
  await ideas.keepHere(1);
  ideas.typed = { project: 1, text: "after" };
  await ideas.keep(NOW);
  assert.equal(files[1].items.length, 1);
  assert.deepEqual(rows(ideas), [["Shop", ["after"], 0]]);
  ideas.hush();
});

test("one for no project goes to one", async () => {
  const { ideas, now } = await desk();
  ideas.typed = { project: null, text: "a" };
  await ideas.keep(NOW);
  await ideas.moveTo(now.ideas[0].number, 2);
  assert.deepEqual(rows(ideas), [["Magazine", ["a"], 0]]);
  ideas.hush();
});

/** Answers of the program that come only when they are let go, as from a slow disk. */
function held(bridge, what) {
  const true_ = bridge[what];
  const waiting = [];
  bridge[what] = async (...given) => {
    const answer = await true_(...given);
    await new Promise((go) => waiting.push(go));
    return answer;
  };
  return () => waiting.splice(0).forEach((go) => go());
}
const OLD = { kept: { files: { 1: "ideas.md" } }, files: { 1: { items: [{ at: "2026-12-30 09:00", text: "old" }], other: false } } };

test("on its way into the file it cannot be moved, waits for nothing and is never out of sight", async () => {
  const { ideas, bridge, files, now: kept } = await desk(structuredClone(OLD));
  const [written, seen] = [held(bridge, "toFile"), held(bridge, "inFile")];
  ideas.typed = { project: 1, text: "new" };
  await ideas.keep(NOW);
  const now = () => ideas.groups(PROJECTS)[0];
  assert.deepEqual([now().rows.map((r) => [r.text, r.goes]), now().waits], [[["new", true], ["old", false]], 0]);
  // Also what was open before it went: a menu, a field.
  const [row] = now().rows;
  for (const does of [() => ideas.moveTo(row.number, 2), () => ideas.rewrite(row.number, "other"), () => ideas.remove(row)]) await assert.rejects(does, { kind: "changed" });
  written();
  await rest();
  // The file is not read by the page yet.
  assert.deepEqual([now().rows.map((r) => [r.text, r.number, r.goes]), now().waits], [[["new", null, false], ["old", null, false]], 0]);
  seen();
  await rest();
  assert.deepEqual(now().rows.map((r) => r.text), ["new", "old"]);
  assert.deepEqual([files[1].items.map((one) => one.text), kept.ideas], [["old", "new"], []]);
  ideas.hush();
});

test("one that the file refuses may be moved again, also when nothing answers", async () => {
  const { ideas, bridge, refuse } = await desk(structuredClone(OLD));
  refuse("busy");
  ideas.typed = { project: 1, text: "new" };
  await ideas.keep(NOW);
  await rest();
  assert.deepEqual([ideas.groups(PROJECTS)[0].rows[0].goes, ideas.groups(PROJECTS)[0].waits], [false, 1]);
  bridge.toFile = async () => Promise.reject({ kind: "disk", said: "" });
  await assert.rejects(ideas.again(1));
  assert.equal(ideas.groups(PROJECTS)[0].rows[0].goes, false);
  ideas.hush();
});
