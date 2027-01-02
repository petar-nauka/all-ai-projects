// „Версии“ of a project without a window: the words for each refusal, what stands before the press, and the page in
// both languages. All files and versions are made up: node --test scripts/versions.test.mjs
import assert from "node:assert/strict";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { bothLanguages, openPages } from "../../panels/overview/scripts/pages.mjs";
import { faultsOf } from "../../words/faults.mjs";
import { byReason, isSame, packagesIn, saidOf, sizeOf, textsOf, troubleOf, whyNot } from "../src/lib/versions/versions.ts";
import { nameOf, V } from "../src/lib/versions/words.ts";

const AT = new Date(2027, 0, 1, 15, 42).getTime();
const is = (sum) => ({ len: 5, sum });
const change = (path, now, then, was = null) => ({ path, was, now: now && is(now), then: then && is(then) });
const list = (more = {}) => ({ number: 1, gone: [], changed: [], come: [], same: 3, stays: [], blocked: [], branch: "main", commit: "a", git: { branch: "main", commit: "b", middle: null }, ...more });
const left = (path, why, folder = false) => ({ path, why, folder });
const about = (number, name, more = {}) => ({ number, name, kind: { is: "asked" }, branch: "main", commit: "a", files: 214, bytes: 3 << 20, frees: 1 << 20, ...more });

test("every text stands in both languages", () => assert.deepEqual(faultsOf(V, ["tenths"]), []));

test("each refusal has its sentence, and a stop by himself has none", () => {
  const refused = (why) => saidOf({ state: "refused", why });
  for (const state of ["noFolder", "ofTheProgram", "nothing", "noVersion", "damaged", "newer", "same"]) assert.ok(refused({ state }).length > 10, state);
  for (const state of ["unread", "blocked", "held"]) assert.match(refused({ state, paths: ["а.txt"] }), /а\.txt/);
  for (const what of ["merge", "rebase", "pick", "revert", "bisect", "locked"]) assert.ok(refused({ state: "middle", what }).includes("Git"), what);
  assert.equal(refused({ state: "git", why: "няма Git" }), "няма Git");
  assert.match(refused({ state: "much", bytes: 2 ** 31 }), /2 GB/);
  assert.match(refused({ state: "noRoom", needed: 3 << 20, free: 0 }), /3 MB.*0 MB/);
  assert.match(refused({ state: "half", paths: ["б"], folder: ".desk-versions-1", before: 2 }), /б.*\.desk-versions-1/);
  assert.match(refused({ state: "rest", folders: [".desk-versions-1"] }), /\.desk-versions-1/);
  assert.match(refused({ state: "disk", code: 112 }), /112/);
  assert.ok(refused({ state: "unfinished", what: {} }) && refused({ state: "other", now: {} }));
  assert.equal(refused({ state: "stopped" }), "");
  assert.match(saidOf({ state: "works", sessions: ["Вход"], stopped: [] }), /Вход/);
  const both = saidOf({ state: "works", sessions: ["Вход"], stopped: ["Сайт"] });
  assert.match(both, /Вход.*Изчакай.*Сайт.*Затвори сесията/);
  assert.doesNotMatch(saidOf({ state: "works", sessions: [], stopped: ["Сайт"] }), /Изчакай/);
  assert.match(saidOf({ state: "unsaved", paths: [] }), /не се чете/);
  assert.match(saidOf({ state: "near", project: "Друг" }), /„Друг“/);
  assert.equal(saidOf(troubleOf("Папката я няма.")), "Папката я няма.");
  assert.deepEqual(troubleOf({ state: "busy" }), { state: "busy" });
});

test("of many names six are said, and how many more there are", () => {
  const said = saidOf({ state: "works", sessions: ["1", "2", "3", "4", "5", "6", "7", "8"], stopped: [] });
  assert.ok(said.includes("1, 2, 3, 4, 5, 6 и още 2"), said);
});

