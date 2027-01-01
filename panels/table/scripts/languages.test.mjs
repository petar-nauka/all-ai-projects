// The two languages of the panel: nothing missing, and the true pages in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";
import { faultsOf } from "../../../words/faults.mjs";
import { O } from "../src/opinionWords.ts";
import { W } from "../src/words.ts";

const src = join(import.meta.dirname, "../src");
const CYRILLIC = /[Ѐ-ӿ]/;
let vite, render, said;
const load = async (name) => { const page = await vite.ssrLoadModule(`/${name}`); return page.default ?? page; };
/** The page as it is drawn in a language, without its notes. */
function draw(page, props, language) {
  said = language;
  try {
    return render(page, { props }).body.replace(/<!--[^]*?-->/g, "");
  } finally {
    said = "bg";
  }
}
/** It says something in Bulgarian, and has not one Bulgarian letter in English. */
function inBoth(what, page, props) {
  assert.match(draw(page, props, "bg"), CYRILLIC, `${what} says something`);
  const english = draw(page, props, "en");
  assert.doesNotMatch(english, CYRILLIC, what);
  return english;
}

before(async () => {
  globalThis.deskLanguage = () => said;
  said = "bg";
  // Nobody answers in the place of the program.
  globalThis.window = { __TAURI_INTERNALS__: { transformCallback: () => 1, invoke: () => new Promise(() => {}) } };
  vite = await createServer({
    // A cache of its own: the tests run beside each other, and one would throw away the cache of another.
    cacheDir: "../node_modules/.vite-languages",
    root: src, configFile: false, plugins: [svelte({ configFile: false })], resolve: { dedupe: ["svelte"] },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
  });
  ({ render } = await vite.ssrLoadModule("svelte/server"));
});
after(async () => {
  await vite?.close();
  delete globalThis.deskLanguage;
});

const WORDS = ["words.ts", "opinionWords.ts"];
test("no text stands outside the files with the words", () => {
  for (const file of readdirSync(src).filter((name) => /\.(svelte|ts)$/.test(name) && !WORDS.includes(name))) {
    const code = readFileSync(join(src, file), "utf8").replace(/<!--[^]*?-->|\/\*[^]*?\*\/|(?<!:)\/\/.*$/gm, "");
    assert.doesNotMatch(code, CYRILLIC, file);
  }
});

test("every text is there in both languages, with the same things put in it", () => {
  assert.deepEqual(faultsOf(W), []);
  assert.deepEqual(faultsOf(O), []);
});

const SESSIONS = [
  { number: 1, project: 1, name: "Search", program: "Claude Code", account: "Work", maker: "Anthropic", writes: true },
  { number: 2, project: 1, name: null, program: "Codex", account: "Work", maker: null, writes: false },
];
const about = { sessions: SESSIONS, tables: [], allowed: true, owner: "Owner", long: 100 };
const seats = SESSIONS.map((one) => ({ ...one, name: one.name ?? "Codex", session: one.number, turns: one.number }));
const part = (kind, more = {}) => ({ kind, heading: "Heading", number: null, seat: null, text: "Text", line: 3, added: [], strayed: false, ...more });
const view = (more = {}) => ({
  file: "table.md", title: "Search", version: "1", size: 12345, closed: false, seats, top: part("top"),
  sections: [part("question"), part("rules"), part("seats"), part("turn", { number: 1, seat: 0, added: [[0, 1]], strayed: true }), part("owner")],
  turns: 1, turn: null, strayed: [], barred: false, ...more,
});
const turn = (more = {}) => ({ number: 2, seat: 0, since: Date.now(), handed: true, begun: false, ended: false, ...more });
const stands = (now) => ({ handOver: async () => {}, go: () => {}, talks: () => true, stands: () => now });

test("a table in English, however it stands", async () => {
  const page = await load("TableView.svelte");
  const strayed = [{ section: null, line: 1, added: 1, gone: 1, heading: false }, { section: 0, line: 4, added: 2, gone: 1, heading: false }, { section: 0, line: 9, added: 1, gone: 0, heading: true }];
  for (const [what, more, now = "free"] of [
    ["no turn", {}],
    ["closed", { closed: true }],
    ["barred by its makers", { barred: true }],
    ["changed from outside", { strayed }],
    ["a turn that was not handed over", { turn: turn({ handed: false }) }],
    ["a turn that waits", { turn: turn() }, "waits"],
    ["a turn of one that cannot write", { turn: turn({ seat: 1 }) }, "works"],
    ["a turn that is being written", { turn: turn({ begun: true }) }, "works"],
    ["a turn that has ended", { turn: turn({ begun: true, ended: true }), strayed }],
    ["a seat without its session", { seats: [{ ...seats[0], session: null }, seats[1]] }, "off"],
  ])
    inBoth(what, page, { project: 1, view: view(more), about, host: stands(now) });
});

test("the questions and the new table in English", async () => {
  const nothing = () => {};
  const { placeOf } = await vite.ssrLoadModule("/tables.svelte.ts");
  const fresh = await load("NewTable.svelte");
  inBoth("a new table", fresh, { project: 1, about, host: stands("free") });
  inBoth("a new table with too few sessions", fresh, { project: 1, about: { ...about, sessions: [] }, host: stands("free") });
  Object.assign(placeOf(1), { chosen: [1, 2] });
  inBoth("a new table of two makers", fresh, { project: 1, about: { ...about, allowed: false }, host: stands("free") });
  inBoth("two makers", await load("Makers.svelte"), { project: 1, makers: ["Anthropic", "OpenAI"], close: nothing });
  const compares = inBoth("two makers and a comparison", await load("Makers.svelte"), { project: 1, makers: ["Anthropic", "OpenAI"], compares: true, close: nothing });
  assert.doesNotMatch(compares, /seat|table come/, "there is no table then");
  const give = await load("Give.svelte");
  for (const now of ["free", "works", "waits", "off"]) for (const seat of [0, 1]) inBoth(`a turn while it ${now}`, give, { project: 1, view: view(), seat, host: stands(now), close: nothing });
  assert.ok(draw(give, { project: 1, view: view(), seat: 0, host: stands("free"), close: nothing }, "en").includes("Turn 2 · Search"));
});

