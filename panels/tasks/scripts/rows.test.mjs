// What the row of a task says, drawn by the panel itself and with no window: `svelte/server`
// makes its HTML. The rows are made up; nothing answers in the place of the program.
import assert from "node:assert/strict";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

const QUESTION = "Отговори в сесията: разрешение за Bash";
const src = join(import.meta.dirname, "../src");
let vite, render, Panel, state;

before(async () => {
  // The panel asks the program for its tasks as soon as it is made. Here nobody ever answers.
  globalThis.window = { __TAURI_INTERNALS__: { transformCallback: () => 1, invoke: () => new Promise(() => {}) } };
  vite = await createServer({
    root: src,
    // A cache of its own: the tests run beside each other, and one would throw away the cache of another.
    cacheDir: "../node_modules/.vite-rows",
    configFile: false,
    plugins: [svelte({ configFile: false })],
    logLevel: "error",
    appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    optimizeDeps: { noDiscovery: true },
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  Panel = (await vite.ssrLoadModule("/TasksPanel.svelte")).default;
  state = await vite.ssrLoadModule("/tasks.svelte.ts");
});
after(() => vite?.close());

/** The words of the last of these rows, as the user reads them. */
function rowOf(...rows) {
  state.tasks.rows.clear();
  rows.forEach((more, at) => {
    const row = { number: at + 1, project: 1, name: "Каталог", session: 1, aside: false, answered: false, cause: null, failure: null, question: null, why: [], stale: [], since: [], changedAt: 0, revision: 1, ...more };
    state.tasks.rows.set(row.number, row);
  });
  state.tasks.order = [...state.tasks.rows.keys()];
  state.placeOf(1).ready = true;
  const html = render(Panel, { props: { project: 1 } }).body;
  const drawn = new RegExp(`<button[^>]*data-task="${rows.length}"[^]*?</button>`).exec(html)?.[0];
  assert.ok(drawn, "the row is drawn");
  return drawn.replace(/<!--[^]*?-->/g, "").replace(/<[^>]+>/g, " ").replace(/\s+/g, " ");
}

test("a task that waits says its question", () => {
  const words = rowOf({ state: "Waiting", group: "waits", question: QUESTION });
  assert.ok(words.includes("Чака те: въпрос по задачата") && words.includes(QUESTION), words);
});

test("one that was cut while it waited does not ask for an answer that nobody can give", () => {
  const words = rowOf({ state: "Interrupted", group: "failed", cause: "Restart", question: QUESTION });
  assert.ok(words.includes("прекъсната при затварянето, докато чакаше твоя отговор"), words);
  assert.ok(!words.includes(QUESTION), words);
});

test("a task that waits for another says where that one is, as its own row does", () => {
  const waits = { state: "Queued", group: "queued", name: "Проверка", why: [{ Depends: { task: 1, state: "Queued" } }] };
  const words = (group) => rowOf({ state: "Queued", group }, waits);
  assert.ok(words("queued").includes("Зависи от №1 „Каталог“, която още не е готова (в опашката)"), words("queued"));
  assert.ok(words("mayStart").includes("(в опашката)"), words("mayStart"));
  assert.ok(words("handed").includes("Зависи от №1 „Каталог“, която още не е готова (подадена)"), words("handed"));
});

test("a task whose files were changed after the check says how many", () => {
  const changed = (path) => ({ path, how: "Changed", hour: 0 });
  assert.ok(!rowOf({ state: "Done", group: "review" }).includes("проверката"));
  assert.ok(rowOf({ state: "Review", group: "review", stale: [changed("a")] }).includes("1 файл е сменен след проверката"));
  assert.ok(rowOf({ state: "Review", group: "review", stale: [changed("a"), changed("b")] }).includes("2 файла са сменени след проверката"));
});
