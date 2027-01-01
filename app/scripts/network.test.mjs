// The field for a proxy and for certificates, without a window: node --test scripts/network.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { createServer } from "vite";
import { faultsOf } from "../../words/faults.mjs";
import { T } from "../src/lib/networkWords.ts";

const app = join(import.meta.dirname, "..");
let said = "bg";
let vite, render, Field;
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: app, configFile: join(app, "vite.config.ts"), logLevel: "error", appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the window run beside each other.
    cacheDir: "node_modules/.vite-network",
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  Field = (await vite.ssrLoadModule("/src/lib/NetworkField.svelte")).default;
});
after(async () => {
  delete globalThis.deskLanguage;
  await vite?.close();
});
const draw = (language, stands) => {
  said = language;
  try {
    return render(Field, { props: { stands } }).body.replace(/<!--.*?-->/gs, "");
  } finally {
    said = "bg";
  }
};

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(T), []));

test("the names that are set, or that there are none, and the choice", () => {
  const set = { goes: true, names: ["HTTPS_PROXY", "NO_PROXY"] };
  assert.match(draw("bg", set), /Зададени в Windows: HTTPS_PROXY, NO_PROXY/);
  assert.match(draw("bg", set), /<input[^>]*checked/);
  const none = draw("en", { goes: false, names: [] });
  assert.match(none, /No such settings are set in Windows\./);
  assert.doesNotMatch(none, /<input[^>]*checked|[Ѐ-ӿ]/);
});

test("the page has no way to a value", () => {
  const rust = readFileSync(join(app, "src-tauri/src/network.rs"), "utf8");
  assert.match(rust, /pub struct Stands \{\s*goes: bool,[^}]*names: Vec<String>,\s*\}/);
  assert.equal(rust.match(/derive\([^)]*Serialize/g).length, 1);
});
