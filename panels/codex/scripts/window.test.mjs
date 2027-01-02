// What the window and the person get from the panel stays what it was: the name of the plugin, its
// commands, what `src/index.ts` gives, what `CodexPanel` takes, and every sentence on the page. The
// sentences are in `sentences.txt`, first written from the panel before its common part went to
// `../talk`. A new one needs nothing here. One that is changed on purpose is written with
// `node scripts/window.test.mjs --write`, and the difference is read in Git.
import assert from "node:assert/strict";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const panel = join(import.meta.dirname, "..");
const read = (...path) => readFileSync(join(panel, ...path), "utf8").replaceAll("\r\n", "\n");
const list = join(import.meta.dirname, "sentences.txt");

const COMMANDS = [
  "account_seen", "add", "approves", "choose", "close", "compact", "decide", "end", "find_files", "find_said", "forget", "keep", "leave", "let_in",
  "models", "more_said", "name_file", "open", "open_link", "open_past", "outcome", "past", "past_over", "project_picture", "queue", "read_said", "reply",
  "review", "reviewable", "said_over", "say", "skills", "standing", "start", "stop", "take_dropped", "trust", "typed", "unqueue", "watch", "watch_drops",
];
const all = (text, what) => [...text.matchAll(what)].map((found) => found[1]);
const between = (text, from, to) => text.slice(text.indexOf(from) + from.length, text.indexOf(to, text.indexOf(from) + from.length));

/** The pieces of the sentences in these folders. A name of the program parts them, written or as
 * `who`, and so does whatever is worked out. */
export function sentences(...folders) {
  const pieces = folders.flatMap((folder) =>
    readdirSync(folder)
      .filter((name) => /\.(svelte|ts)$/.test(name))
      .flatMap((name) =>
        readFileSync(join(folder, name), "utf8")
          .replaceAll("\r\n", "\n")
          .replace(/<style>[\s\S]*<\/style>|<!--[\s\S]*?-->|\/\*[\s\S]*?\*\/|(?<![:"'\w])\/\/.*$/gm, "")
          .split(/["'`<>{}$|]|\bCodex\b/),
      ),
  );
  return pieces.map((one) => one.replace(/\s+/g, " ").trim()).filter((one) => /[а-я]/i.test(one)).sort();
}
const now = () => sentences(join(panel, "src"), join(panel, "../talk/src"));

if (process.argv.includes("--write")) writeFileSync(list, `${now().join("\n")}\n`);
else {
  test("the plugin and its commands have their names, and the page asks for no other", () => {
    const rust = read("bridge/src/lib.rs");
    assert.match(rust, /Builder::new\("desk-conversation"\)/);
    assert.deepEqual(all(between(rust, "generate_handler![", "]"), /(\w+)/g).sort(), COMMANDS);
    assert.deepEqual(all(between(read("bridge/build.rs"), "&[", "]"), /"(\w+)"/g).sort(), COMMANDS);
    assert.deepEqual(all(between(read("bridge/permissions/default.toml"), "permissions = [", "]"), /"allow-([\w-]+)"/g).map((name) => name.replaceAll("-", "_")).sort(), COMMANDS);
    const page = read("src/bridge.ts");
    assert.match(page, /invoke<T>\(`plugin:desk-conversation\|\$\{command\}`/);
    assert.deepEqual([...new Set(all(page, /\bask(?:<.*>)?\("(\w+)"/g))].sort(), COMMANDS);
  });

  test("the window finds what it takes", () => {
    const given = all(read("src/index.ts"), /export (?:type )?\{([^}]*)\}/g).flatMap((names) => names.split(",").map((one) => one.trim().replace(/^type /, "").replace(/^.* as /, "")));
    assert.deepEqual(given.sort(), [
      "CodexPanel", "Mark", "OpenFile", "Said", "SignName", "Signs", "Standing", "addPicture", "closeConversation", "conversationAt",
      "conversations", "forgetConversation", "keepConversations", "nameFile", "putInto", "watchConversations",
    ]);
    const { name, exports } = JSON.parse(read("package.json"));
    assert.deepEqual([name, exports], ["desk-codex-panel", { ".": "./src/index.ts" }]);
    assert.deepEqual(all(between(read("src/CodexPanel.svelte"), "type Given = {", "};"), /(\w+\??):/g), ["program", "place", "account?", "head?", "openFile?", "waits?", "reads?", "keep?", "sign?", "endsToo?", "inTerminal?"]);
  });

  test("every sentence is on the page as it was", () => {
    const here = now();
    const before = readFileSync(list, "utf8").trim().split(/\r?\n/);
    assert.ok(before.length > 100);
    // One that stands in two places is there twice.
    const gone = before.filter((one) => {
      const at = here.indexOf(one);
      if (at >= 0) here.splice(at, 1);
      return at < 0;
    });
    assert.deepEqual(gone, []);
  });
}