const asked = (more = {}) => ({ name: "Search", program: "Claude Code", account: "Work", maker: "Anthropic", session: 1, state: "answered", turn: null, why: null, ...more });
const opinion = (more = {}) => ({ letter: "A", text: "Take it.", covered: 0, recommends: "Take it", risk: "Slow", cut: false, who: null, ...more });
const opinions = (more = {}) => ({
  id: 7, project: 1, question: "Which one?", since: 1, asked: [asked(), asked({ name: "Codex", program: "Codex", maker: "OpenAI", session: 2 })],
  opinions: [opinion(), opinion({ letter: "B" })], named: false, uncovered: [], comparison: null, decided: false, chosen: null, file: null, ...more,
});
const place = (view, way = { no: null, himself: false, pays: false }) => ({
  view: () => view, now: () => {}, why: () => undefined, begin: async () => 7, look: async () => {}, compare: async () => {}, stop: () => {}, models: async () => ["mimo-v2.6-flash"], price: async () => ({ most: "$0.02" }), way: () => way,
});

test("independent opinions in English, however they stand", async () => {
  const page = await load("OpinionsView.svelte");
  const by = asked({ name: "Search" });
  const quotes = [{ of: 0, words: "Take it", found: true }, { of: 1, words: "Leave it", found: false }, { of: null, words: "None", found: false }];
  const parts = [[{ about: [0, 1], text: "Both take it", quotes }], [], [], []];
  const given = (view) => ({ view, about, host: stands("waits"), opinions: place(view), gone: () => {} });
  for (const [what, more] of [
    ["none has answered", { opinions: null, asked: ["waits", "goes", "asked", "answered"].map((state) => asked({ state })) }],
    ["each way of having no answer", { asked: ["notSent", "notAsked", "limit", "stopped", "fault", "lost", "left"].map((why) => asked({ state: "ended", why })), opinions: [] }],
    ["names in the question", { uncovered: ["Codex"] }],
    ["one without the two lines, cut and covered", { opinions: [opinion({ recommends: null, risk: null, cut: true, covered: 2 }), opinion({ risk: null, covered: 1 })] }],
    ["with the names", { named: true, opinions: [opinion({ who: 0 }), opinion({ letter: "B", who: 1 })] }],
    ["one is chosen and it is written", { decided: true, chosen: 1, named: true, file: "docs/a.md" }],
    ["neither is chosen", { decided: true }],
    ["a comparison is awaited", { comparison: { by: asked({ state: "asked" }), text: null, cut: false, parts: null } }],
    ["a comparison did not come", { comparison: { by: asked({ state: "ended", why: "limit" }), text: null, cut: false, parts: null } }],
    ["a comparison in its parts", { comparison: { by, text: "Text", cut: true, parts } }],
    ["a comparison without them", { comparison: { by, text: "Text", cut: false, parts: null } }],
  ])
    // Two pieces of one line do not stick to each other.
    assert.doesNotMatch(inBoth(what, page, given(opinions(more))).replace(/<[^>]*>/g, ""), /\p{L}·|:\p{L}/u, what);
  // A model that compares its own answer too is known by its name, and a session by its number.
  const model = (name) => asked({ session: null, name, program: "Ollama" });
  const comparedBy = (by) => draw(page, given(opinions({ asked: [asked({ name: "Renamed" }), model("glm-5.3")], comparison: { by, text: "Text", cut: false, parts: null } })), "en").includes("It answered the question too.");
  assert.deepEqual([asked(), model("glm-5.3"), model("gpt-oss:20b"), asked({ session: 3 })].map(comparedBy), [true, true, false, false]);
  // Why one gave no answer stays readable at the end, by its own seat.
  const silent = { ...given(opinions({ asked: [asked(), asked({ state: "ended", why: "limit" })] })), opinions: { ...place(null), why: (_, seat) => `reason ${seat}` } };
  assert.match(draw(page, silent, "en"), /limit reached\..*reason 1/s);
  // While one is awaited, nothing of the others is on the page, nor how many have words.
  const waiting = opinions({ opinions: null, asked: [asked(), asked({ state: "asked" })] });
  assert.doesNotMatch(draw(page, given(waiting), "en"), /data-opinion=/);
  // A quotation that is not in the answer is marked, and one of a letter that nobody has too.
  assert.equal(draw(page, given(opinions({ comparison: { by, text: "Text", cut: false, parts } })), "en").split('data-is="not-found"').length - 1, 2);

  const form = await load("OpinionsForm.svelte");
  const compare = await load("CompareDialog.svelte");
  for (const way of [{ no: null, himself: false, pays: true }, { no: null, himself: true, pays: false }, { no: "It works now.", himself: false, pays: false }]) {
    inBoth("a new question", form, { project: 1, about, host: stands("free"), opinions: place(null, way) });
    inBoth("who compares", compare, { view: opinions(), about, opinions: place(null, way), makers: () => {}, close: () => {} });
  }
  inBoth("a new question without sessions", form, { project: 1, about: { ...about, sessions: [] }, host: stands("free"), opinions: place(null) });
});

test("a number is written as in its language", async () => {
  const { sizeWords } = await vite.ssrLoadModule("/words.ts");
  said = "en";
  assert.match(sizeWords(12345), /^12,345 characters, about 7 pages\./);
  said = "bg";
});
