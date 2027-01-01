// What only the window knows comes as values that may be missing: the colour of a project, its
// letter, how many sessions it has. The true pages, drawn without a window.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

let vite, render, List, Rows;
before(async () => {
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
    cacheDir: "node_modules/.vite-looks",
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
  List = (await vite.ssrLoadModule("/src/ProjectsPanel.svelte")).default;
  Rows = (await vite.ssrLoadModule(join(import.meta.dirname, "../../overview/src/SessionRows.svelte"))).default;
});
after(() => vite?.close());

const project = (id, more = {}) => ({ id, name: `Проект ${id}`, folder: `C:\\Проба\\${id}`, group: null, favourite: null, lastFront: null, open: false, front: false, ...more });
const list = (projects) => render(List, { props: { projects } }).body;
/** The first element with this in its opening tag, up to the end of what follows it on its row. */
const rowOf = (html, id) => html.match(new RegExp(`<div class="row[^"]*"[^>]*data-project="${id}"[^>]*>.*?</div>`, "s"))?.[0];

test("a project with nothing more has no chip, no count and no colour", () => {
  const row = rowOf(list([project(1)]), 1);
  assert.ok(row);
  assert.doesNotMatch(row, /data-project-colour|data-letter|data-sessions/);
});

test("the colour, the letter and the count of sessions stand on the row of their project", () => {
  const html = list([project(1, { colour: 3, letter: "М", sessions: 4 }), project(2, { colour: 10, letter: "Б", sessions: 0 })]);
  const [one, two] = [rowOf(html, 1), rowOf(html, 2)];
  assert.match(one, /data-project-colour="3"/);
  assert.match(one, /<span class="chip[^"]*" data-letter="М" aria-hidden="true"><\/span>/);
  assert.match(one, /<span class="sessions[^"]*" data-sessions="4" aria-hidden="true">4<\/span>/);
  assert.match(two, /data-project-colour="10"/);
  assert.doesNotMatch(two, /data-sessions/, "none is not said, as with the numbers");
});

test("a part knows how many projects it has, and its words stay as they were", () => {
  const html = list([project(1), project(2), project(3, { favourite: 1 })]);
  assert.deepEqual([...html.matchAll(/<div class="title[^"]*"[^>]*data-many="(\d+)"[^>]*>(.*?)<\/div>/gs)].map(([, many, words]) => [words.trim(), many]), [["Любими", "1"], ["Проекти", "3"]]);
});

const row = (session, group, more = {}) => ({
  key: `s${session}`, group, where: { project: session % 2 ? 1 : 2, session, task: null }, projectName: "Магазин", sessionName: "цени", accountName: "Codex, служебен",
  taskName: null, question: null, words: "Чака те: разрешение", short: "Разрешение", since: null, kept: false, ...more,
});
const cards = (rows, more = {}) => {
  const html = render(Rows, { props: { rows, markOf: () => undefined, open: true, setOpen() {}, go() {}, ...more } }).body;
  return Object.fromEntries([...html.matchAll(/<button data-line="(\d+)".*?<\/button>/gs)].map(([card, session]) => [session, card]));
};

test("a card says by a word of its own how its session stands, and one from an earlier start does not", () => {
  const all = cards([row(1, "waits"), row(2, "failed"), row(3, "review"), row(4, "works"), row(5, "waits", { kept: true })]);
  const kinds = Object.fromEntries(Object.entries(all).map(([session, card]) => [session, card.match(/data-kind="([^"]*)"/)?.[1] ?? null]));
  assert.deepEqual(kinds, { 1: "waits", 2: "failed", 3: "over", 4: "works", 5: null });
});

test("the chip of a card comes from the window, and without it there is none", () => {
  const rows = [row(1, "waits"), row(2, "waits")];
  assert.doesNotMatch(Object.values(cards(rows)).join(""), /data-letter|data-project-colour/);
  const all = cards(rows, { chipOf: (one) => ({ colour: one + 4, letter: one === 1 ? "М" : "О" }) });
  assert.match(all[1], /data-project-colour="5"/);
  assert.match(all[1], /data-letter="М"/);
  assert.match(all[2], /data-project-colour="6"/);
  assert.match(all[2], /data-letter="О"/);
});

test("the stand-in of the trial window draws the numbers as the overview panel does", () => {
  const read = (file) => readFileSync(join(import.meta.dirname, "../..", file), "utf8").replace(/\r\n/g, "\n");
  const style = (file) => read(file).match(/<style>(.*?)<\/style>/s)[1].replace(/\/\*.*?\*\//gs, "").replace(/\s+/g, " ").trim();
  assert.equal(style("projects/trial/src/Numbers.svelte"), style("overview/src/ProjectNumbers.svelte"));
});