test("the list itself can forbid the press: a merge first, then what stands in the way", () => {
  assert.equal(whyNot(list()), "");
  assert.equal(whyNot(list({ git: null })), "");
  assert.match(whyNot(list({ blocked: [left("б", "link")], git: { branch: null, commit: null, middle: "merge" } })), /сливане/);
  assert.match(whyNot(list({ blocked: [left("б", "link")] })), /б/);
  assert.ok(isSame(list()) && !isSame(list({ come: [change("а", null, "1")] })));
});

test("a list of packages is known by its name in any folder", () => {
  const all = ["сайт/package.json", "composer.lock", "my-package.json", "requirements-dev.txt", "Cargo.toml", "go.mod", "а/cargo.toml.md"];
  assert.deepEqual(packagesIn(list({ changed: all.map((path) => change(path, "1", "2")) })), ["сайт/package.json", "composer.lock", "requirements-dev.txt", "Cargo.toml", "go.mod"]);
});

test("sizes, reasons, names and what is compared", () => {
  assert.deepEqual([0, 1, 1 << 20, 1.5 * 2 ** 30].map(sizeOf), ["0 MB", "под 0,1 MB", "1 MB", "1,5 GB"]);
  assert.deepEqual(byReason([left("node_modules", "ignored", true), left(".env", "key")]), [{ why: "key", paths: [".env"] }, { why: "ignored", paths: ["node_modules/"] }]);
  assert.equal(nameOf(about(AT, "работи входът")), "работи входът");
  assert.match(nameOf(about(AT, "")), /1 януари.*15:42/);
  assert.equal(nameOf(about(AT, "", { kind: { is: "before", version: 1, name: "вход" } })), "Преди връщането към „вход“");
  const text = (text) => ({ is: "text", text });
  assert.deepEqual(textsOf({ now: text("а"), then: text("б") }).map((one) => [one.side, one.text]), [["old", "а"], ["new", "б"]]);
  assert.deepEqual(textsOf({ now: { is: "nothing" }, then: text("б") }).map((one) => one.side), ["new"]);
  assert.equal(textsOf({ now: { is: "other" }, then: text("б") }), null);
});

let pages;
before(async () => {
  const files = { "": {
    "./desk.svelte": "export class VersionsDesk { constructor() { return globalThis.deskGiven; } }",
    "../../../../panels/changes/src/Both.svelte": "export default () => {};",
  } };
  pages = await openPages(join(import.meta.dirname, ".."), { files });
});
after(() => pages?.close());

const seen = (more = {}) => ({ listed: { versions: [about(AT, "login works"), about(AT + 1, "", { kind: { is: "before", version: AT, name: "login works" } })], damaged: [5], bytes: 9 << 20 }, stopped: null, trouble: null, settled: null, half: false, busy: false, ofCopies: [], ...more });
const given = (more = {}) => ({ seen: seen(), failed: "", doing: null, step: null, said: null, name: "", done: null, asks: null, to: null, went: null, half: null, unread: { is: false }, read() {}, byNumber: (n) => seen().listed.versions.find((one) => one.number === n), ...more });
const page = (more) => ["the versions", "lib/versions/VersionsPage.svelte", { project: { number: 7, name: "First" }, back: { words: "←", go() {} }, sessions: [{ id: "3", name: "Login" }], give() {} }, given(more)];
const textOf = (html) => html.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ");

test("the page: what is kept, and what was left out of it", async () => {
  const full = page({ done: { done: { number: AT, files: 2, added: 1, left: [left(".env", "key")], perhaps: ["a.ts"], moved: ["b.ts"] }, name: "x" }, asks: { trouble: { state: "refused", why: { state: "unread", paths: ["c.txt"] } }, without: ["c.txt"], much: false } });
  const text = textOf(await pages.draw(full));
  for (const words of ["login works", "214 файла", "Преди връщането към „login works“", "Повредена версия", "ключове и пароли: .env", "Не се отвориха: c.txt", "не резервно копие"]) assert.ok(text.includes(words), `${words}: ${text}`);
  await bothLanguages(pages, [full]);
  const empty = page({ seen: seen({ listed: { versions: [], damaged: [], bytes: 0 }, settled: { how: "finished", version: AT, before: AT + 1, taking: null } }) });
  assert.match(await pages.draw(empty), /Още няма запазена версия/);
  await bothLanguages(pages, [empty]);
});

