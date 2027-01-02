// What the window gets from the panel is what the README says: the name of the plugin, its commands,
// what `src/index.ts` gives and what `ClaudePanel` takes. And two rules that can be read in the
// source: one place answers a request, and nothing of a message is printed.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const panel = join(import.meta.dirname, "..");
const read = (...path) => readFileSync(join(panel, ...path), "utf8").replaceAll("\r\n", "\n");
const all = (text, what) => [...text.matchAll(what)].map((found) => found[1]);
const between = (text, from, to) => text.slice(text.indexOf(from) + from.length, text.indexOf(to, text.indexOf(from) + from.length));
const COMMANDS = [
  "add", "approves", "cannot", "choose", "close", "decide", "end", "find_files", "forget", "hand_over", "keep", "leave", "name_file", "open",
  "open_link", "outcome", "project_picture", "queue", "reply", "say", "standing", "start", "stop", "take_back", "take_dropped", "trust",
  "typed", "unqueue", "watch", "watch_drops",
];

test("the plugin and its commands have their names, and the page asks for no other", () => {
  const rust = read("bridge/src/lib.rs");
  assert.match(rust, /Builder::new\("desk-claude-talk"\)/);
  assert.deepEqual(all(between(rust, "generate_handler![", "]"), /(\w+)/g).sort(), COMMANDS);
  assert.deepEqual(all(between(read("bridge/build.rs"), "&[", "]"), /"(\w+)"/g).sort(), COMMANDS);
  assert.deepEqual(all(between(read("bridge/permissions/default.toml"), "permissions = [", "]"), /"allow-([\w-]+)"/g).map((name) => name.replaceAll("-", "_")).sort(), COMMANDS);
  const page = read("src/bridge.ts");
  assert.match(page, /invoke<T>\(`plugin:desk-claude-talk\|\$\{command\}`/);
  assert.deepEqual([...new Set(all(page, /\bask(?:<.*>)?\("(\w+)"/g))].sort(), COMMANDS);
});

test("the window finds what it takes", () => {
  const given = all(read("src/index.ts"), /export (?:type )?\{([^}]*)\}/g).flatMap((names) => names.split(",").map((one) => one.trim().replace(/^type /, "").replace(/^.* as /, "")));
  assert.deepEqual(given.sort(), [
    "ClaudePanel", "Mark", "Said", "SignName", "Signs", "Standing", "addPicture", "closeConversation", "conversationAt",
    "conversations", "forgetConversation", "handOver", "keepConversations", "nameFile", "putInto", "takeBack", "watchConversations",
  ]);
  assert.deepEqual(all(between(read("src/ClaudePanel.svelte"), "type Given = {", "};"), /(\w+\??):/g), ["program", "place", "head?", "waits?", "reads?", "paid?", "stopped?", "keep?", "sign?", "endsToo?", "first?", "login?", "warnsOf?", "path"]);
});

/** The source of the bridge without its tests and its remarks. */
const code = readdirSync(join(panel, "bridge/src"))
  .map((name) => read("bridge/src", name).split("#[cfg(test)]")[0].replace(/^\s*\/\/.*$/gm, ""))
  .join("\n");

test("the bridge can ask for two modes of Claude Code and for no other, and only a press changes them", () => {
  const library = read("../../crates/desk-claude/src/program.rs");
  assert.deepEqual(all(between(library, "fn name(self) -> &'static str {", "\n    }"), /"(\w+)"/g), ["manual", "auto"]);
  assert.equal(library.match(/"--permission-mode"/g)?.length, 1);
  assert.doesNotMatch(library, /"(?:bypassPermissions|dontAsk|acceptEdits|plan|--dangerously[\w-]*|--allow-dangerously[\w-]*)"/);
  // The start confirms what is chosen, a press asks for a change, and the end of a turn takes a press that was
  // kept: that one can only name the person.
  assert.deepEqual(all(code, /\.set_mode\((.*?\(\))\)/g).sort(), ["Who::Person.mode()", "who.mode()", "who.mode()"]);
  const pressed = readdirSync(join(panel, "src")).filter((name) => /\.approves\(/.test(read("src", name)));
  assert.deepEqual(pressed.sort(), ["ClaudePanel.svelte", "Menus.svelte", "talk.svelte.ts"]);
  assert.doesNotMatch(read("src/index.ts"), /approves/);
});

test("one line of the bridge answers a request", () => {
  assert.equal(code.match(/\.answer\(/g)?.length, 1);
});

test("one line of the bridge starts Claude Code, and one takes what is on the queue", () => {
  assert.equal(code.match(/Claude::start/g)?.length, 1);
  assert.equal(code.match(/queue\.over\(/g)?.length, 1);
});

test("only the window gives a conversation to a terminal and takes it back", () => {
  for (const name of readdirSync(join(panel, "src"))) {
    if (name === "bridge.ts" || name === "index.ts") continue;
    const text = read("src", name).replace(/<!--[^]*?-->|^\s*(\/\/|\*|\/\*).*$/gm, "");
    assert.doesNotMatch(text, /handOver|takeBack|hand_over|take_back/, name);
  }
});

test("the account that Claude Code names is read nowhere", () => {
  const library = readdirSync(join(panel, "../../crates/desk-claude/src")).filter((name) => name.endsWith(".rs"));
  for (const name of library) {
    const text = readFileSync(join(panel, "../../crates/desk-claude/src", name), "utf8").split("#[cfg(test)]")[0].replace(/^\s*\/\/.*$/gm, "");
    assert.doesNotMatch(text, /"(account|email)"/, name);
  }
  assert.doesNotMatch(code, /"(account|email)"\]/);
});

test("the bridge and the trial window print nothing", () => {
  const trial = ["main.rs", "plays.rs"].map((name) => read("trial/src-tauri/src", name).split("#[cfg(test)]")[0]).join("\n");
  assert.deepEqual([...`${code}${trial}`.matchAll(/\b(e?print(ln)?|dbg|log|trace|debug|info|warn|error)!/g)].map((m) => m[0]), []);
  const page = readdirSync(join(panel, "src")).map((name) => read("src", name)).join("\n");
  assert.doesNotMatch(page, /console\./);
});
