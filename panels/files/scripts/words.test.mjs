// The two languages of the panel: nothing missing, and the true parts in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { EditorState } from "@codemirror/state";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";
import { faultsOf } from "../../../words/faults.mjs";
import { excerpt } from "../src/excerpt.ts";
import { excerptPut } from "../src/giving.ts";
import { question, unsavedWords, why } from "../src/going.ts";
import { render } from "../src/markdown.ts";
import { size } from "../src/paths.ts";
import { W } from "../src/words.ts";
import { pages } from "./pages.mjs";

const BULGARIAN = /[Ѐ-ӿ]/;
let said = "bg";
const inLanguage = (language, what) => {
  said = language;
  try {
    return what();
  } finally {
    said = "bg";
  }
};
const english = (what) => inLanguage("en", what).replaceAll("\u00a0", " ");

let vite;
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: join(import.meta.dirname, ".."), configFile: false, plugins: [svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the panel run beside each other.
    cacheDir: "node_modules/.vite-words",
  });
});
after(async () => {
  await vite?.close();
  delete globalThis.deskLanguage;
});

/** Only quotes around what is given. */
const QUOTES = ["outside.notDone", "delete.quoted", "delete.stands"];
test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W, QUOTES), []));

test("no text stands outside the file of the words", () => {
  const src = join(import.meta.dirname, "../src");
  /** What a person who reads the code is told is no text of the panel. */
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const found = readdirSync(src).filter((name) => name !== "words.ts" && BULGARIAN.test(code(readFileSync(join(src, name), "utf8"))));
  assert.deepEqual(found, []);
});

test("not one Bulgarian letter is left in the English parts", async () => {
  const { render: draw } = await vite.ssrLoadModule("svelte/server");
  for (const [n, [name, props]] of pages().entries()) {
    const part = (await vite.ssrLoadModule(`/src/${name}.svelte`)).default;
    const drawn = (language) => inLanguage(language, () => draw(part, { props }).body.replace(/<!--.*?-->/gs, ""));
    if (name !== "Menu") assert.match(drawn("bg"), BULGARIAN, `${n} ${name} says something`);
    assert.doesNotMatch(drawn("en"), BULGARIAN, `${n} ${name}`);
  }
});

test("what is put together of several texts is a whole sentence in English too", () => {
  const goes = (kind, files = 0, folders = 0, links = 0) => ({ kind, files, folders, links });
  const back = "It goes to the Windows Recycle Bin, and you can restore it from there.";
  assert.equal(english(() => question("a.md", goes("file", 1))), `Delete the file “a.md”? ${back}`);
  assert.equal(
    english(() => question("Old", goes("folder", 1200, 2, 1))),
    `Delete the folder “Old” with everything in it: 1,200 files, 2 folders and 1 link? ${back} What the links lead to is not touched.`,
  );
  assert.match(english(() => unsavedWords(["1", "2", "3", "4", "5"])), /in “1”, “2”, “3” and 2 more files\./);
  assert.equal(english(() => why({ code: "locked", detail: null, path: null, goes: null }, "Old", "folder", String)), "Another program is holding the folder. Nothing was deleted.");
  assert.equal(english(() => excerptPut("Article", new Date(2026, 0, 2, 13, 45, 6))), "The excerpt was put into “Article” at 13:45:06 and waits for you to press Enter there.");
  assert.deepEqual([12, 1, 1536, 1024 ** 2 * 2.5].map((n) => english(() => size(n))), ["12 bytes", "1 byte", "1.5 KB", "2.5 MB"]);
});

test("what goes to a session begins in the language of now, and the marked text stays as it is", () => {
  const state = EditorState.create({ doc: "едно\nдве", selection: { anchor: 0, head: 8 } });
  assert.equal(inLanguage("en", () => excerpt("a.md", state)).text, "File: a.md\nLines: 1–2\n\nедно\nдве");
  assert.match(inLanguage("en", () => render("![изгрев](a.png)")), /Picture: изгрев</);
});

test("the package of the editor is answered in the language of now, also for a text that is open already", async () => {
  const { extensions } = await vite.ssrLoadModule("/src/look.ts");
  globalThis.document ??= { documentElement: {} };
  globalThis.getComputedStyle ??= () => ({ getPropertyValue: () => "" });
  const state = EditorState.create({ extensions: extensions("a.md", false) });
  assert.equal(state.phrase("Find"), "Търси");
  assert.equal(inLanguage("en", () => state.phrase("Replace")), "Replace with");
  assert.equal(inLanguage("en", () => state.phrase("$ unchanged lines", 12)), "12 unchanged lines");
});