test("before the press: what disappears is first, and with many files the button says how many", async () => {
  const gone = ["1", "2", "3", "4", "5", "6"].map((n) => change(`gone-${n}.txt`, n, null));
  const to = (more, trouble = null) => page({ to: { about: about(AT, "login works"), list: list(more), terminals: ["Terminal 1"], trouble, isNew: false } });
  const many = to({ gone, changed: [change("package.json", "1", "2")], come: [change("new.txt", null, "1")], branch: "old" });
  const html = await pages.draw(many);
  assert.ok(html.indexOf('data-list="gone"') < html.indexOf('data-list="changed"'));
  const text = textOf(html);
  for (const words of ["Върни файлите, 6 ще изчезнат", "gone-6.txt", "на клон old", "списък с пакети (package.json)", "Terminal 1"]) assert.ok(text.includes(words), `${words}: ${text}`);
  const few = textOf(await pages.draw(to({ gone: gone.slice(0, 5) })));
  assert.ok(few.includes("Върни файлите") && !few.includes("ще изчезнат "), few);
  const held = await pages.draw(to({ gone }, { state: "works", sessions: ["Login"], stopped: [] }));
  assert.ok(!held.includes('data-do="go-back"') && held.includes('data-do="again"'));
  const same = await pages.draw(to({}));
  assert.ok(!same.includes('data-do="go-back"') && !same.includes('data-do="again"'));
  await bothLanguages(pages, [many, to({ gone }, { state: "works", sessions: ["Login"], stopped: [] }), to({})]);
});

test("after a return, in the middle of one, and one that stopped", async () => {
  const went = page({ went: { went: { before: AT + 1, gone: 3, changed: 12, come: 1, rest: true }, name: "login works" } });
  const text = textOf(await pages.draw(went));
  for (const words of ["Променени: 12, изчезнали: 3, появили се: 1", "Отмени връщането", "Кажи на „Login“"]) assert.ok(text.includes(words), `${words}: ${text}`);
  const stopped = page({ seen: seen({ stopped: { version: AT, before: AT + 1, paths: ["a.txt"], commit: true, taking: null }, half: true }) });
  // It cannot even be looked at: he can still say that the files stay.
  const closed = page({ seen: seen({ trouble: { state: "refused", why: { state: "noFolder" } }, half: true }) });
  const shut = await pages.draw(closed);
  for (const act of ["again", "leave"]) assert.ok(shut.includes(`data-do="${act}"`), act);
  assert.ok(!shut.includes('data-do="keep"'));
  const html = await pages.draw(stopped);
  for (const act of ["as-before", "finish", "leave"]) assert.ok(html.includes(`data-do="${act}"`), act);
  assert.ok(!html.includes('data-do="keep"') && !html.includes('data-do="compare"'));
  const taking = page({ seen: seen({ stopped: { version: AT, before: AT + 1, paths: [], commit: false, taking: "pay" }, half: true }) });
  const cut = await pages.draw(taking);
  assert.ok(!cut.includes('data-do="finish"') && cut.includes('data-do="as-before"') && textOf(cut).includes("Вземането от „pay“"));
  const works = page({ doing: "back", step: { packs: false, done: 1 << 20, all: 2 << 20 } });
  assert.match(textOf(await pages.draw(works)), /Не затваряй програмата/);
  await bothLanguages(pages, [went, stopped, closed, taking, works, page({ doing: "keep" })]);
});

