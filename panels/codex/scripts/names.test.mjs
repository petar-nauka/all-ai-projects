// The names of files in the line for writing, and what the page says in words of its own:
// `npm run test:names`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { after, again, endOf, outside, slashed, sought, withName } from "../../talk/src/names.ts";
import { askedFor } from "../../talk/src/words.ts";
import { aboutWho, decidedOf, getsOf, gotOf, limitsLine, rulesOf } from "../src/words.ts";

const name = (at, name, path = name) => ({ at, name, path, whole: `C:\\п\\${path}` });
const places = (names) => names.map((one) => [one.at, endOf(one)]);
/** What a change does, with the parts that go too taken out as the line does it. */
function change(old, now, caret, names, from) {
  let { names: kept, rests } = after(old, now, caret, names, from);
  let text = now;
  for (const [a, b] of rests) {
    const next = text.slice(0, a) + text.slice(b);
    kept = after(text, next, a, kept).names;
    text = next;
  }
  for (const one of kept) assert.equal(text.slice(one.at, endOf(one)), `@${one.name}`);
  return [text, places(kept)];
}

const LINE = "виж @а б.md и @в.md сега";
const NAMES = [name(4, "а б.md"), name(14, "в.md")];

test("what is typed beside a name moves it and leaves it whole", () => {
  assert.deepEqual(change(LINE, `я ${LINE}`, 2, NAMES), [`я ${LINE}`, [[6, 13], [16, 21]]]);
  assert.deepEqual(change(LINE, `${LINE}!`, 25, NAMES), [`${LINE}!`, [[4, 11], [14, 19]]]);
  assert.deepEqual(change(LINE, "виж @а б.md, и @в.md сега", 12, NAMES), ["виж @а б.md, и @в.md сега", [[4, 11], [15, 20]]]);
  // The same sign before a name as its own first one.
  assert.deepEqual(change("@в.md", "@@в.md", 1, [name(0, "в.md")]), ["@@в.md", [[1, 6]]]);
});

test("a name of which a part is deleted goes whole", () => {
  assert.deepEqual(change(LINE, "виж @а б.m и @в.md сега", 10, NAMES), ["виж  и @в.md сега", [[7, 12]]]);
  assert.deepEqual(change(LINE, "виж а б.md и @в.md сега", 4, NAMES), ["виж  и @в.md сега", [[7, 12]]]);
  // From inside the first to inside the second.
  assert.deepEqual(change(LINE, "виж @аmd сега", 6, NAMES), ["виж  сега", []]);
  assert.deepEqual(change(LINE, "виж @аХmd сега", 7, NAMES, 6), ["виж Х сега", []]);
  assert.deepEqual(change(LINE, "", 0, NAMES), ["", []]);
});

test("a name that is replaced leaves what was typed in its place", () => {
  assert.deepEqual(change("@в.md", "@", 1, [name(0, "в.md")], 0), ["@", []]);
  assert.deepEqual(change("@в.md", "@в", 2, [name(0, "в.md")], 0), ["@в", []]);
  // Something written inside makes it a text.
  assert.deepEqual(change("@в.md", "@вЯ.md", 3, [name(0, "в.md")]), ["@вЯ.md", []]);
});

test("an undo brings a name back", () => {
  assert.deepEqual(places(again(LINE, [], NAMES)), [[4, 11], [14, 19]]);
  assert.deepEqual(places(again(LINE, [NAMES[1]], NAMES)), [[4, 11], [14, 19]]);
  assert.deepEqual(again("поща az@в.md", [], NAMES), []);
  // The longer name of two that begin alike.
  assert.equal(again("@a.md.bak", [], [name(0, "a.md"), name(0, "a.md.bak")])[0].name, "a.md.bak");
});

