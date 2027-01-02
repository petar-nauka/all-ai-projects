// Makes the folder that is carried to another computer, from what is already built:
//
//   node project-desk/portable/make.mjs [folder of the build] [folder to make] [--licences <folder>]
//
// LICENSE and THIRD-PARTY-LICENSES.txt come from the folder above this one, where the public copy of the
// source has them, or from the one that is given. Without them it makes the folder too and says that it is
// not to be given to anybody.
//
// Without arguments it takes what `npm run app:build` left and makes a folder with the name of the
// program in `out` beside this file. It builds nothing, and it stops when it is not sure what to carry: a
// folder that lacks a file would fail only on the other computer.
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmdirSync, statSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { CALLED, PAGES, builtAt, licencesIn, numberIn, pageFor } from "./page.mjs";

const here = import.meta.dirname;
const app = resolve(here, "../app");
const given = process.argv.slice(2);
const at = given.indexOf("--licences");
const [, whose = resolve(here, "..")] = at < 0 ? [] : given.splice(at, 2);
const from = resolve(given[0] ?? join(app, "src-tauri/target/release"));
const to = resolve(given[1] ?? join(here, "out", CALLED.name));

const PROGRAM = "project-desk.exe";
/** Tells the program what a session of Claude Code does. */
const HELPER = "desk-claude-event.exe";
/** With it a session asks for a secret. Its folder is on the PATH of the sessions, so it stands alone in
 * one: in a build it is beside the others, and in a folder that was made here already in its place. */
const ASKS = "desk-secret.exe";
/** The status line of Claude Code in a terminal, when the user has let it tell the limits. There too. */
const LIMITS = "desk-claude-limits.exe";
/** With it a session gives a small task to a cheaper model. There too. */
const HELPS = "desk-helper.exe";
/** What Claude Code starts in place of an MCP server of the user. There too. */
const SERVES = "desk-mcp.exe";
/** Searches for OpenCode without the lines of files that hold keys. There too. */
const SEARCHES = "desk-opencode-search.exe";
/** The rules of „Табло“ for a session, and the check of it. There too. */
const BOARDS = "desk-board.exe";
const TOOLS = "tools";
/** The way back to the version before, for the data, and how it goes by hand. They stand above the folder,
 * beside `start.cmd`: the folder itself is changed for another. The public copy of the source has neither. */
const BACK = ["back-to-061.cmd", "back-to-061.txt"].filter((name) => existsSync(join(here, name)));
/** Stand-ins for Claude Code and Codex. Only the trials need them. */
const FOR_TESTS = ["desk-test-client.exe", "desk-opencode-play.exe", "desk-codex-stand-in.exe", "desk-claude-stand-in.exe", "desk-secret-stand-in.exe"];

function stop(why) {
  console.error(`Папката не е направена. ${why}`);
  process.exit(1);
}

if (!existsSync(join(from, PROGRAM))) stop(`Няма ${PROGRAM} в ${from}. Първо програмата трябва да се построи.`);
const built = readdirSync(from).filter((name) => /\.(exe|dll)$/i.test(name));
const unknown = built.filter((name) => ![PROGRAM, HELPER, ASKS, HELPS, SERVES, LIMITS, SEARCHES, BOARDS, ...FOR_TESTS].includes(name));
if (unknown.length) stop(`Този скрипт не знае дали се пренася: ${unknown.join(", ")}. Добави го към списъците в make.mjs.`);
const uses = readFileSync(join(app, "src-tauri/Cargo.toml"), "utf8");
if (uses.includes("desk-claude-state") && !built.includes(HELPER)) stop(`Програмата вече ползва ${HELPER}, а той не е построен до нея.`);
const inTools = [[ASKS, "desk-secret-use"], [HELPS, "desk-secret-use"], [SERVES, "desk-secret-use"], [LIMITS, "desk-claude-state"], [SEARCHES, "desk-opencode"], [BOARDS, "desk-board"]].map(([name, crate]) => {
  const there = [name, join(TOOLS, name)].find((one) => existsSync(join(from, one)));
  if (uses.includes(crate) && !there) stop(`Програмата вече ползва ${name}, а той не е построен до нея.`);
  return [there, join(TOOLS, name)];
});
const { resources, externalBin } = JSON.parse(readFileSync(join(app, "src-tauri/tauri.conf.json"), "utf8")).bundle;
if (resources || externalBin) stop("В tauri.conf.json вече има файлове, които вървят с програмата. Този скрипт не ги взема.");
/** Each file where it is now, and where it goes. */
const carried = built.filter((name) => ![ASKS, HELPS, SERVES, LIMITS, SEARCHES, BOARDS, ...FOR_TESTS].includes(name)).map((name) => [name, name]);
carried.push(...inTools.filter(([there]) => there));