test("what a copy needs is not among the versions, and what none knows can only be deleted", async () => {
  const of = (number, is) => about(number, "", { kind: { is, name: "pay" } });
  const all = page({ seen: seen({ listed: { versions: [of(1, "forCopy"), of(2, "fromCopy"), of(3, "fromCopy"), about(4, "", { kind: { is: "beforeTaking", version: 2, name: "pay" } })], damaged: [], bytes: 1 }, ofCopies: [1, 2] }) });
  const html = await pages.draw(all);
  const rows = html.split("data-version=").slice(1);
  assert.deepEqual(rows.map((row) => [row[1], row.includes('data-do="compare"'), row.includes('data-do="remove"')]), [["3", false, true], ["4", true, true]]);
  await bothLanguages(pages, [all]);
});

/** The desk of the page itself. `says`: what each command of the window answers; a function may throw. */
async function deskOf(says, kept = new Map()) {
  const store = { getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => void kept.set(k, v), removeItem: (k) => void kept.delete(k) };
  Object.defineProperty(globalThis, "localStorage", { value: store, configurable: true, writable: true });
  const asked = [];
  const invoke = async (what, given) => (asked.push([what, given]), typeof says[what] === "function" ? says[what](given) : says[what]);
  globalThis.window = { __TAURI_INTERNALS__: { invoke, transformCallback: () => 1 } };
  const { VersionsDesk } = await pages.load("lib/versions/desk.svelte.ts");
  const desk = new VersionsDesk(7);
  await desk.read();
  return { desk, asked, kept };
}
const throws = (trouble) => () => { throw trouble; };
const GONE = list({ gone: [change("a.txt", "1", null)] });
const COMPARED = { compared: GONE, terminals: [], trouble: null };

test("a list that was just drawn takes no press for a second, the new one after a change too", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const { desk } = await deskOf({ versions_of: seen(), compare_version: COMPARED, go_back_to_version: { is: "other", compared: { ...GONE, number: 2 } } });
  assert.equal(desk.unread.is, false);
  await desk.compare(desk.byNumber(AT));
  assert.equal(desk.unread.is, true);
  t.mock.timers.tick(999);
  assert.equal(desk.unread.is, true);
  t.mock.timers.tick(1);
  assert.equal(desk.unread.is, false);
  await desk.goBack();
  assert.deepEqual([desk.to.isNew, desk.to.list.number, desk.unread.is], [true, 2, true]);
  t.mock.timers.tick(1000);
  const button = async (unread) => /<button[^>]*data-do="go-back"[^>]*>/.exec(await pages.draw(page({ to: { about: about(AT, "x"), list: GONE, terminals: [], trouble: null, isNew: true }, unread })))[0];
  assert.match(await button({ is: true }), /disabled/);
  assert.doesNotMatch(await button({ is: false }), /disabled/);
});

