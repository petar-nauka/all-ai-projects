// The list of the commands against the program itself: whoever hears a key or tells one asks
// `src/force.svelte.ts` by the name of the command, so each name stands on both sides.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { COMMANDS } from "../src/commands.ts";
import { faultsOfList, keysOf } from "../src/keys.ts";

const root = join(import.meta.dirname, "../../..");
const filesOf = (folder) =>
  readdirSync(join(root, folder), { recursive: true })
    .filter((file) => /\.(svelte|ts)$/.test(file))
    .map((file) => ({ file: `${folder}/${file.replaceAll("\\", "/")}`, text: readFileSync(join(root, folder, file), "utf8") }));
/** Without comments: a key that is only told about there is no key of the program. */
const bare = (text) => text.replace(/\/\*[^]*?\*\/|<!--[^]*?-->|(?<=^|\s)\/\/.*$/gm, "");
const panels = readdirSync(join(root, "panels")).filter((panel) => panel !== "keys");
const all = [...filesOf("app/src"), ...panels.flatMap((panel) => (readdirSync(join(root, "panels", panel)).includes("src") ? filesOf(`panels/${panel}/src`) : []))].map((one) => ({ ...one, text: bare(one.text) }));

/** The first keys of a conversation that stands alone, compared with the list below. */
const ALONE = ["panels/talk/src/keys.svelte.ts", "panels/codex/src/keys.ts"];
const sources = all.filter(({ file }) => !ALONE.includes(file));

/** They copy, paste, take back, open the menu of a row (Shift+F10) and close the window (Alt+F4), the
 * same in every program, and are never changed. */
const NO_COMMAND = ["Ctrl+C", "Ctrl+V", "Ctrl+Z", "F10", "F4"];

/** The keys that this text tells to the user, and those that it compares with by such a name. */
function told(text) {
  const long = [...text.matchAll(/\b((?:Ctrl|Control)\+(?:Shift\+)?(?:Alt\+)?)([A-Za-z]+|\d|[↑↓←→\\[\]$])/g)].map(([, held, last]) => held.replace("Control", "Ctrl") + last);
  return [...long, ...[...text.matchAll(/\bF\d{1,2}\b/g)].map(([key]) => key)];
}

test("the list has no name and no key twice, and each command can have its first key", () => {
  assert.deepEqual(faultsOfList(COMMANDS), []);
  const keys = keysOf(COMMANDS, {});
  for (const c of COMMANDS) assert.deepEqual([keys.key(c.id), keys.try(c.id, c.first)], [c.first, {}], c.id);
});

test("nobody tells a key in words of its own: after a change they would be the old ones", () => {
  const own = sources.flatMap(({ file, text }) => told(text).filter((key) => !NO_COMMAND.includes(key)).map((key) => `${file}: ${key}`));
  assert.deepEqual(own, []);
});

test("nobody compares a key of a command by itself", () => {
  const places = /"(Key[A-Z]|Digit\d?|Bracket(?:Left|Right)|Backslash)"|\/\^?Digit|\bDelete: /g;
  const own = sources
    // The keys of a program in a terminal are its own.
    .filter(({ file }) => !file.startsWith("panels/terminal/"))
    .flatMap(({ file, text }) => [...text.matchAll(places)].map(([found]) => `${file}: ${found}`));
  assert.deepEqual(own, []);
});

const GROUPS = [...new Set(COMMANDS.map((c) => c.id.split(".")[0]))].join("|");
/** `sessions.1` to `sessions.9` are told as one, by their beginning. */
const nameOf = (id) => id.replace(/^sessions\.\d$/, "sessions.");
const named = (what) => new Set(sources.flatMap(({ text }) => [...text.matchAll(what)].map(([, id]) => nameOf(id))));

test("every command of the list is asked for somewhere, and none is that is not in it", () => {
  const listed = new Set(COMMANDS.map((c) => nameOf(c.id)));
  // A file of the data is no command: „messages.json“.
  const asked = named(new RegExp(`["\`]((?:${GROUPS})\\.(?!json\\b)[a-z]+|sessions\\.)(?=["\`$])`, "g"));
  assert.deepEqual([[...listed].filter((id) => !asked.has(id)), [...asked].filter((id) => !listed.has(id))], [[], []]);
});

test("a conversation that stands alone has the first keys of the list", () => {
  const text = all.filter(({ file }) => ALONE.includes(file)).map((one) => one.text).join("\n");
  const alone = Object.fromEntries([...text.matchAll(/"([a-z]+\.[a-z]+)": "([^"]+)"/g)].map(([, id, key]) => [id, key]));
  assert.deepEqual(alone, Object.fromEntries(COMMANDS.filter((c) => c.where.panel === "talk").map((c) => [c.id, c.first])));
});
