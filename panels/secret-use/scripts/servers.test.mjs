// The page of the MCP servers in both languages, drawn without a window, and what it says of the reasons of the
// library. No server here is a real one.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, inLanguage, openPages } from "../../overview/scripts/pages.mjs";
import { faultsOf } from "../../../words/faults.mjs";
import { clientWords, emptyDraft, fitting, isImage, projectWords, S, standing, troubleWords } from "../src/serverWords.ts";

const read = (file) => readFileSync(join(import.meta.dirname, "..", file), "utf8");
const names = ["servers", "serverShort", "lookAtServer", "keepServer", "removeServer", "runningServers", "stopServer"];
const files = { "": { "./serverBridge": names.map((name) => `export const ${name} = async () => null;`).join("\n") } };
const said = (name, type, first = "") => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first || "undefined"})`];
const starts = {
  "ServersPage.svelte": [said("page", ".raw<Servers>"), said("trouble", "", "false"), said("problem", "", '""'), said("leaving", ".raw<Server>"), said("open", ".raw<{ number: number | null; draft: ServerDraft; look?: ServerLook; again?: boolean }>"), said("running", ".raw<RunningServer[]>", "[]")],
};
let pages;
before(async () => (pages = await openPages(join(import.meta.dirname, ".."), { files, starts })));
after(() => pages?.close());

const shop = { number: 1, folder: "C:\\Shop" };
const paper = { number: 2, folder: "C:\\Paper" };
const projects = [{ ...shop, name: "Shop" }, { ...paper, name: "Paper" }];
const keys = [
  { number: 1, name: "K1", eachTime: false, all: true, projects: [] },
  { number: 2, name: "K2", eachTime: true, all: false, projects: [shop] },
];
const draft = (more = {}) => ({ ...emptyDraft(), name: "Stock", short: "stock", line: "node a.mjs", projects: [shop], ...more });
const key = (secret, more = {}) => ({ secret, into: "SHOP_KEY", bearer: false, ...more });
const address = { address: true, line: "https://n8n.example.com/mcp-server/http", key: key(2, { into: "Authorization", bearer: true }) };
const row = (number, more = {}, server = {}) => ({ number, server: draft(server), keyName: null, seen: "yes", trouble: null, ...more });
const given = (more = {}) => ({ servers: [], damaged: 0, projects, keys, ...more });
const plain = (text) => [{ text, mixed: false }];
const look = (more = {}) => ({ line: [plain("C:\\node.exe"), [{ text: "a", mixed: false }, { text: "b", mixed: true }]], fetches: null, code: false, installs: false, inAProject: false, listens: null, service: null, watched: ["a.mjs"], notWatched: [], print: "p", ...more });
const page = (name, more = {}) => [`servers ${name}`, "ServersPage.svelte", { back: { words: "x", go() {} } }, more];
const run = (number, server) => ({ number, server, name: "Stock", session: "4", sessionName: `S${number}`, since: 0 });
const all = () => [
  page("loading"),
  page("trouble", { trouble: true }),
  page("empty", { page: given() }),
  page("some", {
    page: given({
      damaged: 2,
      servers: [row(1), row(2, { seen: "changed" }), row(3, { seen: "never" }, { all: true }), row(4, { trouble: { kind: "noKey" } }, { key: key(9) }), row(5, { keyName: "K2" }, { ...address, codex: true, projects: [paper, { number: 9, folder: "x" }] })],
    }),
  }),
  page("leaving", { page: given({ damaged: 1, servers: [row(1)] }), leaving: row(1), problem: "x", running: [run(7, 1)] }),
  page("running", { page: given({ servers: [row(1)] }), running: [run(7, 1), run(8, 1)] }),
  page("new", { page: given(), open: { number: null, draft: emptyDraft() } }),
  page("no projects, no keys", { page: given({ projects: [], keys: [] }), open: { number: null, draft: emptyDraft() } }),
  page("change with a key", { page: given(), open: { number: 1, draft: draft({ key: key(2) }) }, problem: "x" }),
  page("change of an address", { page: given(), open: { number: 1, draft: draft(address) } }),
  page("look", { page: given(), open: { number: null, draft: draft({ key: key(2) }), look: look({ fetches: "a@1.2.3", code: true, notWatched: ["a.db"] }) } }),
  page("look at an image again", { page: given(), open: { number: 1, draft: draft(), look: look({ fetches: "a/b:1.2.3" }), again: true } }),
  page("look in the project", { page: given(), open: { number: 1, draft: draft({ key: key(1), inProject: true }), look: look() }, running: [run(7, 1), run(8, 1)] }),
  page("look at a script in a project", { page: given(), open: { number: 1, draft: draft({ key: key(1) }), look: look({ inAProject: true, installs: true }) } }),
  page("look at a listener", { page: given(), open: { number: 1, draft: draft({ ...address, line: "http://localhost:5678/mcp" }), look: look({ line: [plain("http://localhost:5678/mcp")], watched: [], listens: "C:\\n\\node.exe" }) } }),
  page("look at a service", { page: given(), open: { number: 1, draft: draft({ ...address, line: "http://localhost:5678/mcp" }), look: look({ watched: [], service: "n8n" }) } }),
  page("look at a listener in a project", { page: given(), open: { number: 1, draft: draft({ ...address, line: "http://localhost:5678/mcp" }), look: look({ watched: [], listens: "C:\\Shop\\own.exe", inAProject: true }) } }),
  page("look at docker", { page: given(), open: { number: null, draft: draft(), look: look({ line: [plain("C:\\d\\docker.exe")] }) } }),
  page("look at an address", { page: given(), open: { number: null, draft: draft(address), look: look({ line: [plain(address.line)], watched: [] }) } }),
];

test("every text stands in both languages", () => assert.deepEqual(faultsOf(S, ["changeTitle"]), []));

test("not one Bulgarian letter is left on the English page", () => bothLanguages(pages, all()));

test("he sees the whole line, what goes where and what is not watched, before „Да“", async () => {
  const drawn = await inLanguage("bg", async () => pages.draw(all().find(([name]) => name === "servers look")));
  const order = ["data-line", "data-mixed", "data-code", "data-fetches", "data-for", "data-key", "data-watched", "data-not-watched", 'data-do="yes"'].map((one) => drawn.indexOf(one));
  assert.ok(order.every((at) => at > 0), String(order));
  assert.deepEqual(order, order.toSorted((a, b) => a - b));
  assert.match(drawn, /<mark[^>]*>b<\/mark>/);
  assert.ok(drawn.includes("K2") && drawn.includes("SHOP_KEY") && drawn.includes("a@1.2.3"));
});

test("one that does not start says it, and offers a look only when that can help", async () => {
  const drawn = await inLanguage("bg", async () => pages.draw(all().find(([name]) => name === "servers some")));
  const rows = drawn.split('data-server="').slice(1);
  assert.deepEqual(rows.map((one) => [/data-state="(\w+)"/.exec(one)[1], one.includes('data-do="look"')]), [["good", false], ["bad", true], ["bad", true], ["bad", false], ["good", false]]);
});

test("a key in the folder of the project needs a second „да“, and there he reads why", async () => {
  const drawn = (name) => inLanguage("bg", async () => pages.draw(all().find(([own]) => own === `servers ${name}`)));
  const there = await drawn("look in the project");
  assert.ok(there.includes('data-folder="project"') && there.includes('name="sure"') && there.includes("data-will-stop"));
  assert.match(there, /<button[^>]*data-do="yes"[^>]*disabled/);
  for (const name of ["look at a script in a project", "look at a listener in a project"]) {
    const files = await drawn(name);
    assert.ok(files.includes("data-in-a-project") && files.includes('name="sure"'), name);
    assert.match(files, /<button[^>]*data-do="yes"[^>]*disabled/);
  }
  assert.ok((await drawn("look at a script in a project")).includes("data-installs"));
  const here = await drawn("look at a listener");
  assert.ok(here.includes("node.exe") && here.includes("data-here") && !here.includes('name="sure"'));
  const usual = await drawn("look");
  assert.ok(usual.includes('data-folder="empty"') && usual.includes("data-readable") && usual.includes("data-from") && !usual.includes('name="sure"'));
  assert.doesNotMatch(usual, /<button[^>]*data-do="yes"[^>]*disabled/);
  assert.ok((await drawn("look at docker")).includes("data-docker") && !usual.includes("data-docker"));
  const site = await drawn("look at an address");
  assert.ok(!site.includes("data-folder") && !site.includes("data-readable"));
});

test("Codex can be chosen, and the page says when it asks and what it cannot", async () => {
  const drawn = (draft) => inLanguage("bg", async () => pages.draw(page("form", { page: given(), open: { number: 1, draft } })));
  assert.doesNotMatch(/<input[^>]*name="codex"[^>]*>/.exec(await drawn(draft()))[0], /disabled/);
  assert.match(await drawn(draft()), /преди всеки инструмент/);
  assert.match(await drawn(draft({ address: true })), /при Codex вход оттук няма/);
});

test("those that run now stand with their session and „Спри“", async () => {
  const drawn = await inLanguage("bg", async () => pages.draw(all().find(([name]) => name === "servers running")));
  const rows = drawn.split('data-runs="').slice(1);
  assert.deepEqual(rows.map((one) => [one.includes("S7") || one.includes("S8"), one.includes('data-do="stop"')]), [[true, true], [true, true]]);
});

test("every reason of the library has its words", () => {
  const variants = (text, of) => [...new RegExp(`pub enum ${of} \\{\\n([\\s\\S]*?)\\n\\}`).exec(text)[1].matchAll(/^ {4}([A-Z]\w+)(\()?/gm)].map(([, name, more]) => [name[0].toLowerCase() + name.slice(1), !!more]);
  const own = variants(read("../../crates/desk-secret-use/src/mcp.rs"), "McpTrouble");
  assert.ok(own.length > 20, String(own.length));
  const words = own.map(([kind, more]) => troubleWords({ kind: "server", more: more ? { kind, more: "щрк" } : { kind } }));
  const rest = variants(read("bridge/src/servers.rs"), "ServerTrouble").filter(([kind]) => kind !== "server");
  assert.ok(rest.length >= 4);
  words.push(...rest.map(([kind]) => troubleWords({ kind })));
  words.forEach((said, n) => assert.ok(said && !said.includes("undefined"), String([...own, ...rest][n])));
  own.forEach(([kind, more], n) => assert.equal(words[n].includes("щрк"), more, kind));
  // Only what is said in the same words on purpose: a key that is gone.
  assert.equal(new Set(words).size, words.length - 1);
  assert.equal(troubleWords("x"), S.trouble.disk);
});

test("a key is offered only when every project may use it", () => {
  const numbers = (of) => fitting(keys, of).map((one) => one.number);
  assert.deepEqual(numbers({ all: false, projects: [shop] }), [1, 2]);
  assert.deepEqual(numbers({ all: false, projects: [shop, paper] }), [1]);
  assert.deepEqual(numbers({ all: false, projects: [{ ...shop, folder: "C:\\Other" }] }), [1]);
  assert.deepEqual(numbers({ all: true, projects: [] }), [1]);
});

test("for whom it is, in words", () => {
  assert.equal(clientWords({ claude: true, codex: true }), "Claude Code, Codex (само в „Разговор“)");
  assert.equal(projectWords({ all: false, projects: [paper, shop] }, projects), "Paper, Shop");
  assert.equal(projectWords({ all: false, projects: [{ number: 1, folder: "C:\\Other" }] }, projects), S.goneProject);
  assert.equal(standing({ seen: "yes", trouble: { kind: "noKey" } }).good, false);
});

test("an image without its sum is told from a package", () => {
  assert.deepEqual(["a/b:1.2.3", "ghcr.io/a/b:v1.2.3", "a@1.2.3", "a==1.2.3", `a/b@sha256:${"0".repeat(64)}`, null].map(isImage), [true, true, false, false, false, false]);
});
