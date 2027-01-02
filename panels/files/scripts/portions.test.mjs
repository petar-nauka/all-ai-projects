// Answers that come in portions, when one of them never comes. The Rust side is a stand-in that
// sends as the channel of Tauri does, each portion with its number, and drops the one it is told to.
import assert from "node:assert/strict";
import { join } from "node:path";
import test, { after, before, beforeEach } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

let vite, bridge, Tree, InsideSearch, W;
const callbacks = new Map();
/** What the next call answers: the portions, the number of the one that is dropped, and the end. */
let next;
const turn = () => new Promise((r) => setImmediate(r));

before(async () => {
  globalThis.window = globalThis;
  let last = 0;
  globalThis.__TAURI_INTERNALS__ = {
    transformCallback: (callback) => (callbacks.set(++last, callback), last),
    unregisterCallback: (id) => callbacks.delete(id),
    invoke: async (command, given) => {
      const channel = given.rows ?? given.hits ?? given.found;
      if (!channel) return null;
      const { portions, dropped, end } = next;
      // Never inside the call itself, as in the program.
      await null;
      portions.forEach((message, index) => index !== dropped && callbacks.get(channel.id)({ index, message }));
      return end;
    },
  };
  vite = await createServer({
    root: join(import.meta.dirname, ".."),
    configFile: false,
    plugins: [svelte({ configFile: false })],
    resolve: { dedupe: ["svelte"] },
    logLevel: "error",
    appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the panel run beside each other.
    cacheDir: "node_modules/.vite-portions",
  });
  bridge = await vite.ssrLoadModule("/src/bridge.ts");
  ({ Tree } = await vite.ssrLoadModule("/src/tree.svelte.ts"));
  ({ InsideSearch } = await vite.ssrLoadModule("/src/inside.svelte.ts"));
  ({ W } = await vite.ssrLoadModule("/src/words.ts"));
});
after(() => vite?.close());
beforeEach((t) => t.mock.timers.enable({ apis: ["setInterval"] }));

const file = (n) => ({ path: `${n}.md`, lines: [{ number: 1, column: 1, before: "", hit: "x", after: "" }], more: false });
const inside = (dropped) => ({
  portions: [[file(1)], [file(2)], [file(3)]],
  dropped,
  end: { cancelled: false, given: 3, found: 3, files: 9, tooLarge: 0, notText: 0, unreadable: 0 },
});
const row = (name) => ({ name, kind: "file", size: 1, broken: false });

test("a search inside files ends when a portion is lost, and says so in both languages", async (t) => {
  for (const [language, words] of [["bg", "може да не е пълен"], ["en", "may not be complete"]]) {
    globalThis.deskLanguage = () => language;
    next = inside(1);
    const search = new InsideSearch(1);
    search.text = "x";
    void search.start();
    await turn();
    t.mock.timers.tick((bridge.PATIENCE - 1) * 1000);
    await turn();
    assert.equal(search.running, true, "it waits for some seconds first");
    t.mock.timers.tick(1000);
    await turn();
    assert.equal(search.running, false);
    assert.ok(search.says.includes(words), search.says);
    assert.deepEqual(search.found.map((f) => f.path), ["1.md"], "what came stays");
  }
  delete globalThis.deskLanguage;
});

test("with the first portion lost it does not say that there is no such text", async (t) => {
  next = inside(0);
  const search = new InsideSearch(1);
  search.text = "x";
  void search.start();
  await turn();
  t.mock.timers.tick(bridge.PATIENCE * 1000);
  await turn();
  assert.ok(search.says.startsWith(W.notWhole), search.says);
  assert.ok(!search.says.includes(W.inside.none), search.says);
});

test("a whole answer ends at once and says nothing of this", async () => {
  next = inside();
  const search = new InsideSearch(1);
  search.text = "x";
  await search.start();
  assert.equal(search.running, false);
  assert.equal(search.found.length, 3);
  assert.ok(!search.says.includes(W.notWhole), search.says);
});

test("every portion that comes late gives the rest its time again", async (t) => {
  next = { portions: [], end: { cancelled: false, found: 2, unreadable: 0 } };
  const mine = bridge.search(1, "x", () => {});
  const id = Math.max(...callbacks.keys());
  let end;
  void mine.ended.then((e) => (end = e));
  for (const index of [0, 1]) {
    await turn();
    t.mock.timers.tick((bridge.PATIENCE - 1) * 1000);
    await turn();
    assert.equal(end, undefined);
    callbacks.get(id)({ index, message: [{ path: `${index}`, kind: "file" }] });
  }
  await turn();
  assert.equal(end.whole, true);
});

test("the search by name tells that its list is not whole", async (t) => {
  next = { portions: [[{ path: "a", kind: "file" }], [{ path: "b", kind: "file" }]], dropped: 1, end: { cancelled: false, found: 2, unreadable: 0 } };
  let end;
  void bridge.search(1, "x", () => {}).ended.then((e) => (end = e));
  await turn();
  t.mock.timers.tick(bridge.PATIENCE * 1000);
  await turn();
  assert.equal(end.whole, false);
});

test("a folder shows the rows that came, with the words above them, and reads well again", async (t) => {
  next = { portions: [[row("a.md")], [row("b.md")]], dropped: 1, end: { count: 2, stamp: "s" } };
  const tree = new Tree(1);
  void tree.openFolder("");
  await turn();
  t.mock.timers.tick(bridge.PATIENCE * 1000);
  await turn();
  const shown = () => tree.lines.map((l) => l.note ?? l.row.name);
  assert.deepEqual(shown(), [W.tree.notWhole, "a.md"]);
  next = { ...next, dropped: undefined };
  await tree.refresh();
  assert.deepEqual(shown(), ["a.md", "b.md"]);
});
