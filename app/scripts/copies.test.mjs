// „Отделни копия“ of a project without a window: what is ticked by itself, the words, and the page and the choice
// before a session in both languages. All files and copies are made up: node --test scripts/copies.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { beforeRemoving, chosen, first, inTheWay, lacks, nothingIn, saidOfGoes, saidOfRemoved, shutUntilSeen, textsOf } from "../src/lib/copies/copies.ts";
import { K } from "../src/lib/copies/words.ts";

const AT = new Date(2027, 0, 1, 15, 42).getTime() / 1000;
const is = (sum) => sum && { len: 5, sum };
const line = (path, project, copy, more = {}) => ({ path, was: null, start: is("0"), copy: is(copy), project: is(project), needs: [], ...more });
const list = (more = {}) => ({ number: 1, gone: [], changed: [], come: [], both: [], blocked: [], named: [], asked: [], ...more });
const left = (path, why, folder = false) => ({ path, why, folder });
const full = list({
  gone: [line("old.txt", "0", null)], changed: [line("package.json", "0", "1")], come: [line("new/a.txt", null, "1", { needs: ["new"] })],
  both: [line("menu.php", "2", "1")], blocked: [{ path: "data.txt", way: { is: "left", left: left("data.txt", "link") } }], named: [left(".env", "key")],
});

test("every text stands in both languages", () => assert.deepEqual(faultsOf(K, []), []));

test("what both changed is never ticked by itself, and a press names only what stands in the list", () => {
  const ticked = first(full);
  assert.deepEqual([...ticked], ["old.txt", "package.json", "new/a.txt"]);
  assert.deepEqual(chosen(full, new Set([...ticked, "menu.php", "data.txt", ".env", "other"])), ["old.txt", "package.json", "new/a.txt", "menu.php"]);
  assert.ok(nothingIn(list({ named: [left(".env", "key")] })) && !nothingIn(full) && !nothingIn(list({ both: full.both })));
});

test("the sentences: what is in the way, what would be missing, and what goes with a copy", () => {
  assert.match(inTheWay(full.blocked[0].way), /data\.txt.*сочи другаде/);
  assert.match(inTheWay({ is: "folder", path: "а" }), /папката а/);
  const size = { files: 1, bytes: 1, longest: 1, left: [left("node_modules", "ignored", true), left(".ENV", "key")] };
  assert.deepEqual(lacks({ size, with: [".env"] }), ["node_modules/"]);
  assert.deepEqual(lacks({ size: null, with: [] }), []);
  const all = beforeRemoving({ files: ["а.txt", "б.txt"], lost: [left("база.db", "database")] });
  assert.equal(all.length, 3);
  assert.match(all.join(" "), /2 промени: а\.txt, б\.txt.*база\.db/);
  assert.deepEqual(beforeRemoving({ files: [], lost: [] }).slice(1), [K.allTaken]);
  assert.equal(saidOfRemoved({ rest: null, stays: false }), K.done);
  assert.equal(saidOfRemoved({ rest: 3, stays: false }), K.doneRest);
  assert.match(saidOfRemoved({ rest: 3, stays: true }), /в списъка/);
  const goes = saidOfGoes([{ name: "вход", files: ["а.txt"], rest: false }, { name: "меню", files: null, rest: false }, { name: "стара", files: [], rest: true }, { name: "цяла", files: [], rest: false }]);
  assert.match(goes, /: 4\..*„вход“ не са взети: а\.txt.*„меню“ не можах.*махнатото копие „стара“/);
  assert.ok(!goes.includes("цяла"));
  const text = (text) => ({ is: "text", text });
  assert.deepEqual(textsOf({ project: text("а"), copy: { is: "nothing" } }).map((one) => one.side), ["old"]);
  assert.equal(textsOf({ project: text("а"), copy: { is: "other" } }), null);
});

