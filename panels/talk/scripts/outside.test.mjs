// The common part needs nothing of any program: read in the sources, of the page and of the Rust side.
import assert from "node:assert/strict";
import { cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import test from "node:test";
// One check for the panels.
import { outsideOf } from "../../overview/scripts/outside.mjs";

const talk = join(import.meta.dirname, "..");
/** What the page and the Rust side may load by a name. */
const PACKAGES = ["svelte", "markdown-it"];
/** The one part of ours that it takes: the two languages, which know no program. */
const WORDS = "desk-words: file:../../words";
const CRATES = ["serde", "serde_json"];
/** The same part of ours for the Rust side, from its one place. */
const WORDS_OF_RUST = 'desk-words = { path = "../../../crates/desk-words" }';
/** And the one list of the files that hold keys: it knows names of files and no program. */
const KEYS_IN_FILES = 'desk-keys-in-files = { path = "../../../crates/desk-keys-in-files" }';
/** The list of this part itself that its page and its Rust side are held to. */
const OWN_LIST = "../../hidden-signs.json";
/** The programs, and what only a bridge may know. */
const NAMES = /codex|desk[-_]claude|tauri/i;

const files = (folder) =>
  readdirSync(folder, { recursive: true, withFileTypes: true }).filter((one) => one.isFile()).map((one) => join(one.parentPath, one.name));

/** What this part needs that is not its own, each as „file: what“. */
function needs(root) {
  const found = outsideOf(root);
  const say = (file, what) => found.push(`${relative(root, file).replaceAll("\\", "/")}: ${what}`);
  for (const file of [...files(join(root, "src")), ...files(join(root, "core/src")), join(root, "core/Cargo.toml"), join(root, "package.json")]) {
    const text = readFileSync(file, "utf8");
    for (const line of text.split("\n")) if (NAMES.test(line) && !/^\s*\/\//.test(line)) say(file, line.trim());
    if (/\.(ts|svelte)$/.test(file))
      for (const [, name] of text.matchAll(/(?:\bfrom|\bimport)\s*\(?\s*["']([\w@][\w@\/.-]*)["']/g))
        if (!PACKAGES.includes(name.split("/")[0]) && name !== "desk-words") say(file, name);
    if (file.endsWith(".rs"))
      for (const [, path] of text.matchAll(/(?:\binclude(?:_str|_bytes)?!\s*\(\s*|#\[path\s*=\s*)"([^"]*)"/g)) if (path !== OWN_LIST) say(file, path);
  }
  const manifest = readFileSync(join(root, "core/Cargo.toml"), "utf8");
  const crates = /\n\[dependencies\]\n([\s\S]*?)(?:\n\[|$)/.exec(manifest.replaceAll("\r\n", "\n"))[1];
  for (const [line, name] of crates.matchAll(/^([\w-]+)\s*=.*/gm)) if (!CRATES.includes(name) && line !== WORDS_OF_RUST && line !== KEYS_IN_FILES) say(join(root, "core/Cargo.toml"), name);
  for (const [name, version] of Object.entries(JSON.parse(readFileSync(join(root, "package.json"), "utf8")).dependencies))
    if (`${name}: ${version}` !== WORDS && (!PACKAGES.includes(name) || /[/\\]/.test(version))) say(join(root, "package.json"), `${name}: ${version}`);
  return found;
}

test("the common part loads nothing of Codex, of another panel or of Tauri", () => {
  assert.deepEqual(needs(talk), []);
});

/** Every file that writes into a log or on the console, outside the tests at its end. */
const logs = (root) =>
  [...files(join(root, "src")), ...files(join(root, "core/src"))].filter((file) =>
    /\b(?:e?println!|dbg!|console\.)/.test(readFileSync(file, "utf8").replaceAll("\r\n", "\n").split("\n#[cfg(test)]\nmod ")[0]),
  );

test("nothing here writes into a log", () => {
  assert.deepEqual(logs(talk), []);
});

test("found on a copy: a line for a log in each Rust file, just before its tests", () => {
  const copy = mkdtempSync(join(tmpdir(), "desk-talk-outside-"));
  console.log(`folder: ${copy}`);
  try {
    for (const one of ["src", "core/src"]) cpSync(join(talk, one), join(copy, one), { recursive: true });
    const rust = files(join(copy, "core/src")).sort();
    for (const file of rust) {
      const [code, ...tests] = readFileSync(file, "utf8").replaceAll("\r\n", "\n").split("\n#[cfg(test)]\nmod ");
      writeFileSync(file, [`${code}\nfn log(said: &str) {\n    eprintln!("{said}");\n}\n`, ...tests].join("\n#[cfg(test)]\nmod "));
    }
    assert.deepEqual(logs(copy).sort(), rust);
  } finally {
    rmSync(copy, { recursive: true });
  }
});

for (const [what, file, from, to] of [
  ["a file of the Codex panel", "src/Panel.svelte", "  import Earlier", '  import Head from "../../codex/src/Head.svelte";\n  import Earlier'],
  ["the package of the Codex panel", "src/words.ts", "", 'import { conversationAt } from "desk-codex-panel";\n'],
  ["the window by its commands", "src/talk.svelte.ts", "", 'import { invoke } from "@tauri-apps/api/core";\n'],
  ["the crate of Codex", "core/Cargo.toml", "\nserde_json", '\ndesk-codex = { path = "../../../crates/desk-codex" }\nserde_json'],
  ["another crate", "core/Cargo.toml", "\nserde_json", '\ntoml = "1"\nserde_json'],
  ["a word of Codex in a sentence", "src/words.ts", "${who} иска достъп", "Codex иска достъп"],
  ["the words from another place", "core/Cargo.toml", "../../../crates/desk-words", "../../keys/desk-words"],
  ["the list of the keys from another place", "core/Cargo.toml", "../../../crates/desk-keys-in-files", "../../keys/desk-keys-in-files"],
  ["a list of another folder", "core/src/glance.rs", "../../hidden-signs.json", "../../../keys/hidden-signs.json"],
  ["a Rust file of another folder", "core/src/lib.rs", "mod view;", '#[path = "../../../keys/view.rs"]\nmod view;'],
])
  test(`found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "desk-talk-outside-"));
    console.log(`folder: ${copy}`);
    try {
      mkdirSync(join(copy, "core"));
      for (const one of ["src", "core/src", "core/Cargo.toml", "package.json"]) cpSync(join(talk, one), join(copy, one), { recursive: true });
      const text = readFileSync(join(copy, file), "utf8").replaceAll("\r\n", "\n");
      assert.ok(text.includes(from), `${file} no longer has ${from}`);
      writeFileSync(join(copy, file), text.replace(from, () => to));
      const found = needs(copy);
      assert.ok(found.length && found.every((one) => one.startsWith(file)), found.join("\n") || "nothing was found");
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
