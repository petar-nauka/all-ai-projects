// The two languages of the panel: nothing missing, and the true parts in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";
import { faultsOf } from "../../../words/faults.mjs";
import { W } from "../src/words.ts";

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

let vite, words, panel;
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: join(import.meta.dirname, ".."), configFile: false, plugins: [svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the panel run beside each other.
    cacheDir: "node_modules/.vite-words",
  });
  words = await vite.ssrLoadModule("/src/words.ts");
  panel = await vite.ssrLoadModule("/src/shown.ts");
});
after(async () => {
  await vite?.close();
  delete globalThis.deskLanguage;
});

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W), []));

test("no text stands outside the file of the words", () => {
  const src = join(import.meta.dirname, "../src");
  const code = (text) => text.replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  const found = readdirSync(src).filter((name) => name !== "words.ts" && BULGARIAN.test(code(readFileSync(join(src, name), "utf8"))));
  assert.deepEqual(found, []);
});

const none = { is: "none" };
const text = (all, ends = "lf") => ({ is: "text", text: all, bom: false, ends });
const file = (kind, more = {}) => ({ path: "a.md", was: null, kind, taken: "no", secret: false, folder: false, filtered: false, ...more });

test("what is said of a file and in place of the list has no Bulgarian letter in English", () => {
  const all = () => [
    ...["noGit", "noRepository", "stopped"].flatMap((state) => words.instead({ state })),
    ...words.instead("clean"),
    words.instead({ state: "refused", why: "" })[0],
    ...["none", "notText", "encoding", "link", "folder", "missing", "outside", "secret", "closed"].map((is) => words.why({ is })),
    words.why({ is: "tooLarge", size: 6.5 * 1024 * 1024 }),
    ...["conflict", "changed", "renamed", "added", "deleted", "new"].flatMap((kind) => [
      ...panel.shown(file(kind, { filtered: true }), { old: text("1", "crLf"), new: text("2", "mixed"), same: null }).notes,
      ...panel.shown(file(kind), { old: none, new: none, same: null }).notes,
      ...["whole", "bom", "ends"].flatMap((same) => panel.shown(file(kind), { old: text("1"), new: text("1", "crLf"), same }).notes),
    ]),
  ];
  for (const one of inLanguage("en", all)) assert.doesNotMatch(one, BULGARIAN);
  for (const one of inLanguage("bg", all)) assert.match(one, BULGARIAN);
  assert.equal(inLanguage("en", () => words.why({ is: "tooLarge", size: 6.5 * 1024 * 1024 })), "It is 6.5 MB. Files of up to 5 MB are compared.");
  assert.deepEqual(inLanguage("en", () => [W.differ(1), W.differ(1200)]), ["1 file differs", "1,200 files differ"]);
});

test("the panel itself, before Git has answered, has none either", async () => {
  const { render } = await vite.ssrLoadModule("svelte/server");
  const page = (await vite.ssrLoadModule("/src/ChangesPanel.svelte")).default;
  const drawn = (language) => inLanguage(language, () => render(page, { props: { project: 1, open: () => {} } }).body);
  assert.match(drawn("bg"), BULGARIAN);
  assert.doesNotMatch(drawn("en"), BULGARIAN);
});
