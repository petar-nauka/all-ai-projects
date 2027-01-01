// The way back from what a file has replaced. The true pages, drawn without a window.
import assert from "node:assert/strict";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

let vite, render, Told, Before;
before(async () => {
  vite = await createServer({
    root: join(import.meta.dirname, "../src"),
    configFile: false,
    plugins: [svelte({ configFile: false })],
    logLevel: "error",
    appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    optimizeDeps: { noDiscovery: true },
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  Told = (await vite.ssrLoadModule("/Told.svelte")).default;
  Before = (await vite.ssrLoadModule("/Before.svelte")).default;
});
after(() => vite?.close());

const finished = { kind: "finished", project: 1, name: "Магазин", files: 2, sessions: 1, histories: 0, drafts: 0, removed: 0, replaced: null, texts: null, stayed: [], records: 0, without: [] };
const told = (more) => render(Told, { props: { told: { ...finished, ...more } } }).body.replace(/<!--.*?-->/gs, "");
const [ZIP, TEXTS] = ["Магазин 2026-12-30 10-20.zip", "Магазин 2026-12-30 10-20 сесии.zip"];
const WAY = /двойно щракване.*„files“.*Копирай/s;

test("beside what was replaced stands how it is put back", () => {
  const html = told({ replaced: ZIP });
  assert.match(html, /data-replaced[^>]*>.*„Магазин 2026-12-30 10-20\.zip“.*data-do="show"/s);
  assert.match(html, WAY);
  assert.match(html, /[Чч]ернова.*не се връща в програмата/s);
  assert.doesNotMatch(html, /data-texts/);
});

test("the texts of the sessions stand apart, and are only read", () => {
  const html = told({ replaced: ZIP, texts: TEXTS });
  const own = html.slice(html.indexOf("data-texts"));
  assert.match(own, /„Магазин 2026-12-30 10-20 сесии\.zip“.*data-do="show-texts"/s);
  assert.match(own, /не се връща в програмата/);
  assert.ok(html.indexOf("data-replaced") < html.indexOf("data-texts"));
  // Without a file of the project there is nothing to be copied back.
  assert.doesNotMatch(told({ texts: TEXTS }), WAY);
});

test("nothing is said of a way back when nothing was replaced", () => {
  assert.doesNotMatch(told({}), /data-replaced|data-texts|data-do="show/);
});

test("the way to what was replaced some earlier time is one line, and only when there is something", () => {
  const line = (there) => render(Before, { props: { there } }).body;
  assert.match(line(true), /data-before[^>]*>.*Заменено при предишно вземане.*data-do="show-before".*Покажи/s);
  assert.doesNotMatch(line(false), /data-before|Покажи/);
});