test("a file that is given stands at the caret, and nothing that was typed goes", () => {
  const file = (path, name = path.split("/").at(-1)) => ({ name, path, whole: `C:\\п\\${path}` });
  /** What stands there, the caret as `|`, and the names as they are found in the text. */
  const put = (text, names, one) => {
    const at = text.indexOf("|");
    const { text: now, names: all, caret } = withName(text.replace("|", ""), names, at, one);
    for (const n of all) assert.equal(now.slice(n.at, endOf(n)), `@${n.name}`);
    return [`${now.slice(0, caret)}|${now.slice(caret)}`, all.map((n) => n.path)];
  };
  assert.deepEqual(put("|", [], file("а б.md")), ["@а б.md |", ["а б.md"]]);
  assert.deepEqual(put("виж |", [], file("а.md")), ["виж @а.md |", ["а.md"]]);
  assert.deepEqual(put("виж|", [], file("а.md")), ["виж @а.md |", ["а.md"]]);
  assert.deepEqual(put("виж| сега", [], file("а.md")), ["виж @а.md| сега", ["а.md"]]);
  assert.deepEqual(put("виж (|", [], file("а.md")), ["виж (@а.md |", ["а.md"]]);
  assert.deepEqual(put("ред\n|\nред", [], file("а.md")), ["ред\n@а.md|\nред", ["а.md"]]);
  // Between two others, and right behind one.
  assert.deepEqual(put("виж @а б.md |и @в.md сега", NAMES, file("г.md")), ["виж @а б.md @г.md |и @в.md сега", ["а б.md", "г.md", "в.md"]]);
  assert.deepEqual(put("виж @а б.md| и @в.md сега", NAMES, file("г.md")), ["виж @а б.md @г.md| и @в.md сега", ["а б.md", "г.md", "в.md"]]);
  assert.deepEqual(put("|@в.md", [name(0, "в.md")], file("г.md")), ["@г.md |@в.md", ["г.md", "в.md"]]);
  // Of two with one name the second is told by its folder; the same file twice is no other.
  assert.deepEqual(put("@в.md |", [name(0, "в.md")], file("под/в.md")), ["@в.md @под/в.md |", ["в.md", "под/в.md"]]);
  assert.deepEqual(put("@в.md |", [name(0, "в.md")], file("в.md")), ["@в.md @в.md |", ["в.md", "в.md"]]);
});

test("the caret goes round a name", () => {
  assert.equal(outside(5, 4, NAMES), 11);
  assert.equal(outside(10, 11, NAMES), 4);
  assert.equal(outside(5, 5, NAMES), 4);
  assert.equal(outside(4, 0, NAMES), 4);
  assert.equal(outside(11, 0, NAMES), 11);
});

test("a file is looked for only after an @ that begins a word", () => {
  assert.deepEqual(sought("виж @бел", 8, []), { at: 4, letters: "бел" });
  assert.deepEqual(sought("@", 1, []), { at: 0, letters: "" });
  assert.deepEqual(sought("(@под/б", 7, []), { at: 1, letters: "под/б" });
  assert.equal(sought("az@example.com", 14, []), null);
  assert.equal(sought("виж @бел и", 10, []), null);
  assert.equal(sought(LINE, 11, NAMES), null);
});

test("a list opens at a / only while nothing else stands in the line", () => {
  assert.deepEqual(["/", "/мо", "/mcp:one", "", "виж /", " /", "/мо ", "/а б", "/а\nб"].map(slashed), ["", "мо", "mcp:one", null, null, null, null, null, null]);
});

test("Codex is given the path of a file, and the page says so", () => {
  assert.equal(getsOf(1), "Codex получава този път, а не съдържанието. Ако му потрябва, сам отваря файла.");
  assert.equal(getsOf(2), "Codex получава тези пътища, а не съдържанието. Ако му потрябва, сам отваря файла.");
});

const at = Date.UTC(2026, 11, 27, 12) / 1000;
const window = (usedPercent, minutes = 300, resetsAt = at + 9000) => ({ usedPercent, minutes, resetsAt, at });
const limit = (more = {}) => ({ id: "codex", name: null, primary: null, secondary: null, own: null, credits: null, reached: null, spendingReached: null, ...more });
const said = (all, more = {}) => limitsLine({ all, none: false, why: null, ...more });

test("the line of the limits says what Codex gave and reckons nothing", () => {
  const both = said([limit({ primary: window(37), secondary: window(12, 10_080) })]);
  assert.match(both.text, /^Използвано от лимита: 37% за 5 часа \(отначало нд 27\.12, \d\d:30\) · 12% за седмица \(отначало .*\) · прочетено нд 27\.12, \d\d:00$/);
  assert.equal(both.mark, "");
  assert.doesNotMatch(both.text, /63|88/);
  assert.match(said([limit({ primary: window(5, null, null) })]).text, /5% за срок, който Codex не каза \(Codex не каза кога започва отначало\)/);
  assert.match(said([limit({ primary: window(5, 1440) })]).text, /5% за 1 ден /);
  // Two numbers of two times: the line says the older one, so that nothing looks newer than it is.
  const older = { ...window(12, 10_080), at: at - 7200 };
  assert.match(said([limit({ primary: window(5), secondary: older })]).text, /прочетено нд 27\.12, \d\d:00$/);
  assert.notEqual(said([limit({ primary: window(5), secondary: older })]).text.slice(-5), both.text.slice(-5));
  assert.match(said([limit({ primary: window(5) })], { why: "x" }).text, /последното четене не успя$/);
});

