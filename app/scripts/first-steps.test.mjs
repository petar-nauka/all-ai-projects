// „Първи стъпки“ without a window: node --test scripts/first-steps.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { createServer } from "vite";
import { faultsOf } from "../../words/faults.mjs";
import { F } from "../src/lib/firstWords.ts";

const app = join(import.meta.dirname, "..");
let said = "bg";
let vite, render, FirstSteps, first, accounts;
const load = (path) => vite.ssrLoadModule(path);
before(async () => {
  globalThis.deskLanguage = () => said;
  vite = await createServer({
    root: app, configFile: join(app, "vite.config.ts"), logLevel: "error", appType: "custom",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null }, optimizeDeps: { noDiscovery: true },
    // Of its own: the tests of the window run beside each other.
    cacheDir: "node_modules/.vite-first-steps",
  });
  ({ render } = await load("svelte/server"));
  FirstSteps = (await load("/src/lib/FirstSteps.svelte")).default;
  [first, accounts] = [await load("/src/lib/firstSteps.ts"), await load("/src/lib/accounts.ts")];
});
after(async () => {
  delete globalThis.deskLanguage;
  await vite?.close();
});
const both = (what) => ["bg", "en"].map((language) => {
  said = language;
  try {
    return what();
  } finally {
    said = "bg";
  }
});

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(F), []));

test("the page in English has not one Bulgarian letter, with a project and without", () => {
  const nothing = async () => [];
  for (const project of [null, { name: "Shop", folder: "C:\\Trial\\Shop" }]) {
    const draw = () => render(FirstSteps, { props: { project, look: nothing, page: nothing, add: nothing, bring: nothing, begin: nothing, back: { words: "←", go: nothing } } }).body.replace(/<!--.*?-->/gs, "");
    const [bg, en] = both(draw);
    assert.match(bg, /Първи стъпки/);
    assert.match(en, /First steps/);
    assert.doesNotMatch(en, /[Ѐ-ӿ]/);
  }
});

const here = (...found) => ["claude-code", "codex", "git"].map((what) => ({ what, at: found.includes(what) ? `C:\\${what}.exe` : null, later: false, problem: null }));
test("a session can be made with what is here and can be started, never with Git", () => {
  assert.deepEqual(first.clientsHere(null), []);
  assert.deepEqual(first.clientsHere(here("git")), []);
  assert.deepEqual(first.clientsHere(here("codex", "claude-code")), ["claude-code", "codex"]);
  assert.deepEqual(first.clientsHere(here("codex", "claude-code").map((one) => (one.what === "codex" ? { ...one, problem: "?" } : one))), ["claude-code"]);
});

test("a conversation is offered with the Codex that the server was tried with, and with a newer one", () => {
  const rust = readFileSync(join(app, "../crates/desk-codex/src/server.rs"), "utf8");
  const [, list] = /CHECKED_VERSIONS: \[\(u32, u32\); \d+\] = \[(.*?)\];/.exec(rust);
  const checked = [...list.matchAll(/\((\d+), (\d+)\)/g)].map(([, a, b]) => `${a}.${b}`);
  assert.deepEqual(checked, ["0.180"]);
  for (const version of [...checked.map((one) => `${one}.0`), "0.181.0", "0.1800.0", "1.0.0"]) assert.ok(first.canTalk(version), version);
  for (const other of ["0.179.0", "0.18.0", "", "x", null]) assert.ok(!first.canTalk(other), `${other}`);
});

test("a new session begins in a terminal with a Codex that is too old for a conversation", () => {
  const ways = (client) => [null, "0.181.0", "0.179.0"].map((version) => first.wayOfNew(client, version));
  assert.deepEqual(ways("codex"), ["conversation", "conversation", "terminal"]);
  assert.deepEqual(ways("claude-code"), ["terminal", "terminal", "terminal"]);
  assert.deepEqual(ways("opencode"), ["conversation", "conversation", "conversation"], "it has no terminal here");
});

test("only the official pages, each by https", () => {
  assert.deepEqual(first.TOOLS.map(({ page }) => new URL(page)).map(({ protocol, host }) => protocol + host), ["https:code.claude.com", "https:learn.chatgpt.com", "https:git-scm.com"]);
});

const face = (email) => ({ way: "subscription", email, organisation: null, plan: "pro" });
const seen = (code, more = {}) => ({ code, say: code === "logged-out" ? "hold" : "ask", at: 1, now: null, confirmed: null, first: null, payers: [], firstUnknown: false, answered: null, open: false, also: null, ...more });
const told = (one, own) => accounts.words(one, "claude-code", "Claude · Личен", own);

test("the very first login is no stop; after a confirmed one it is", () => {
  assert.equal(told(seen("logged-out")).what, "Още никой не е влязъл в Claude Code с акаунта „Личен“.");
  for (const more of [{ confirmed: face("ana@example.com") }, { first: face("ana@example.com") }])
    assert.equal(told(seen("logged-out", more)).what, "Спряно: в Claude Code никой не е влязъл.");
});

test("„Твоят ли е?“ only right after a login of the user, and only with an address to know it by", () => {
  const [mine, nameless] = [seen("never-confirmed", { now: face("ana@example.com") }), seen("never-confirmed", { now: face(null) })];
  assert.equal(told(mine, true).todo, "Твоят ли е?");
  assert.deepEqual(told(mine, true).faces, [["Claude Code показва", mine.now]]);
  for (const [one, own] of [[mine, false], [mine, undefined], [nameless, true]]) assert.match(told(one, own).todo, /командата \/status/);
  assert.notEqual(told(seen("other", { now: face("b@example.com"), confirmed: face("ana@example.com") }), true).todo, "Твоят ли е?");
});
