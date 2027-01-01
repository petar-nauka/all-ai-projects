// The two languages of the panel: nothing missing, and the true pages in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";
import { faultsOf } from "../../../words/faults.mjs";
import { ALL_TEXTS, assignment, changedWords, checkWords, commandOf, FORMS, markWords, problemWords, report, runWords, writerWords } from "../src/words.ts";

const src = join(import.meta.dirname, "../src");
const CYRILLIC = /[Ѐ-ӿ]/;
let vite, render, said;
const load = async (name) => { const page = await vite.ssrLoadModule(`/${name}`); return page.default ?? page; };
/** The page as it is drawn in a language, without its notes. */
function draw(page, props, language) {
  said = language;
  try {
    return render(page, { props }).body.replace(/<!--[^]*?-->/g, "");
  } finally {
    said = "bg";
  }
}
/** It says something in Bulgarian, and has not one Bulgarian letter in English. */
function inBoth(what, page, props) {
  assert.match(draw(page, props, "bg"), CYRILLIC, `${what} says something`);
  const english = draw(page, props, "en");
  assert.doesNotMatch(english, CYRILLIC, what);
  return english;
}

before(async () => {
  globalThis.deskLanguage = () => said;
  said = "bg";
  // Nobody answers in the place of the program.
  globalThis.window = { __TAURI_INTERNALS__: { transformCallback: () => 1, invoke: () => new Promise(() => {}) } };
  vite = await createServer({
    // A cache of its own: the tests run beside each other, and one would throw away the cache of another.
    cacheDir: "../node_modules/.vite-languages",
    root: src, configFile: false, plugins: [svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
});
after(async () => {
  await vite?.close();
  delete globalThis.deskLanguage;
});

test("no text stands outside words.ts", () => {
  for (const file of readdirSync(src).filter((name) => /\.(svelte|ts)$/.test(name) && name !== "words.ts")) {
    const code = readFileSync(join(src, file), "utf8").replace(/<!--[^]*?-->|\/\*[^]*?\*\/|(?<!:)\/\/.*$/gm, "");
    assert.doesNotMatch(code, CYRILLIC, file);
  }
});

test("every text is there in both languages, with the same things put in it", () => {
  // Signs round a name or a number, and nothing else.
  const alike = { P: ["number", "task", "inField", "draft"] };
  for (const [name, texts] of Object.entries(ALL_TEXTS)) assert.deepEqual(faultsOf(texts, alike[name]), [], name);
});

const row = (number, state, group, more = {}) => ({ number, project: 1, name: "Search", session: 1, group, state, aside: false, answered: false, cause: null, failure: null, question: null, why: [], stale: [], since: [], changedAt: 0, revision: 1, ...more });
const WHY = [{ Depends: { task: 2, state: "Queued" } }, { File: { file: "src/a", task: 2 } }, { Session: { task: 2 } }, { Total: { limit: 3 } }, { Project: { limit: 2 } }];
const ROWS = [
  row(1, "Queued", "queued", { why: WHY }),
  row(2, "Queued", "handed"),
  row(3, "Queued", "mayStart"),
  row(4, "Working", "works"),
  row(5, "Working", "works", { aside: true }),
  row(6, "Working", "works", { answered: true }),
  row(7, "Waiting", "waits", { question: "Which one?" }),
  row(8, "Review", "review", { stale: [{ path: "src/a", how: "Gone", hour: null }, { path: "b", how: "Changed", hour: 0 }] }),
  row(9, "Done", "done"),
  row(16, "Review", "review", { stale: [{ path: "src/a", how: "Added", hour: 0 }] }),
  row(10, "Interrupted", "failed", { cause: "Restart", question: "Which one?" }),
  row(11, "Interrupted", "failed", { cause: "Restart" }),
  row(12, "Interrupted", "failed", { cause: "Person" }),
  row(13, "Failed", "failed"),
  row(14, "Failed", "failed", { failure: "rate_limit", session: 3 }),
  row(15, "Failed", "failed", { session: 2 }),
];
async function filled() {
  const state = await vite.ssrLoadModule("/tasks.svelte.ts");
  state.tasks.rows.clear();
  for (const one of ROWS) state.tasks.rows.set(one.number, one);
  Object.assign(state.tasks, {
    here: true,
    order: ROWS.map((one) => one.number),
    limits: { total: 4, inProject: 2, taken: 3 },
    projects: new Map([[1, { number: 1, lead: 1, taken: 1 }]]),
    sessions: new Map([[1, { number: 1, project: 1, name: "Lead", program: "Codex", accountName: "Work" }], [2, { number: 2, project: 1, name: null, program: "Claude Code", accountName: "Work" }]]),
  });
  const place = state.placeOf(1);
  Object.assign(place, { ready: true, view: "queue", chosen: null, shown: null, text: "", from: null });
  return { state, place };
}
const draft = (id, more = {}) => ({ id, line: 2, name: "Search", goal: "g", expected: "e", files: "src", depends: "", accept: "a", session: null, ownCopy: false, ...more });

test("the queue in English, with a task in every state", async () => {
  const { place } = await filled();
  const panel = await load("TasksPanel.svelte");
  const english = inBoth("the queue", panel, { project: 1 });
  for (const one of ["Depends on #2 “Search”, which is not done yet (handed over)", "Error: the limit is reached", "Places taken: 3 of 4, in this project 1 of 2", "closed session", "2 files changed after the check", "1 file changed after the check"]) assert.ok(english.includes(one), one);
  for (const one of ROWS) {
    place.chosen = one.number;
    inBoth(`task ${one.number}`, panel, { project: 1 });
  }
});

test("a project with no tasks, with and without a lead session", async () => {
  const { state } = await filled();
  const panel = await load("TasksPanel.svelte");
  state.tasks.rows.clear();
  state.tasks.order = [];
  inBoth("nothing", panel, { project: 1 });
  state.tasks.projects = new Map([[1, { number: 1, lead: null, taken: 0 }]]);
  inBoth("nothing and no lead", panel, { project: 1 });
});

test("a proposal in English: its form too", async () => {
  const { place } = await filled();
  const create = await load("Create.svelte");
  const without = { draft: null, field: null, at: 0 };
  const faults = Object.keys(ALL_TEXTS.FAULTS);
  const fields = Object.keys(ALL_TEXTS.FIELDS);
  Object.assign(place, {
    from: 0,
    shown: {
      key: null, text: "x", changed: true, drafts: [draft(1), draft(2, { session: 2 })],
      ofText: faults.filter((one) => !["NoBegin", "NoEnd"].includes(one)).map((fault, line) => ({ ...without, line, fault })),
      ofDrafts: fields.map((field) => ({ line: null, draft: 0, field, at: 0, fault: "Missing" })),
    },
  });
  assert.ok(draw(create, { project: 1 }, "bg").includes(FORMS.bg));
  const english = draw(create, { project: 1 }, "en");
  assert.ok(english.includes(FORMS.en));
  assert.doesNotMatch(english, CYRILLIC);
  said = "en";
  assert.equal(problemWords({ line: 1, draft: null, field: null, at: 0, fault: "NoBegin" }), "The line “=== TASKS ===”, which begins a proposal, is missing");
  said = "bg";
});

const task = { number: 7, attempt: 1, name: "Search", goal: "g", expected: "e", files: ["src"], accept: ["a", "b"], note: "n", own_copy: true, state: "Review", outcome: { text: "t", files: ["src/a", "b"], proofs: [{ accept: 0, text: "p" }, { accept: 1, text: "said" }] }, checks: [{ id: 2, accept: 0, kind: "Before", text: "old", at: null, ran: null, again: null }, { id: 3, accept: 0, kind: "Own", text: "read it", at: 0, ran: null, again: null }] };
const detail = { stale: { files: ROWS[7].stale, checks: [3], since: [] }, follows: "Yes", apart: [], task, gaps: ["Text", { Proof: 1 }], outside: ["b"], depends: [{ number: 2, name: "Index", state: "Done" }], answer: null, unsaved: null, toldLead: null, wrote: [], later: [], runs: [], forgot: false, decides: [], writers: [] };

test("a text for a session is in the language of now, with what it may mean there", async () => {
  await filled();
  const page = await load("Text.svelte");
  const to = { number: 1, project: 1, name: "Lead", program: "Claude Code", accountName: "Work" };
  for (const make of [() => assignment(detail), () => report(detail, "Lead"), () => assignment({ ...detail, task: { ...task, files: [], note: null }, depends: [] })]) {
    said = "en";
    const text = make();
    said = "bg";
    assert.doesNotMatch(text, CYRILLIC);
    assert.match(make(), CYRILLIC);
  }
  said = "en";
  const text = report(detail, "Lead");
  for (const one of ["1. a\n   Checked by me: read it\n", "2. b\n   The session says, not checked: said", "a new one is needed:\n- src/a\n- b"]) assert.ok(text.includes(one), `${one}\n${text}`);
  assert.ok(!text.includes("said: p"), "what he has checked himself is not said a second time");
  assert.equal(changedWords({ path: "a", how: "Gone", hour: null }), "no longer there");
  assert.equal(changedWords({ path: "a", how: "Added", hour: 5 }), "added after the check");
  assert.match(changedWords({ path: "a", how: "Changed", hour: Date.UTC(2026, 11, 31, 12) }), /^changed on 31 December at \d\d:\d\d$/);
  said = "bg";
  for (const program of ["Claude Code", "Codex", ""])
    inBoth(`a text for ${program}`, page, { text: "/run it\n!dir\n@src /skill ultrathink a.png a@b \u200b $skill", to: { ...to, program }, hint: "", action: "Hand over", waits: false, give: async () => {}, cancel: () => {} });
  said = "en";
  for (const kind of Object.keys(ALL_TEXTS.MARKS).filter((one) => one !== "noProgram")) for (const known of [true, false]) assert.doesNotMatch(markWords({ kind, known }, "Codex"), CYRILLIC);
  said = "bg";
});

/** On 31 December at noon, Greenwich. */
const NOON = Date.UTC(2026, 11, 31, 12);
const ran = (good, more) => ({ id: 1, command: "npm test", folder: "", sure: true, good, code: null, began: 0, at: NOON, ...more });
const seen = (good, more = {}) => ({ id: 9, accept: 1, kind: "Seen", text: "npm test", at: NOON, ran: ran(good, more.ran), again: more.again ?? null });

test("a command that was seen is never said to be a check of the user", async () => {
  await filled();
  said = "en";
  const at = String.raw`31 December at \d\d:\d\d`;
  for (const [check, words] of [
    [seen(true), `^Seen: “npm test” ended without an error \\(${at}\\)\\.$`],
    [seen(true, { ran: { sure: false } }), `^Seen: .* \\(${at}\\), it may have run in another folder\\.$`],
    [seen(false, { ran: { code: 1, folder: "app" } }), `^Seen: “npm test” ended with an error, code 1 \\(${at}\\), in app\\.$`],
    [seen(true, { again: NOON }), `^Seen: .*\\. You looked at the files changed after it \\(${at}\\)\\.$`],
    [{ ...seen(true), kind: "Own", ran: null, text: "read it" }, `^You: read it \\(${at}\\)$`],
  ]) assert.match(checkWords(check), new RegExp(words));
  const told = (...checks) => report({ ...detail, task: { ...task, checks } }, "Lead").split("2. b\n   ")[1].split("\n")[0];
  const own = { ...seen(true), kind: "Own", ran: null, text: "read it" };
  assert.match(told(own), /^Checked by me: read it$/);
  assert.match(told(seen(true)), /^Seen: “npm test” ended without an error .* not what it checked\.$/);
  const old = { ...own, id: 1, kind: "Before", text: "old", at: null };
  assert.equal(told(old), "Written before 0.6.0, it is not known by whom: old");
  assert.equal(told(old, own), "Checked by me: read it");
  assert.match(told(own, seen(false)), /^The check did not pass\. Seen: “npm test” ended with an error/);
  assert.match(told(seen(false), own), /^Checked by me: read it$/);

  const sessions = new Map([[2, { number: 2, name: "Search" }]]);
  assert.equal(writerWords("Changed", { session: 2 }, sessions), "last seen written by Search");
  assert.equal(writerWords("Changed", { session: 3 }, sessions), "last seen written by closed session");
  assert.equal(writerWords("Changed", { session: null }, sessions), "last saved by you, in the editor");
  assert.equal(writerWords("Changed", undefined, sessions), "it is not known by whom");
  assert.equal(writerWords("Added", undefined, sessions), "");
  assert.match(runWords(ran(false, { folder: "app" })), /^error · 31 December at .* · in app$/);
  said = "bg";
});

test("the session is asked to run a named command by itself", () => {
  for (const [accept, command] of [["`npm test` passes", "npm test"], ["npm test passes", null], ["`a` and `b`", null], ["` `", null], ["one ` only", null]]) assert.equal(commandOf(accept), command, accept);
  said = "en";
  assert.ok(!assignment(detail).includes("back quotes"));
  assert.ok(assignment({ ...detail, task: { ...task, accept: ["`npm test` passes"] } }).includes("Run each command in back quotes by itself"));
  assert.ok(assignment({ ...detail, task: { ...task, accept: ["`a` and `b`"] } }).includes("Run each command in back quotes by itself"));
  said = "bg";
});

test("the files that the session was seen to write are in the form, and once saved they are his", async () => {
  await filled();
  const form = await load("ResultForm.svelte");
  const of = (more) => draw(form, { detail: { ...detail, answer: { text: "t", files: ["src/a"] }, wrote: ["src/a", "src/seen"], ...more }, marked: null, saving: () => () => {}, cancel: () => {} }, "en");
  assert.match(of({ task: { ...task, outcome: null, checks: [] } }), /src\/a\nsrc\/seen<\/textarea>/);
  assert.doesNotMatch(of({}), /src\/seen/);
  assert.match(of({ later: ["src/late"] }), /type="checkbox"[^>]*> src\/late</);
  const looked = (more) => of({ task: { ...task, ...more } });
  assert.ok(looked({ own_copy: true }).includes("its own copy of the project"));
  assert.ok(looked({ own_copy: false }).includes("Only the folders where the task may write were searched."));
  assert.ok(looked({ own_copy: false, files: [] }).includes("The task only reads, so the project folders were not searched"));
});

test("the form of a result in English", async () => {
  await filled();
  inBoth("the form", await load("ResultForm.svelte"), { detail: { ...detail, unsaved: { at: 0, what: { text: "t", files: "", proofs: ["", ""] } } }, marked: null, saving: () => () => {}, cancel: () => {} });
});
