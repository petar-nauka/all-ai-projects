// The name of the program stands in these places and in no other. All of them are changed at once:
//
//   node project-desk/words/name.mjs "AI Projects for code"
//
// Without a name it says what the name is now. `app/scripts/name.test.mjs` fails while two places differ, and when
// the name is written out anywhere else. What is made from it goes along by itself: the title, the shortcut, the
// notices, the page „Прочети ме“, the installer, the name of a saved project.
//
// It does not touch what a machine finds something by: the folder of the data (`%LOCALAPPDATA%\Project Desk`),
// `project-desk.exe`, the marks in the files. When a version with the name of now is already in use, that name goes
// into `EARLIER` in `app/src-tauri/src/named.rs` too: then its shortcut is taken away from the Start menu.
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

/** The file, and what stands before and after the name there. */
export const PLACES = [
  ["words/both.ts", 'export const NAME = "', '";'],
  ["crates/desk-words/src/lib.rs", 'macro_rules! name {\n    () => {\n        "', '"\n'],
  ["app/src-tauri/tauri.conf.json", '"productName": "', '"'],
  ["app/src-tauri/tauri.conf.json", '"publisher": "', '"'],
  ["app/src-tauri/tauri.installer.conf.json", '"publisher": "', '"'],
  ["app/index.html", "<title>", "</title>"],
  ["portable/back-to-061.cmd", "$NAME = '", "'"],
];

/** The text before the name, the name, and the text after it. The public copy of the source has no way back to the version before. */
function parts(root, [file, before, after]) {
  let text;
  try {
    text = readFileSync(join(root, file), "utf8");
  } catch (e) {
    if (e.code === "ENOENT" && file.startsWith("portable/back-to-")) return null;
    throw e;
  }
  const begin = [before, before.replaceAll("\n", "\r\n")].find((one) => text.split(one).length === 2);
  if (!begin) throw new Error(`${file}: the place of the name is not there exactly once`);
  const from = text.indexOf(begin) + begin.length;
  const to = Math.min(...[after, after.replaceAll("\n", "\r\n")].map((one) => text.indexOf(one, from)).filter((at) => at >= 0));
  return [text.slice(0, from), text.slice(from, to), text.slice(to)];
}

/** What the name is in each place. */
export const names = (root) => PLACES.flatMap((place) => (parts(root, place) ? [[place[0], parts(root, place)[1]]] : []));

/** It is a name of a file and of a folder too, and stands between quotation marks of six kinds. */
const GOOD = /^[A-Za-z0-9](?:[A-Za-z0-9 -]{0,38}[A-Za-z0-9])?$/;

export function rename(root, name) {
  if (!GOOD.test(name) || name.includes("  ")) throw new Error("A name has Latin letters, digits, spaces and hyphens, 40 at most.");
  // All are read before one is written.
  const all = PLACES.map((place) => [place[0], parts(root, place)]).filter(([, found]) => found);
  // Read again before each: one file has two places.
  for (const place of PLACES) {
    const found = parts(root, place);
    if (found) writeFileSync(join(root, place[0]), found[0] + name + found[2]);
  }
  return all.map(([file]) => file);
}

if (process.argv[1] && resolve(process.argv[1]) === import.meta.filename) {
  const root = resolve(import.meta.dirname, "..");
  const [name] = process.argv.slice(2);
  try {
    if (name) for (const file of rename(root, name)) console.log(`changed: ${file}`);
    for (const [file, now] of names(root)) console.log(`${now}  ${file}`);
  } catch (e) {
    console.error(e.message);
    process.exitCode = 1;
  }
}
