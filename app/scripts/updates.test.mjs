// The line on the version and the updates, without a window: node --test scripts/updates.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { createServer } from "vite";
import { faultsOf } from "../../words/faults.mjs";
import { U } from "../src/lib/updatesWords.ts";

const app = join(import.meta.dirname, "..");
let said = "bg";
let vite, render, Updates;
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: app, configFile: join(app, "vite.config.ts"), logLevel: "error", appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the window run beside each other.
    cacheDir: "node_modules/.vite-updates",
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  Updates = (await vite.ssrLoadModule("/src/lib/Updates.svelte")).default;
});
after(async () => {
  delete globalThis.deskLanguage;
  await vite?.close();
});

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(U), []));

test("it says what is here and never that it is the newest", () => {
  assert.equal(U.line("Claude Code", "2.1.358"), "Claude Code 2.1.358. Тук не се обновява сам.");
  assert.equal(U.line("Codex", null), "Codex. Тук не се обновява сам.");
  assert.doesNotMatch(readFileSync(join(app, "src/lib/updatesWords.ts"), "utf8").replace(/\/\/.*$/gm, ""), /най-нов|newest|latest|up to date/i);
});

test("drawn in both languages, with a button for the official page", () => {
  for (const [language, line, how] of [["bg", "Claude Code. Тук не се обновява сам.", "Как се обновява"], ["en", "Claude Code. It does not update itself here.", "How to update"]]) {
    said = language;
    const page = render(Updates, { props: { client: "claude-code" } }).body.replace(/<!--.*?-->/gs, "");
    said = "bg";
    assert.ok(page.includes(line) && page.includes(how), page);
    if (language === "en") assert.doesNotMatch(page, /[Ѐ-ӿ]/);
  }
});

test("what it says of the updates is what the start does", () => {
  const start = readFileSync(join(app, "src-tauri/crates/desk-core/src/start.rs"), "utf8");
  for (const what of ['["DISABLE_UPDATES", "DISABLE_AUTOUPDATER"]', '"check_for_update_on_startup=false"']) assert.ok(start.includes(what), what);
});
