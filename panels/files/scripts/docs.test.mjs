// The tabs of the open files and what is told about their files on the disk, without a window. The
// Rust side is a stand-in with the rule of crates/desk-files/src/watch.rs: a look tells what is not
// as in the list that it was given, with no stamp also what is there, and calls a file gone when
// it was missing twice in a row.
import assert from "node:assert/strict";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

let vite, Docs;
const disk = new Map();
let watched = null;
const heard = [];
const commands = {
  read: ({ path }) => {
    const file = disk.get(path);
    if (!file) throw { code: "notFound", detail: null, onDisk: null };
    return { as: "text", text: file.text, bom: false, endings: "lf", version: { size: file.text.length, modified: 1, sha256: file.text, stamp: file.stamp } };
  },
  watch: ({ who, items, changes }) => {
    if (who === "files") watched = { changes, items: items.map((item) => ({ path: item.path, seen: item.stamp, missed: 0 })) };
  },
};
/** One look of the watch, as the Rust side does it every second. */
async function look() {
  const told = [];
  for (const item of watched?.items ?? []) {
    const now = disk.get(item.path)?.stamp ?? "";
    item.missed = now ? 0 : item.missed + 1;
    if (now ? now === item.seen : item.missed !== 2) continue;
    item.seen = now;
    told.push({ path: item.path, stamp: now });
  }
  heard.push(...told);
  if (told.length) watched.changes.onmessage(told);
  await new Promise((r) => setTimeout(r, 20));
}

before(async () => {
  globalThis.window = globalThis;
  let last = 0;
  globalThis.__TAURI_INTERNALS__ = {
    transformCallback: () => ++last,
    unregisterCallback: () => {},
    invoke: async (command, given) => commands[command.replace("plugin:desk-files|", "")]?.(given) ?? null,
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
    cacheDir: "node_modules/.vite-docs",
  });
  ({ Docs } = await vite.ssrLoadModule("/src/docs.svelte.ts"));
  // The editor asks the page for the colours of its look. Not before: CodeMirror looks for a page too.
  globalThis.document = { documentElement: {} };
  globalThis.getComputedStyle = () => ({ getPropertyValue: () => "" });
});
after(() => vite?.close());

const NOTE = "бележки.md";
/** A tab whose file went away while it was looked at, and then nobody looks at it. */
async function gone() {
  disk.clear();
  disk.set(NOTE, { text: "първи ред\n", stamp: "1:10" });
  const docs = new Docs(1);
  await docs.open(NOTE);
  const doc = docs.front;
  assert.equal(doc.as, "text");
  const stop = docs.watch([NOTE]);
  await look();
  assert.equal(doc.news, null, "nothing has happened yet");
  disk.delete(NOTE);
  await look();
  await look();
  assert.equal(doc.news, "gone");
  assert.equal(doc.unsaved, true);
  stop();
  return { docs, doc };
}

test("a file that came back as it was while nobody looked is no longer said to be gone", async () => {
  const { docs, doc } = await gone();
  disk.set(NOTE, { text: "първи ред\n", stamp: "1:10" });
  docs.watch([NOTE]);
  await look();
  assert.deepEqual([doc.news, doc.unsaved, doc.state.doc.toString()], [null, false, "първи ред\n"]);
});

test("one that came back with another text brings that text", async () => {
  const { docs, doc } = await gone();
  disk.set(NOTE, { text: "друг текст\n", stamp: "2:11" });
  docs.watch([NOTE]);
  await look();
  assert.deepEqual([doc.news, doc.unsaved, doc.state.doc.toString()], [null, false, "друг текст\n"]);
});

test("one that is still not there is still said to be gone, and its text stays", async () => {
  const { docs, doc } = await gone();
  docs.watch([NOTE]);
  await look();
  await look();
  assert.deepEqual([doc.news, doc.unsaved, doc.state.doc.toString()], ["gone", true, "първи ред\n"]);
});

test("a file that is there and was read is not read again because somebody looks anew", async () => {
  disk.clear();
  disk.set(NOTE, { text: "първи ред\n", stamp: "1:10" });
  const docs = new Docs(1);
  await docs.open(NOTE);
  docs.watch([NOTE])();
  docs.watch([NOTE]);
  heard.length = 0;
  await look();
  assert.deepEqual(heard, []);
});
