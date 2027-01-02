// What the window puts below a row whose request can be answered there: it belongs to the row and is not in its
// button. Drawn without a window.
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

const root = join(import.meta.dirname, "..");
let vite, render, Panel, picture, asRaw;
before(async () => {
  // The bridge says nothing here: the rows are given below.
  globalThis.window = { __TAURI_INTERNALS__: { transformCallback: () => 0, invoke: () => new Promise(() => {}) } };
  vite = await createServer({
    root, configFile: false, logLevel: "error", appType: "custom", plugins: [svelte()],
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true }, cacheDir: "node_modules/.vite-answer",
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  asRaw = (await vite.ssrLoadModule("svelte")).createRawSnippet;
  Panel = (await vite.ssrLoadModule("/src/OverviewPanel.svelte")).default;
  ({ picture } = await vite.ssrLoadModule("/src/picture.svelte.ts"));
});
after(() => {
  delete globalThis.window;
  return vite?.close();
});

const row = (key, more) => ({ key, group: "waits", where: { project: 1, session: 1, task: null }, projectName: "п", sessionName: key, accountName: "а", taskName: null, question: `иска ${key}`, words: "чака", short: "чака", since: null, kept: false, ...more });
const draw = (rows, answer) => {
  picture.groups = [{ id: "waits", words: "Чакат те" }];
  picture.rows.clear();
  for (const one of rows) picture.rows.set(one.key, one);
  picture.order = rows.map((one) => one.key);
  return render(Panel, { props: { go() {}, answer } }).body.replace(/<!--.*?-->/gs, "");
};

test("the part stands below its own row, out of its button, and the question is not said twice", () => {
  const answer = asRaw((one) => ({ render: () => `<i>отговор за ${one().key}</i>` }));
  const page = draw([row("s1", { answer: { any: 1 } }), row("s2")], answer);
  assert.match(page, /<\/button>\s*<div data-below="s1"><i>отговор за s1<\/i><\/div>/);
  assert.ok(!page.includes("иска s1") && page.includes("иска s2"));
  assert.ok(!page.includes('data-below="s2"'));
});

test("a window that answers nothing shows the question as before", () => {
  const page = draw([row("s1", { answer: { any: 1 } })]);
  assert.ok(page.includes("иска s1") && !page.includes("data-below"));
});