test("a stopped return stays said until one has ended, after a new start too", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  let now = seen({ stopped: { version: AT, before: AT + 1, paths: [], commit: false }, half: true });
  const says = { versions_of: () => now, leave_version: () => void (now = seen()), compare_version: COMPARED, go_back_to_version: { is: "went", went: { before: 9, gone: 1, changed: 0, come: 0, rest: false } } };
  const { desk, kept } = await deskOf(says);
  assert.equal(desk.half, null, "the question itself stands there");
  await desk.leave(AT + 1);
  assert.equal(desk.to.about.number, AT + 1);
  const both = (one) => one.half && one.half.map((version) => version.number);
  assert.deepEqual(both(desk), [AT + 1, AT]);
  desk.to = null;
  assert.deepEqual(both(desk), [AT + 1, AT], "after „Откажи се“");
  const again = (await deskOf(says, kept)).desk;
  assert.deepEqual(both(again), [AT + 1, AT], "after a new start");
  await again.compare(again.byNumber(AT));
  await again.goBack();
  assert.deepEqual([again.half, kept.size], [null, 0]);

  // A comparison that does not go leaves it said too; one that finds the files whole ends it.
  now = seen({ stopped: { version: AT, before: AT + 1, paths: [], commit: false }, half: true });
  const other = (await deskOf({ ...says, compare_version: throws({ state: "works", sessions: ["a"], stopped: [] }) }, kept)).desk;
  await other.leave(AT);
  assert.deepEqual([both(other), other.to], [[AT + 1, AT], null]);
  const whole = (await deskOf({ ...says, compare_version: { ...COMPARED, compared: list() } }, kept)).desk;
  await whole.compare(whole.byNumber(AT + 1));
  assert.deepEqual([whole.half, kept.size], [null, 0]);

  // The start of the program ended one: the files are whole. What it took back is half as before.
  const note = () => new Map([["versions-half-7", JSON.stringify({ version: AT, before: AT + 1 })]]);
  for (const [how, taking, is] of [["finished", null, null], ["takenBack", null, [AT + 1, AT]], ["finished", "pay", [AT + 1, AT]]])
    assert.deepEqual(both((await deskOf({ versions_of: seen({ settled: { how, version: 1, before: 2, taking } }) }, note())).desk), is, `${how} ${taking}`);
  // With one of the two removed the other is still named.
  const left = seen().listed.versions.filter((one) => one.number === AT);
  assert.deepEqual(both((await deskOf({ versions_of: seen({ listed: { ...seen().listed, versions: left } }) }, note())).desk), [AT]);

  // It is written before the plan goes, and taken back when the plan stays.
  now = seen({ stopped: { version: AT, before: AT + 1, paths: [], commit: false }, half: true });
  let then;
  const early = await deskOf({ ...says, leave_version: () => void (then = early.kept.size) });
  await early.desk.leave(AT);
  assert.equal(then, 1);
  const no = await deskOf({ ...says, leave_version: throws({ state: "busy" }) });
  await no.desk.leave(AT);
  assert.deepEqual([no.kept.size, no.desk.to], [0, null]);

  // Nobody goes back to what was taken from a copy: only the version before it is named.
  now = seen({ stopped: { version: AT, before: AT + 1, paths: [], commit: false, taking: "pay" }, half: true });
  const taken = (await deskOf(says)).desk;
  await taken.leave(AT + 1);
  assert.deepEqual(both(taken), [AT + 1]);

  // „Остави ги, както са“ is his choice, and something else in that place is nothing.
  now = seen({ stopped: { version: AT, before: AT + 1, paths: [], commit: false }, half: true });
  const lets = (await deskOf(says, kept)).desk;
  await lets.leave(null);
  assert.deepEqual([lets.half, kept.size], [null, 0]);
  assert.equal((await deskOf(says, new Map([["versions-half-7", "{"]]))).desk.half, null);
});

test("a list that is over offers only a new look, and a return that stopped has no list beside it", async () => {
  const press = async (trouble) => {
    const { desk } = await deskOf({ versions_of: seen(), compare_version: COMPARED, go_back_to_version: throws(trouble) });
    await desk.compare(desk.byNumber(AT));
    await desk.goBack();
    return desk;
  };
  const old = await press({ state: "notRead" });
  assert.deepEqual([old.to.trouble, old.said], [{ state: "notRead" }, null]);
  const html = await pages.draw(page({ to: old.to }));
  assert.ok(html.includes('data-do="again"') && !html.includes('data-do="go-back"'));
  const half = await press({ state: "refused", why: { state: "half", paths: ["a"], folder: ".desk-versions-1", before: 2 } });
  assert.deepEqual([half.to, half.said.bad], [null, true]);
  const held = await press({ state: "refused", why: { state: "held", paths: ["a"] } });
  assert.equal(held.to.trouble, null);
});

test("work of another page is said, with a way to look again", async () => {
  const [busy, one, half] = [page({ seen: seen({ busy: true }) }), page({ half: [about(AT + 1, "before")] }), page({ half: [about(AT + 1, "before"), about(AT, "login works")] })];
  assert.match(await pages.draw(busy), /data-what="busy".*data-do="again"/);
  assert.match(textOf(await pages.draw(half)), /прекъснатото връщане.*„before“ или „login works“/);
  assert.match(textOf(await pages.draw(one)), /върни се към „before“/);
  await bothLanguages(pages, [busy, one, half]);
});
