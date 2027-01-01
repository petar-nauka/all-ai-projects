// The two languages of the page: nothing missing, and the true page in each, drawn without a window.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";
import { faultsOf } from "../../../words/faults.mjs";
import { COMMANDS } from "../src/commands.ts";
import { keysOf, refusal } from "../src/keys.ts";
import { C, missingWords, newsWords, R, takenWords, W } from "../src/words.ts";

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

test("no text stands outside words.ts", () => {
  for (const file of readdirSync(src).filter((name) => /\.(svelte|ts)$/.test(name) && name !== "words.ts")) {
    const code = readFileSync(join(src, file), "utf8").replace(/<!--[^]*?-->|\/\*[^]*?\*\/|(?<!:)\/\/.*$/gm, "");
    assert.doesNotMatch(code, CYRILLIC, file);
  }
});

test("every text is there in both languages, with the same things put in it", () => {
  // Only a pair of quotes round a name.
  assert.deepEqual(faultsOf(W, ["quoted"]), []);
  assert.deepEqual([...faultsOf(C), ...faultsOf(R)], []);
});

test("every command has its own name in each language", () => {
  for (said of ["bg", "en"]) {
    const names = COMMANDS.map((one) => one.words);
    assert.ok(names.every(Boolean), "none without a name");
    assert.equal(new Set(names).size, names.length);
    assert.equal(COMMANDS.some((one) => CYRILLIC.test(`${one.words} ${one.group} ${typeof one.where === "string" ? "" : one.where.words}`)), said === "bg");
  }
  said = "bg";
});

test("the page in English, with everything that it can say", async () => {
  const page = await load("KeysPage.svelte");
  const keep = () => {};
  const kept = { "window.quick": null, "files.open": "Ctrl+KeyS", "sessions.new": "Ctrl+KeyC", "sessions.menu": "IntlBackslash", "tree.rename": "Ctrl+Alt+ContextMenu" };
  const english = inBoth("the first keys", page, { keys: keysOf(COMMANDS, {}), keep });
  assert.ok(english.includes("New session") && english.includes("only in the tree"));
  inBoth("changed keys", page, { keys: keysOf(COMMANDS, kept), keep, back: { words: "Back", go: keep } });
  inBoth("a record that cannot be read", page, { keys: keysOf(COMMANDS, {}), keep, broken: { why: "It is cut.", aside: keep } });
});

test("why a key is refused, whose it is, and what a change did, in English", () => {
  const keys = keysOf(COMMANDS, {});
  const why = keysOf(COMMANDS, { "sessions.new": "Ctrl+KeyC" });
  said = "en";
  try {
    const refused = ["Alt+F4", "Ctrl+KeyC", "Ctrl+Shift+KeyV", "KeyA", "Win+KeyA", "PrintScreen", "Ctrl+ArrowLeft", "Alt+Numpad1", "Alt+KeyA", "Ctrl+KeyW", "Ctrl+Alt+KeyA", "nothing"].map((key) => refusal(key, "everywhere"));
    refused.push(refusal("F3", "outside-terminal"));
    assert.ok(refused.every(Boolean));
    const told = [...refused, takenWords(keys, "Ctrl+S", ["files.save", "files.open"], "files.send"), newsWords(keys, keysOf(COMMANDS, keys.give("files.open", "Ctrl+KeyS")), "files.open"), missingWords(why, "sessions.new", String)];
    for (const one of told) assert.doesNotMatch(one, CYRILLIC);
    // What was found in the other language before is told in the one of now.
    assert.equal(told.at(-1), "The key chosen earlier is no longer used. Ctrl+C cannot be used: everywhere it copies, and in the terminal it stops the program.");
    assert.deepEqual(keys.search("session number").length, 9);
    assert.equal(keys.title("sessions.new"), "New session (Ctrl+Shift+N)");
  } finally {
    said = "bg";
  }
  assert.equal(keys.title("sessions.new"), "Нова сесия (Ctrl+Shift+N)");
});