test("the line is marked from 75% on", () => {
  const marks = [74, 75, 99, 100].map((used) => said([limit({ primary: window(used) })]).mark);
  assert.deepEqual(marks, ["", "little", "little", "reached"]);
  assert.equal(said([limit({ primary: window(1), secondary: window(80, 10_080) })]).mark, "little");
  assert.equal(said([limit({ primary: window(1), reached: "rate_limit_reached" })]).mark, "reached");
  const own = { used: "9", limit: "10", unit: "usd", remainingPercent: 10, resetsAt: at, at };
  assert.match(said([limit({ own })]).text, /^Остава малко\. .*лично 9 от 10 щатски долара, остават 10%/);
  assert.equal(said([limit({ own: { ...own, limit: "unlimited", remainingPercent: 0 } })]).mark, "");
  // Another limit is in the line only when little of it is left.
  const other = (used) => limit({ id: "mini", name: "Mini", primary: window(used) });
  assert.doesNotMatch(said([limit({ primary: window(1) }), other(50)]).text, /Mini/);
  assert.match(said([limit({ primary: window(1) }), other(90)]).text, /Mini: 90%/);
});

test("no limit and no answer are two things", () => {
  assert.equal(said([], { none: true }).text, "За този акаунт Codex не дава лимит.");
  assert.equal(said([], { why: "x" }).text, "Codex не каза колко от лимита е използвано.");
});

test("red is only for a protection that lets through more than was asked", () => {
  const files = (type, sandboxAsked = null) => rulesOf({ reviewer: "person", sandbox: { type }, sandboxAsked });
  const [read, write, none] = ["readOnly", "workspaceWrite", "dangerFullAccess"];
  const usual = files(read, write);
  assert.deepEqual([usual.who, usual.wide, usual.files, usual.asked], ["person", false, "само четене", "Поискано беше: запис в папката на проекта."]);
  assert.deepEqual([files(write, write), files(write)].map((r) => [r.wide, r.asked]), [[false, ""], [false, ""]]);
  assert.deepEqual([files(write, read), files(none, none), files(none), files("moon", write)].map((r) => r.wide), [true, true, true, true]);
  assert.equal(files("moon").files, "moon");
  assert.equal(rulesOf({ reviewer: "auto", sandbox: { type: read }, sandboxAsked: null }).who, "other");
});

test("what „ти“ means follows the sandbox that Codex says", () => {
  const about = (sandbox, approves) => aboutWho("person", { conversation: { sandbox }, approves });
  const usual = "Codex те пита преди всяка команда и промяна, която не е само четене.";
  assert.deepEqual([aboutWho("person", null), about({ type: "readOnly", networkAccess: false }), about({ type: "dangerFullAccess" }, "all")], [usual, usual, usual]);
  assert.match(about({ type: "workspaceWrite", networkAccess: false }), /^Codex чете, променя файлове и пуска команди в папката на проекта, без да пита\. За друго/);
  assert.match(about({ type: "workspaceWrite", networkAccess: true }), /без да пита, и има достъп до интернет/);
  assert.match(about({ type: "readOnly", networkAccess: true }), /^Codex чете и има достъп до интернет, без да пита/);
  assert.equal(aboutWho("all", { conversation: { sandbox: { type: "workspaceWrite" } } }), "Codex не пита никого.");
});

test("a decision of Codex says whether the thing was done", () => {
  const said = (how, what = "command") => decidedOf({ what, how, about: "del", why: null });
  assert.deepEqual(said("approved"), { head: "Codex сам разреши команда:", allowed: true });
  assert.deepEqual(["denied", "timedOut", "aborted", "moon"].map((how) => [said(how).allowed, said(how).head.endsWith("не е изпълнено:")]), Array(4).fill([false, true]));
  assert.equal(said("approved", "moon").head, "Codex сам разреши moon:");
  const got = { reviewer: "person", approvals: { granular: {} }, sandbox: "readOnly" };
  assert.equal(gotOf(got), 'разрешава ти; кога пита: {"granular":{}}; файлове: само четене');
});

test("what was asked for is said in words, and what has none is not hidden", () => {
  const rights = (permissions) => askedFor({ what: "permissions", permissions, changes: [] }, "Codex")[1];
  assert.equal(rights({ network: { enabled: true }, fileSystem: { write: ["C:\\Друга"], read: null } }), "достъп до мрежата; запис в: C:\\Друга");
  assert.equal(rights({ network: { enabled: true }, moon: { phase: 1 } }), "достъп до мрежата; друго, което няма име тук");
  assert.equal(rights({}), "друго, което няма име тук");
  assert.deepEqual(askedFor({ what: "moon", changes: [] }, "Codex"), ["нещо, което този прозорец не познава", "moon"]);
});