let pages;
before(async () => {
  const files = { "": {
    "./desk.svelte": "export class CopiesDesk { constructor() { return globalThis.deskGiven; } }",
    "../../../../panels/changes/src/Both.svelte": "export default () => {};",
  } };
  const put = (name, type, first) => [`let ${name} = $state${type}(${first})`, `let ${name} = $state${type}("${name}" in globalThis.deskGiven ? globalThis.deskGiven.${name} : ${first})`];
  const starts = { "WorksIn.svelte": [put("chosen", ".raw<Chosen | null>", "null"), put("making", "", "false"), put("wrong", "", '""')] };
  pages = await openPages(join(import.meta.dirname, ".."), { files, starts });
});
after(() => pages?.close());

const copy = (number, more = {}) => ({ number, project: 7, name: "Payments", folder: "C:/x", git: true, rest: null, hidden: [], session: 3, sessionName: "Payments", ...more });
const choice = (more = {}) => ({ on: true, with: [".env"], offered: [left(".env", "key")], size: { files: 214, bytes: 31 << 20, longest: 9, left: [left("node_modules", "ignored", true)] }, points: ["CLAUDE.md"], long: true, trouble: null, ...more });
const given = (more = {}) => ({ chosen: choice(), copies: [copy(AT), copy(AT + 1, { folder: null, rest: 5, session: null, sessionName: null }), copy(AT + 2, { session: null, sessionName: null })], damaged: ["x"], sizes: new Map([[AT, 3 << 20]]), failed: "", doing: null, step: null, said: null, from: null, ticked: new Set(), away: null, went: null, unread: { is: false }, read() {}, readChoice() {}, ...more });
const page = (more) => ["the copies", "lib/copies/CopiesPage.svelte", { project: { number: 7, name: "First" }, back: { words: "←", go() {} }, sessions: [{ id: "4", name: "Menu" }], give() {}, toVersions() {} }, given(more)];
const textOf = (html) => html.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ");

test("the page: the switch, the files with keys, and the copies", async () => {
  const text = textOf(await pages.draw(page()));
  for (const words of ["със същата база", "За сесията „Payments“", "3 MB на диска", "Сесията е премахната", "които не бяха взети", "не се четат"]) assert.ok(text.includes(words), `${words}: ${text}`);
  const off = page({ chosen: choice({ on: false }), copies: [], damaged: [] });
  const shut = await pages.draw(off);
  assert.ok(!shut.includes("data-with") && shut.includes("Включи ги горе"));
  const asked = page({ away: { copy: AT, read: { files: ["a.txt"], lost: [] }, isNew: true } });
  const question = await pages.draw(asked);
  assert.ok(question.includes('data-do="remove-yes"') && textOf(question).includes("Не са взети 1 промяна: a.txt"));
  await bothLanguages(pages, [page(), off, asked, page({ doing: "compare" }), page({ doing: "take", step: { packs: false, done: 1, all: 2 } }), page({ went: { went: { before: 1, gone: 1, changed: 2, come: 3, rest: false }, name: "Payments" } })]);
});

test("before the press: what both changed stands apart without a tick, and nothing is offered while a session works", async () => {
  const from = (more = {}) => page({ ticked: first(full), from: { copy: copy(AT), list: full, trouble: null, isNew: false, ...more } });
  const html = await pages.draw(from());
  const at = (what) => html.indexOf(`data-list="${what}"`);
  assert.ok(at("gone") < at("changed") && at("come") < at("both") && at("both") < at("blocked"));
  const ticks = [...html.matchAll(/<input[^>]*data-take="([^"]*)"[^>]*>/g)].map(([tag, path]) => [path, /\schecked/.test(tag)]);
  assert.deepEqual(ticks, [["old.txt", true], ["package.json", true], ["new/a.txt", true], ["menu.php", false]]);
  const text = textOf(html);
  for (const words of ["Вземи 3 промени", "изчезва от проекта: new", "списък с пакети (package.json)", "сочи другаде", "ключове и пароли: .env"]) assert.ok(text.includes(words), `${words}: ${text}`);
  const held = from({ trouble: { state: "works", sessions: ["Menu"], stopped: [] } });
  const stopped = await pages.draw(held);
  assert.ok(!stopped.includes('data-do="take-now"') && stopped.includes('data-do="again"'));
  const empty = from({ list: list() });
  assert.ok(!(await pages.draw(empty)).includes('data-do="take-now"'));
  await bothLanguages(pages, [from(), held, empty, from({ isNew: true })]);
});

