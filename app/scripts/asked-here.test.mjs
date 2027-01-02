// A request on its row in „Общ преглед“, drawn without a window and in both languages. When a press counts is
// tried in the window: trial-answer-here.mjs.
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { createServer } from "vite";
import { faultsOf } from "../../words/faults.mjs";
import { A } from "../src/lib/answerHereWords.ts";

const app = join(import.meta.dirname, "..");
let said = "bg";
let vite, render, Here;
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: app, configFile: join(app, "vite.config.ts"), logLevel: "error", appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    cacheDir: "node_modules/.vite-asked-here",
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  Here = (await vite.ssrLoadModule("/src/lib/AskedHere.svelte")).default;
});
after(async () => {
  delete globalThis.deskLanguage;
  await vite?.close();
});

const command = { talk: 3, number: 1, kind: "command", command: "git add .\ngit commit -m \"опит\"", files: [], others: 0, folder: "C:\\проект", reason: "Записва промените", helper: false, behind: 0, ends: false, why: null };
const draw = (seen, { may = false, who = "Codex", question = "git add . git commit…", language = "bg" } = {}) => {
  said = language;
  try {
    return render(Here, { props: { answer: { who, may, seen: { ...command, ...seen } }, question, session: 5, open() {} } }).body.replace(/<!--.*?-->/gs, "");
  } finally {
    said = "bg";
  }
};
const buttons = (page) => [...page.matchAll(/data-do="(\w+)"/g)].map((one) => one[1]);

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(A), []));

test("a plain command stands whole, with „Веднъж“ and „Откажи“ and nothing that lasts longer", () => {
  const page = draw({}, { may: true });
  assert.match(page, /<pre[^>]*>git add \.\ngit commit -m "опит"<\/pre>/);
  assert.match(page, /C:\\проект/);
  assert.match(page, /Записва промените/);
  assert.deepEqual(buttons(page), ["once", "deny"]);
  assert.ok(!/винаги|сесията/i.test(page.replace(/title="[^"]*"/g, "")));
  // Nobody has read it yet.
  assert.equal([...page.matchAll(/aria-disabled="true"/g)].length, 2);
});

test("what cannot stand whole says why, and opens the session", () => {
  for (const why of ["long", "warns", "more"]) {
    const page = draw({ command: null, why });
    assert.deepEqual(buttons(page), ["deny", "open"], why);
    assert.ok(page.includes(A[why]) && page.includes("git add . git commit…"), why);
  }
});

test("files are named, and open for the comparison", () => {
  const page = draw({ kind: "files", command: null, files: ["а.md", "б/в.css"], others: 3 });
  assert.deepEqual(buttons(page), ["deny", "open"]);
  for (const one of ["а.md", "б/в.css", "и още 3", "Виж промените"]) assert.ok(page.includes(one), one);
  assert.match(draw({ kind: "files", command: null }), /не показа какви са промените/);
});

test("a „no“ that ends more than this one says so in words", () => {
  const visible = (page) => page.replace(/title="[^"]*"/g, "");
  assert.match(visible(draw({ ends: true }, { who: "OpenCode", may: true })), /„Откажи“ спира хода на OpenCode\./);
  assert.match(visible(draw({ ends: true, behind: 2 }, { who: "OpenCode", may: true })), /и отказва и още 2 искания, които не си прочел/);
  assert.match(visible(draw({ behind: 1 }, { may: true })), /чака още 1 искане/);
  assert.match(visible(draw({ helper: true, why: "warns", command: null })), /Пита помощник на Codex/);
});

test("a hidden sign is written out, and the page speaks English too", () => {
  assert.match(draw({ kind: "files", command: null, files: ["а\u202eб.md"] }), /⟨U\+202E⟩/);
  const page = draw({}, { may: true, language: "en" });
  assert.match(page, /Allow once/);
  assert.ok(!/[а-я]/i.test(page.replace(/<pre[^>]*>.*?<\/pre>|<p class="soft[^>]*>.*?<\/p>/gs, "")), page);
});
