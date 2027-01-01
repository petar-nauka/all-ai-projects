// What the pages say, without a page.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import test, { after, before } from "node:test";
import { didOf, forAll } from "../src/choices.ts";
import { faultsOf } from "../../../words/faults.mjs";
import { bothLanguages, inLanguage } from "../../overview/scripts/pages.mjs";
import { PAID, RECORDS, TALKS, W, asTrouble, broughtWords, cameWords, comeWords, commonWords, didWords, farWords, filesWords, leftOutGroups, lineWords, noRecordWords, openWords, recordsWords, size, sizeWords, stamp, stayedWords, takeWords, unsavedWords, when, wholeWords, withoutWords } from "../src/words.ts";
import { openPages, PAGES } from "./pages.mjs";

const read = (file) => readFileSync(join(import.meta.dirname, "..", file), "utf8");
const pages = readdirSync(join(import.meta.dirname, "../src")).map((file) => `src/${file}`);
const line = (more) => ({ what: "file", name: "план.md", since: "both", there: 1, here: 1, take: null, ways: [], ...more });
const at = new Date(2026, 11, 30, 2, 5).getTime();

test("a size is said as desk-parcel says it", () => {
  // The same rows as in crates/desk-parcel/src/refused.rs.
  const rows = [...read("../../crates/desk-parcel/src/refused.rs").matchAll(/\(([\d_ *]+), "([\d,]+ [KMG]?B)"\)/g)].map(([, n, said]) => [n.replaceAll("_", "").split("*").reduce((a, b) => a * Number(b), 1), said]);
  assert.ok(rows.length >= 6);
  for (const [bytes, said] of rows) assert.equal(size(bytes), said);
});

let drawn;
before(async () => (drawn = await openPages()));
after(() => drawn?.close());

test("every text is there in both languages, with the same things put in it", () => {
  // Only the quotes of a name differ.
  assert.deepEqual(faultsOf(W, ["named"]), []);
  for (const texts of [TALKS, PAID, RECORDS]) assert.deepEqual(faultsOf(texts), []);
});

test("not one Bulgarian letter of the panel is left on its English pages", () => bothLanguages(drawn, PAGES));

