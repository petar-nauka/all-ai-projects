// The two languages of the ideas: nothing missing, and the true page in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import * as own from "../src/words.ts";
import { made, PROJECTS, sources } from "./vite.mjs";

const src = join(import.meta.dirname, "../src");
const CYRILLIC = /[Ѐ-ӿ]/;
let vite, render, words, IdeasDesk, said = "bg";
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await sources("languages");
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  words = await vite.ssrLoadModule("/words.ts");
  ({ IdeasDesk } = await vite.ssrLoadModule("/ideas.svelte.ts"));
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
  assert.deepEqual([...faultsOf(own.W), ...faultsOf(own.WHY), ...faultsOf(own.F)], []);
});

test("every fault has its sentence, and one that is not known too", () => {
  for (said of ["bg", "en"]) {
    const files = Object.keys(words.WHY).map((why) => ({ kind: "file", why }));
    const all = ["empty", "too-long", "too-many", "bad-hour", "changed", "damaged", "newer"].map((kind) => ({ kind }));
    for (const fault of [...files, ...all, { kind: "disk", said: "x" }, { kind: "of a later one" }, undefined])
      assert.match(words.faultWords(fault), /\S.*[.x]$/, JSON.stringify(fault));
  }
  said = "bg";
});

test("the hour of an idea, short today and with its year in another one", () => {
  const now = new Date(2026, 11, 31, 14, 5);
  const told = () => ["2026-12-31 09:02", "2026-12-30 09:12", "2025-01-02 10:00"].map((at) => words.hourWords(at, now));
  assert.deepEqual(told(), ["днес 09:02", "30.12 09:12", "2.01.2025 г. 10:00"]);
  said = "en";
  assert.deepEqual(told(), ["today 09:02", "30 Dec 09:12", "2 Jan 2025 10:00"]);
  said = "bg";
});

const nothing = () => {};
const page = { projects: PROJECTS, only: undefined, back: { words: "Back", go: nothing }, key: "Ctrl+Shift+I", add: nothing, sessions: () => [], give: nothing, task: nothing, openFile: nothing };
const desk = async (given) => {
  const ideas = new IdeasDesk(made(given).bridge);
  await ideas.open();
  return ideas;
};

test("the page: empty, with a file, with one that waits, and with what does not open", async () => {
  assert.match(await inBoth("empty", "IdeasPage.svelte", { ...page, ideas: await desk() }), /with Ctrl\+Shift\+I/);
  await inBoth("a project alone", "IdeasPage.svelte", { ...page, only: 1, ideas: await desk() });
  const idea = (number, project, why) => ({ number, project, why, at: "2026-12-31 14:05", text: `idea ${number}` });
  const full = await desk({
    kept: { files: { 1: "notes/ideas.md", 2: "gone.md" }, ideas: [idea(1, 1, "unsaved"), idea(2, 1, "unsaved"), idea(3, 2, "gone"), idea(4, null, null)] },
    files: { 1: { items: [{ at: "2026-12-30 09:12", text: "of the file" }], other: true }, 2: { why: { kind: "file", why: "gone" } } },
  });
  full.removed = { project: 1, item: { at: "2026-12-30 09:12", text: "x" } };
  full.gave({ key: "n4" }, "Session 2");
  const english = await inBoth("full", "IdeasPage.svelte", { ...page, ideas: full });
  for (const part of ["2 ideas did not get into the file: the file is open here", "1 idea did not get into the file: the file or the folder is gone.", "The file has other text too", "The file cannot be read", "Session 2", "Undo", "No project"])
    assert.ok(english.includes(part), part);
  const broken = await desk();
  for (const kind of ["damaged", "newer"]) {
    broken.fault = { kind };
    await inBoth(kind, "IdeasPage.svelte", { ...page, ideas: broken });
  }
});

test("the field, the line after it, and the question about the file", async () => {
  const ideas = await desk({ kept: { files: { 1: "ideas.md" } }, files: { 1: { items: [], other: false } } });
  ideas.begin(1);
  await inBoth("the field", "NewIdea.svelte", { ideas, projects: PROJECTS, close: nothing });
  for (const why of [null, "busy"]) {
    ideas.told = { project: 1, why };
    assert.match(await inBoth("the line", "IdeaKept.svelte", { ideas, projects: PROJECTS, see: nothing }), /saved for “Shop”/);
  }
});

test("the name of a new file is in the language of now", async () => {
  // Its field begins with a name, so the page is drawn anew in each.
  const { default: file } = await vite.ssrLoadModule("/IdeasFile.svelte");
  const draw = () => render(file, { props: { ideas: {}, project: PROJECTS[0], close: nothing } }).body;
  assert.match(draw(), /идеи\.md/);
  said = "en";
  assert.doesNotMatch(draw().replace(/<!--[^]*?-->/g, ""), CYRILLIC);
  said = "bg";
});
