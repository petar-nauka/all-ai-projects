// The two languages of the panel: nothing missing, and the true pages in each, drawn without a window.
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { compileModule } from "svelte/compiler";
import { createServer } from "vite";
import { inBoth } from "../../../words/both.ts";
import { faultsOf } from "../../../words/faults.mjs";
import { partsOf } from "../src/list.ts";
import { W } from "../src/words.ts";

let said = "bg";
const inLanguage = (language, what) => {
  said = language;
  try {
    return what();
  } finally {
    said = "bg";
  }
};
before(() => (globalThis.deskLanguage = () => said));
after(() => delete globalThis.deskLanguage);

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W), []));

test("the check sees what it is for", () => {
  const bad = inBoth(
    { a: "Да", b: (n) => `Още ${n}`, c: "Име", d: "Чакай…", e: "Край", f: { g: "Вътре" } },
    { a: "Да", b: () => "More", c: " ", d: "Wait", f: { g: "Вътре" } },
  );
  assert.deepEqual(faultsOf(bad), [
    "a: Bulgarian letters in the English",
    "b: what is given at place 1 is only in one language",
    "c: empty",
    "d: ends in another way",
    "e: only in one language",
    "f.g: Bulgarian letters in the English",
  ]);
});

const project = (id, name, more = {}) => ({ id, name, folder: `C:\\Trial\\${id}`, group: null, favourite: null, lastFront: null, open: false, front: false, ...more });
const ALL = [project(1, "Shop", { favourite: 1 }), project(2, "Garden", { lastFront: 5 }), project(3, "Notes", { group: "School" })];

test("the parts have their names in each, and a group keeps the name that he gave it", () => {
  const titles = () => partsOf([...ALL, project(4, "Архив", { group: "Клуб" })], []).map((part) => part.title);
  assert.deepEqual(inLanguage("bg", titles), ["Любими", "Последни", "Клуб", "School", "Без група"]);
  assert.deepEqual(inLanguage("en", titles), ["Favourites", "Recent", "School", "Клуб", "No group"]);
});

let vite;
before(async () => {
  vite = await createServer({
    root: join(import.meta.dirname, ".."), configFile: false, plugins: [svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the panel run beside each other.
    cacheDir: "node_modules/.vite-words",
  });
});
after(() => vite?.close());

test("not one Bulgarian letter is left on the English pages", async () => {
  const { render } = await vite.ssrLoadModule("svelte/server");
  const load = async (name) => (await vite.ssrLoadModule(`/src/${name}.svelte`)).default;
  const nothing = () => {};
  const pages = [
    ["ProjectsPanel", { projects: ALL }],
    ["ProjectsPanel", { projects: [] }],
    ["Remove", { project: ALL[0], goesWith: () => "", act: nothing, close: nothing }],
    ["Rename", { group: "School", groups: [], act: nothing, close: nothing }],
    ["ToGroup", { project: ALL[0], groups: ["School"], act: nothing, close: nothing }],
  ];
  for (const [name, props] of pages) {
    const page = await load(name);
    const draw = (language) => inLanguage(language, () => render(page, { props }).body.replace(/<!--.*?-->/gs, ""));
    assert.match(draw("bg"), /[Ѐ-ӿ]/, `${name} says something`);
    assert.doesNotMatch(draw("en"), /[Ѐ-ӿ]/, name);
  }
});

test("a change of the language is seen at once by whoever shows a text", async () => {
  const place = mkdtempSync(join(import.meta.dirname, "tmp-"));
  try {
    // The page half of the compiler: on the server side nothing is drawn a second time.
    const source = `import { flushSync } from "svelte"; import { W } from "../../src/words.ts";
      ${readFileSync(join(import.meta.dirname, "../../../words/language.svelte.ts"), "utf8").replace(/^import type.*$/m, "").replace("$state<{ language: Language }>", "$state").replace("language: Language", "language")}
      export const seen = []; const stop = $effect.root(() => { $effect(() => void seen.push(W.pane)); });
      flushSync(); speak("en"); flushSync(); speak("bg"); flushSync(); stop();`;
    const { js } = compileModule(source, { generate: "client", filename: "seen.svelte.js" });
    const client = new URL("index-client.js", import.meta.resolve("svelte/compiler").replace("compiler/index.js", "")).href;
    writeFileSync(join(place, "seen.mjs"), js.code.replace(/from ["']svelte["']/g, `from "${client}"`));
    const { seen } = await import(pathToFileURL(join(place, "seen.mjs")).href);
    assert.deepEqual(seen, ["Проекти", "Projects", "Проекти"]);
  } finally {
    rmSync(place, { recursive: true, force: true });
    globalThis.deskLanguage = () => said;
  }
});
