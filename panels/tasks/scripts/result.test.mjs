// That a result which was saved does not come back as one that was not. The page is the true one
// and has no window; in the place of the program stands a small one, with a disk that writes when
// the test lets it.
import assert from "node:assert/strict";
import { join } from "node:path";
import test, { after, before, beforeEach } from "node:test";
import { setImmediate as turn } from "node:timers/promises";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

const detail = { task: { number: 7, attempt: 1 } };
const outcome = { text: "Готово е", files: [], proofs: [] };
const letters = (text) => ({ text, files: "", proofs: [] });
let vite, page;
/** What the page has asked for, in its order; what is on the disk; the writings that wait. */
let asked, disk, waiting;

const program = {
  keep_unsaved: ({ what }) => {
    asked.push(`letters: ${what.text}`);
    return new Promise((done) => waiting.push(() => ((disk.unsaved = what.text), done("Changed"))));
  },
  // As `result` of `desk-tasks`: it takes the unsaved text away in the same writing.
  result: async ({ outcome }) => {
    asked.push("result");
    Object.assign(disk, { result: outcome.text, unsaved: null });
    return "Changed";
  },
};

before(async () => {
  globalThis.window = { __TAURI_INTERNALS__: { transformCallback: () => 1, invoke: (name, what) => program[name.split("|")[1]](what) } };
  vite = await createServer({
    root: join(import.meta.dirname, "../src"),
    // A cache of its own: the tests run beside each other, and one would throw away the cache of another.
    cacheDir: "../node_modules/.vite-result",
    configFile: false,
    plugins: [svelte({ configFile: false })],
    logLevel: "error",
    appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    optimizeDeps: { noDiscovery: true },
  });
});
after(() => vite?.close());
beforeEach(async () => {
  [asked, disk, waiting] = [[], { result: null, unsaved: null }, []];
  vite.moduleGraph.invalidateAll();
  page = await vite.ssrLoadModule("/tasks.svelte.ts");
});

/** Until the page has asked for so many things. A page that never does fails here by its words. */
async function asks(...wanted) {
  for (const end = Date.now() + 10_000; asked.length < wanted.length && Date.now() < end; ) await turn();
  assert.deepEqual(asked, wanted);
}
/** Lets the disk write whatever comes, until the result is given. */
async function writes(given) {
  let over = false;
  const end = given.finally(() => (over = true));
  for (const late = Date.now() + 10_000; !over && Date.now() < late; await turn()) waiting.shift()?.();
  await end;
}

test("letters that are still being written: the result waits for them", async () => {
  page.keepResult(page.runOf(detail), letters("Готово"));
  await asks("letters: Готово");
  const given = page.giveResult(detail, outcome);
  for (let i = 0; i < 20; i++) await turn();
  assert.deepEqual(asked, ["letters: Готово"], "the result is not given over a writing that goes on");
  await writes(given);
  assert.deepEqual([asked, disk], [["letters: Готово", "result"], { result: "Готово е", unsaved: null }]);
});

test("the last letters, not yet written: they go before the result, and nothing comes after it", async () => {
  page.keepResult(page.runOf(detail), letters("Готово"));
  await asks("letters: Готово");
  waiting.shift()();
  page.keepResult(page.runOf(detail), letters("Готово е"));
  await writes(page.giveResult(detail, outcome));
  // What the page still had to write would come within a quarter of a second.
  const { WAIT } = await vite.ssrLoadModule("/keeper.ts");
  await new Promise((r) => setTimeout(r, 2 * WAIT)); // fixed: longer than the page keeps letters back
  waiting.forEach((write) => write());
  assert.deepEqual([asked, disk], [["letters: Готово", "letters: Готово е", "result"], { result: "Готово е", unsaved: null }]);
});

test("nothing was typed: the result is given at once", async () => {
  await page.giveResult(detail, outcome);
  assert.deepEqual([asked, disk], [["result"], { result: "Готово е", unsaved: null }]);
});
