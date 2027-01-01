// The question before the first start in a folder: what stands there is shown as it is written, in both
// languages, drawn without a window.
import assert from "node:assert/strict";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { faultsOf } from "../../../words/faults.mjs";
import { bothLanguages, inLanguage, openPages } from "../../overview/scripts/pages.mjs";
import { W as all } from "../src/words.ts";

const W = all.trust;

let pages;
before(async () => (pages = await openPages(join(import.meta.dirname, ".."), {})));
after(() => pages?.close());

const none = { all: 0, first: [] };
const nothing = { commands: none, servers: none, allowed: none, variables: none, plugins: none, unread: [] };
const much = {
  commands: { all: 2, first: ["py start.py", "<img src=x>"] },
  servers: { all: 9, first: ["files: npx -y made-up", "\u202eweb: https://example.com"] },
  allowed: { all: 1, first: ["Bash(git *)"] },
  variables: { all: 1, first: ["ANTHROPIC_BASE_URL"] },
  plugins: { all: 1, first: ["one@shop"] },
  unread: [".mcp.json"],
};
const card = (name, has, who = "person") => [name, "TrustCard.svelte", { folder: "C:\\Trial\\Shop", has, who, answer() {} }];
const draw = (language, page) => inLanguage(language, () => pages.draw(page));

test("every text is there in both languages, with the same things put in it", () => assert.deepEqual(faultsOf(W), []));

test("the card has no Bulgarian letter in English", () =>
  bothLanguages(pages, [card("not known", null), card("nothing", nothing), card("much", much, "claude"), card("unread", { ...nothing, unread: [".mcp.json"] })]));

test("what starts by itself is named and counted, as text", async () => {
  const page = await draw("bg", card("much", much));
  for (const words of ["Команди, които тръгват сами: 2", "Външни програми и услуги (MCP): 9", "и още 7", "&lt;img src=x>", "⟨U+202E⟩web", "ANTHROPIC_BASE_URL", ".mcp.json е там, но не може да се прочете"])
    assert.ok(page.includes(words), `${words}\n${page}`);
  assert.ok(!page.includes("<img"));
  assert.ok(!page.includes(W.nothing));
});

test("nothing found is said only when every file was read", async () => {
  assert.ok((await draw("bg", card("nothing", nothing))).includes(W.nothing));
  assert.ok(!(await draw("bg", card("unread", { ...nothing, unread: [".mcp.json"] }))).includes(W.nothing));
  assert.ok(!(await draw("bg", card("not known", null))).includes(W.nothing));
});