test("a list that was just drawn, and the question before a removal, cannot be accepted yet", async () => {
  const taking = { ticked: first(full), from: { copy: copy(AT), list: full, trouble: null, isNew: true } };
  const removing = { away: { copy: AT, read: { files: ["a.txt"], lost: [] }, isNew: true } };
  for (const [what, name] of [[taking, "take-now"], [removing, "remove-yes"]]) {
    const shut = async (is) => /\sdisabled/.test((await pages.draw(page({ ...what, unread: { is } }))).match(new RegExp(`<button[^>]*data-do="${name}"[^>]*>`))[0]);
    assert.deepEqual([await shut(true), await shut(false)], [true, false], name);
  }
});

test("what the session was to bring together is said as it is, and its tick waits until he has looked", async () => {
  const beside = "menu.from-project.php";
  const asked = (changed, more = {}) => page({ ticked: first(full), from: { copy: copy(AT), list: list({ both: full.both, asked: [{ path: "menu.php", beside, changed }] }), trouble: null, isNew: false, ...more } });
  const tick = (html) => html.match(/<input[^>]*data-take="menu.php"[^>]*>/)[0];
  const [plain, idle, done] = await Promise.all([page({ ticked: first(full), from: { copy: copy(AT), list: full, trouble: null, isNew: false } }), asked(false), asked(true)].map((one) => pages.draw(one)));
  assert.ok(plain.includes('data-do="gather"') && !tick(plain).includes("disabled") && !plain.includes('data-what="asked"'));
  assert.ok(tick(idle).includes("disabled") && textOf(idle).includes("още не е променила файла") && textOf(idle).includes(beside));
  assert.ok(tick(done).includes("disabled") && textOf(done).includes("Прегледай дали и двете") && !done.includes("gather-text"));
  for (const gone of [{ folder: null }, { session: null }]) assert.ok(!(await pages.draw(asked(true, { copy: copy(AT, gone) }))).includes('data-do="gather"'));
  const one = list({ asked: [{ path: "menu.php", beside, changed: true }] });
  assert.deepEqual([shutUntilSeen(one, "menu.php", new Set()), shutUntilSeen(one, "menu.php", new Set(["menu.php"])), shutUntilSeen(one, "a", new Set())], [true, false, false]);
  await bothLanguages(pages, [asked(false), asked(true)]);
});

test("before a session: the project is chosen first, and a copy says what it lacks", async () => {
  const form = (given, session = { id: 3, copy: null, lead: false }, waits = true) => ["before a session", "lib/copies/WorksIn.svelte", { project: 7, session, disabled: false, waits, came() {}, toPage() {} }, given];
  const waits = form({ chosen: choice() });
  const text = textOf(await pages.draw(waits));
  for (const words of ["214 файла, 31 MB", "node_modules/", ".env: С този файл", "CLAUDE.md", "259 знака", "Направи копието"]) assert.ok(text.includes(words), `${words}: ${text}`);
  const project = await pages.draw(form({ chosen: choice() }, undefined, false));
  assert.match(project, /value="project"[^>]*checked/);
  assert.ok(!project.includes("make-copy"));
  for (const none of [form({ chosen: choice({ on: false }) }), form({ chosen: null }), form({ chosen: choice() }, { id: 3, copy: null, lead: true })]) assert.ok(!(await pages.draw(none)).includes("works-in"));
  const has = form({}, { id: 3, copy: "abc-site", lead: false }, false);
  assert.match(textOf(await pages.draw(has)), /Работи в отделно копие/);
  await bothLanguages(pages, [waits, has, form({ chosen: choice(), making: true }), form({ chosen: choice(), wrong: "x" })]);
});