for (const [name] of carried) {
  // Where the C++ package of Microsoft was never installed, such a program does not start.
  const needs = readFileSync(join(from, name)).toString("latin1").match(/(vcruntime|msvcp)\d+(_\d)?\.dll/i);
  if (needs) stop(`${name} иска ${needs[0]}, който чист Windows може да няма. Трябва да се построи с +crt-static.`);
}
const paths = spawnSync(process.execPath, [join(app, "scripts/check-paths.mjs"), ...carried.map(([name]) => join(from, name))], { encoding: "utf8" });
if (paths.status !== 0) stop(`В програмата има пътища от този компютър:\n${paths.stdout}${paths.stderr}`);

const program = join(from, PROGRAM);
const licences = licencesIn(whose);
if (at >= 0 && !licences) stop(`В ${whose} няма LICENSE и THIRD-PARTY-LICENSES.txt.`);
let pages;
try {
  pages = Object.entries(PAGES).map(([name, source]) => [name, pageFor(program, "в папка", source)]);
} catch (e) {
  stop(e.message);
}

const mine = [PROGRAM, HELPER, ...Object.keys(PAGES), "LICENSE.txt", "THIRD-PARTY-LICENSES.txt", join(TOOLS, ASKS), join(TOOLS, HELPS), join(TOOLS, SERVES), join(TOOLS, LIMITS), join(TOOLS, SEARCHES)];
/** The files in the folder, with those in its folders. */
const filesIn = (folder) => readdirSync(folder, { recursive: true }).filter((name) => !statSync(join(folder, name)).isDirectory());
if (existsSync(to)) {
  const others = filesIn(to).filter((name) => !mine.includes(name));
  if (others.length) stop(`В ${to} има и нещо друго: ${others.join(", ")}. Премести го и пусни скрипта пак.`);
}
mkdirSync(to, { recursive: true });
try {
  for (const name of filesIn(to)) unlinkSync(join(to, name));
  if (existsSync(join(to, TOOLS))) rmdirSync(join(to, TOOLS));
} catch (e) {
  stop(`Старата папка не може да се смени (${e.code}). Затвори програмата, която е пусната от нея, и опитай пак.`);
}

for (const [name, place] of carried) {
  mkdirSync(dirname(join(to, place)), { recursive: true });
  copyFileSync(join(from, name), join(to, place));
}
for (const [name, page] of pages) writeFileSync(join(to, name), page);
for (const [file, name] of licences ?? []) copyFileSync(file, join(to, name));
// cmd.exe runs pieces of lines when a script has LF alone, and git may have left it so.
for (const name of BACK) writeFileSync(join(dirname(to), name), readFileSync(join(here, name), "utf8").replace(/\r?\n/g, "\r\n"));

const size = filesIn(to).reduce((sum, name) => sum + statSync(join(to, name)).size, 0);
console.log(`Програмата е версия ${numberIn(readFileSync(program))}, построена на ${builtAt(program)}.`);
console.log("Пътища от този компютър в нея: 0.");
console.log(`Папката е готова, ${(size / 1024 / 1024).toFixed(1)} MB: ${filesIn(to).join(", ")}`);
console.log(to);
if (BACK.length) console.log(`До нея: ${BACK.join(" и ")}, за връщане на данните към 0.6.1.`);
if (!licences) console.log("БЕЗ ЛИЦЕНЗИТЕ: тази папка е само за твоите компютри. За да се даде на друг, трябва --licences.");