test("no text of the panel stands outside words.ts", () => {
  const code = (file) => read(file).replace(/<!--.*?-->|\/\*.*?\*\//gs, "").replace(/(^|\s)\/\/.*$/gm, "");
  assert.deepEqual(pages.filter((file) => !file.endsWith("/words.ts") && /[Ѐ-ӿ]/.test(code(file))), []);
});

test("in English a size, an hour and a sentence of many are said as they are there", () =>
  inLanguage("en", () => {
    assert.deepEqual([size(1536), size(1024), when(at)], ["1.5 KB", "1 KB", "30/12/2026, 02:05"]);
    assert.equal(unsavedWords([{ name: "a.md", goes: "withTick" }, { name: "b.md", goes: "withTick" }]), "What is not saved in “a.md”, “b.md” goes in only if you tick the files above: they look like keys.");
    assert.equal(broughtWords({ files: 1200, sessions: 1, histories: 2, drafts: 0, removed: 3 }), "Imported: 1,200 files, 1 session, 2 Git histories. Removed here too: 3.");
  }));

test("the records of Claude Code are said for one and for many", () => {
  const said = (words) => words.replaceAll("\u00a0", " ");
  assert.equal(said(recordsWords({ many: 0, len: 0 })), "не са намерени");
  assert.equal(said(recordsWords({ many: 2, len: 1024 })), "2 файла, 1 KB");
  assert.ok(said(comeWords(1)).startsWith("Във файла е и записът на Claude Code за 1 сесия.") && said(comeWords(3)).startsWith("Във файла са и записите на Claude Code за 3 сесии."));
  assert.equal(said(cameWords(1)), "Със записа на Claude Code: 1 сесия. Разговорът ѝ може да продължи оттам, докъдето е стигнал.");
  assert.equal(said(cameWords(2)), "Със записите на Claude Code: 2 сесии. Разговорите им могат да продължат оттам, докъдето са стигнали.");
  assert.equal(noRecordWords(["Преглед"]), "Не е намерен запис на Claude Code за „Преглед“. На друг компютър ще се вижда само текстът.");
  assert.ok(said(withoutWords(["Преглед", "Цени"])).startsWith("Записът на Claude Code не е взет за „Преглед“, „Цени“:"));
});

test("one and many", () => {
  assert.deepEqual([filesWords(1), filesWords(2), filesWords(0)], ["1 файл", "2 файла", "0 файла"]);
  assert.equal(sizeWords(1024), "Файлът ще е най-много 1 KB.");
  assert.equal(openWords(1), "Остава едно нещо, за което не е избрано.");
  assert.equal(openWords(3), "Остават 3 неща, за които не е избрано.");
  assert.ok(stayedWords(1).startsWith("Едно нещо се промени") && stayedWords(2).startsWith("2 неща се промениха"));
});

test("what came in", () => {
  const told = (more) => broughtWords({ files: 0, sessions: 0, histories: 0, drafts: 0, removed: 0, ...more });
  assert.equal(told({ files: 12, sessions: 2 }), "Взето: 12 файла, 2 сесии.");
  assert.equal(told({ sessions: 1 }), "Взето: 1 сесия.");
  assert.equal(told({ files: 1, histories: 1, drafts: 1 }), "Взето: 1 файл, историята на Git, 1 незаписан текст.");
  assert.equal(told({ histories: 2, drafts: 3 }), "Взето: 2 истории на Git, 3 незаписани текста.");
  assert.equal(told({ files: 1, removed: 1 }), "Взето: 1 файл. Махнато и тук: 1.");
  assert.equal(told({ removed: 4 }), "Махнато и тук: 4.");
  assert.equal(told({}), "Всичко тук остана каквото беше.");
});

/** A press for a whole group may take from the file, and never removes something here unsaid. */
test("a choice for a whole group removes nothing, unless it says so", () => {
  const newer = line({ since: "newerThere", ways: ["here", "there", "both"] });
  const gone = line({ since: "goneThere", there: null, ways: ["here", "there"] });
  const onlyHere = line({ since: "newerHere", there: null, ways: ["here", "there"] });
  const history = line({ what: "git", ways: ["here", "there"] });
  const lines = [newer, gone, onlyHere, history];
  const all = [0, 1, 2, 3];
  assert.deepEqual(forAll(lines, [null, null, "here", null], all, "there"), ["there", null, "here", "there"]);
  assert.deepEqual(forAll(lines, ["there", "there", "there", null], all, "here"), ["here", "here", "here", "here"]);
  assert.deepEqual(forAll(lines, ["there", "here", "here", null], all, "gone"), ["there", "there", "here", null]);
  assert.deepEqual(forAll(lines, ["there", "here", "here", null], [0], "here"), ["here", "here", "here", null], "only of the group");
});

test("what the two projects have in common is said before anything is chosen", () => {
  const said = (more) => commonWords({ known: false, same: 0, there: 5, here: 6, history: false, other: false, ...more.common }, more.strangers ?? false).replaceAll("\u00a0", " ");
  assert.equal(said({ common: { same: 4 } }), "Еднакви файлове: 4 (във файла са 5, тук са 6).");
  assert.equal(said({ common: { same: 4, history: true } }), "Еднакви файлове: 4 (във файла са 5, тук са 6). Историята на Git има общо начало.");
  assert.equal(said({ strangers: true }), "Двата проекта нямат нито един еднакъв файл. Вероятно са различни.");
  assert.equal(said({ common: { same: 1, there: 1200, here: 6000 }, strangers: true }), "Двата проекта имат само 1 еднакъв файл (във файла са 1200, тук са 6000). Вероятно са различни.");
  assert.equal(said({ common: { same: 3, there: 40, here: 50 }, strangers: true }), "Двата проекта имат само 3 еднакви файла (във файла са 40, тук са 50). Вероятно са различни.");
  // Nothing to compare with is not the same as nothing in common.
  assert.equal(said({ common: { there: 0 }, strangers: true }), "Във файла няма файлове на проекта, затова не може да се види дали е същият проект.");
  assert.equal(said({ common: { here: 0 }, strangers: true }), "Тук няма файлове, затова не може да се види дали е същият проект.");
  // The files have changed since, and the history says that it is one project.
  assert.equal(said({ common: { history: true } }), "Няма еднакви файлове (във файла са 5, тук са 6). Историята на Git има общо начало.");
});

test("afterwards he has a list of what came, what was replaced and what went", () => {
  const both = { there: 1, here: 1 };
  const lines = [line({ name: "ново.md", there: 1, here: null }), line({ name: "план.md", ...both }), line({ name: "старо.md", there: null, here: 1 }), line({ name: "двете.md", ...both }), line({ name: "тукашно.md", ...both }), line({ name: "заето.md", ...both }), line({ what: "session", name: "Преглед", there: 1, here: null }), line({ what: "git", name: ".git", ...both })];
  const did = didOf(lines, ["there", "there", "there", "both", "here", "there", "there", "there"], ["заето.md"]);
  assert.deepEqual(did.map(({ key, own }) => [key, own.map((one) => one.name)]), [["fresh", ["ново.md", "Преглед"]], ["replaced", ["план.md", ".git"]], ["gone", ["старо.md"]], ["both", ["двете.md"]]]);
  assert.deepEqual(did.map(({ key, own }) => didWords(key, own.length)), ["Ново тук (2)", "Заменено (2)", "Махнато и тук (1)", "Взето до тукашното (1)"]);
  assert.deepEqual(didOf(lines, lines.map(() => "here"), []), []);
});

test("the hour, also in the name of the file", () => {
  assert.equal(stamp(new Date(at)), "2026-12-30 02-05");
  assert.equal(when(at), "30.12.2026, 02:05");
});

test("a file that is whole says what it is", () => {
  const whole = { name: "Магазин", computer: "ЛАПТОП", at, sessions: 3, files: 14210, len: 2_469_606_195, hasFiles: true };
  assert.equal(wholeWords(whole).replaceAll("\u00a0", " "), "Цял е: „Магазин“, 30.12.2026, 02:05, от ЛАПТОП. 3 сесии, 14 210 файла, 2,3 GB.");
  assert.ok(wholeWords({ ...whole, hasFiles: false }).includes("без файловете на проекта"));
});

test("what became of a file in each of the two places", () => {
  assert.equal(lineWords(line({ there: at, here: at })), "във файла: 30.12.2026, 02:05 · тук: 30.12.2026, 02:05");
  assert.equal(lineWords(line({ since: "newerThere", there: at, here: null })), "във файла: 30.12.2026, 02:05 · го няма тук");
  assert.equal(lineWords(line({ since: "goneThere", there: null, here: at })), "изтрито във файла · тук: 30.12.2026, 02:05");
  assert.equal(lineWords(line({ since: "goneHere", there: at, here: null })), "във файла: 30.12.2026, 02:05 · изтрито тук");
  assert.equal(lineWords(line({ what: "session", since: "newerHere", there: null, here: at })), "сесия · я няма във файла · тук: 30.12.2026, 02:05");
  // A history that is not whole has no hour.
  assert.equal(lineWords(line({ what: "git", there: at, here: 0 })), "история на Git · във файла: 30.12.2026, 02:05");
});

test("a choice says what happens with it", () => {
  const said = (more) => ["here", "there", "both"].map((take) => takeWords(line(more), take));
  assert.deepEqual(said({}), ["Тукашното", "От файла", "И двете"]);
  assert.deepEqual(said({ here: null }).slice(0, 2), ["Остави без него", "Вземи го"]);
  assert.deepEqual(said({ there: null }).slice(0, 2), ["Тукашното", "Махни и тук"]);
});

test("every reason of the library why something stays out has its words", () => {
  const form = read("../../crates/desk-parcel/src/form.rs");
  const all = [...form.slice(form.indexOf("pub enum Why {")).split("\n}")[0].matchAll(/^ {4}(\w+),$/gm)].map(([, name]) => name[0].toLowerCase() + name.slice(1));
  assert.ok(all.length >= 11, all.join(" "));
  const groups = leftOutGroups(all.map((why) => ({ path: why, why })));
  assert.deepEqual(groups.map((group) => group.why).sort(), all.sort());
  for (const { words } of groups) assert.ok(words);
});

test("the page asks only for kinds of trouble that Rust names", () => {
  const rust = read("bridge/src/desk.rs");
  const named = new Set([...rust.matchAll(/=> "(\w+)"|no\(\s*"(\w+)"|kind: "(\w+)"/g)].map(([, a, b, c]) => a ?? b ?? c));
  const asked = pages.filter((file) => file.endsWith(".svelte")).flatMap((file) => [...read(file).matchAll(/(?:trouble\?*\.)?kind [!=]== "(\w+)"/g)].map(([, kind]) => kind));
  const told = ["nothing", "undone", "finished", "away", "refused"];
  assert.ok(asked.length > 6);
  for (const kind of asked) assert.ok(named.has(kind) || told.includes(kind), kind);
});

test("how far, and never more than all", () => {
  assert.deepEqual([farWords({ done: 0, all: 0 }), farWords({ done: 1, all: 3 }), farWords({ done: 9, all: 3 })], ["", "33%", "100%"]);
});

test("a refusal keeps its words, and anything else is said too", () => {
  assert.equal(asTrouble({ kind: "other", words: "Файлът го няма.", project: null }).words, "Файлът го няма.");
  assert.equal(asTrouble(new Error("no answer")).words, "Не стана. (no answer)");
  assert.equal(asTrouble("refused").words, "Не стана. (refused)");
});

test("the pages write nothing into a log and keep nothing in the browser", () => {
  for (const file of pages) assert.doesNotMatch(read(file), /console\.|localStorage|sessionStorage|indexedDB|navigator\.clipboard|execCommand/, file);
  for (const file of ["src/lib.rs", "src/desk.rs", "src/dialogs.rs"]) assert.doesNotMatch(read(`bridge/${file}`), /println!|eprintln!|dbg!|\blog::/, file);
});

test("before the saving he hears of each unsaved text whether it goes in", () => {
  const said = (...docs) => unsavedWords(docs.map(([name, goes]) => ({ name, goes })));
  assert.equal(said(), "");
  assert.equal(said(["план.md", "always"], ["цени.js", "always"]), "Незаписаното в „план.md“, „цени.js“ влиза като чернова: в самия файл е това, което е на диска.");
  assert.equal(said([".env", "withTick"]), "Незаписаното в „.env“ влиза само ако горе сложиш отметка на файла: прилича на ключ.");
  assert.equal(said([".env", "withTick"], ["server.key", "withTick"]), "Незаписаното в „.env“, „server.key“ влиза само ако горе сложиш отметка на файловете: приличат на ключове.");
  assert.equal(said(["auth.json", "never"]), "Незаписаното в „auth.json“ не влиза: това е вход, а входовете не излизат от този компютър.");
  assert.equal(said(["план.md", "lost"]), "Незаписаното в „план.md“ не влиза, защото не можа да стане чернова.");
  const all = said(["а.md", "always"], [".env", "withTick"], ["auth.json", "never"], ["б.md", "lost"]);
  assert.equal(all.split("Незаписаното в ").length, 5);
  assert.doesNotMatch(said(["а.md", "always"], [".env", "withTick"]), /„\.env“ влиза като/);
});

test("the library says of a draft only what the page has words for", () => {
  const names = read("../../crates/desk-parcel/src/names.rs");
  const all = [...names.slice(names.indexOf("pub enum Goes {")).split("\n}")[0].matchAll(/^ {4}(\w+),$/gm)].map(([, name]) => name[0].toLowerCase() + name.slice(1));
  assert.deepEqual(all, ["always", "withTick", "never"]);
  for (const goes of all) assert.ok(unsavedWords([{ name: "x", goes }]).includes("„x“"), goes);
});

/** One without its permission is refused, and only in a window. */
test("every command of the page is made in Rust and is allowed", () => {
  const asked = [...read("src/bridge.ts").matchAll(/(?:ask|work)(?:<[^(]*>)?\("(\w+)"/g)].map(([, name]) => name);
  assert.ok(asked.length >= 19, asked.join(" "));
  const [rust, build, allowed] = ["src/lib.rs", "build.rs", "permissions/default.toml"].map((file) => read(`bridge/${file}`));
  const handler = rust.slice(rust.indexOf("generate_handler!["), rust.indexOf("])", rust.indexOf("generate_handler![")));
  for (const name of asked) {
    assert.match(handler, new RegExp(`\\b${name},`), name);
    assert.ok(build.includes(`"${name}"`), name);
    assert.ok(allowed.includes(`"allow-${name.replaceAll("_", "-")}"`), name);
  }
});

/** A window, a dialog and a place are chosen in Rust: no command takes one from a page. */
test("no command takes a path", () => {
  const taken = [...read("bridge/src/lib.rs").matchAll(/^(?:async )?fn \w+(?:<[^>]*>)?\(([^{]*)\) ?(?:->|\{)/gm)].map(([, given]) => given);
  assert.ok(taken.length >= 17, String(taken.length));
  for (const given of taken) assert.doesNotMatch(given, /path|folder|file/i);
});
