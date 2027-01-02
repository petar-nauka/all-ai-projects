// What is said and shown for a file, without a page. The panel imports without the end of the
// name, as its window does; Node wants it.
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import test from "node:test";

registerHooks({
  resolve: (name, context, next) => next(name === "./words" ? "./words.ts" : name, context),
});
const { groups, opens, parted, shown } = await import("../src/shown.ts");
const { ends, endsToo, W } = await import("../src/words.ts");

const file = (kind, more = {}) => ({ path: "а.md", was: null, kind, taken: "no", secret: false, folder: false, filtered: false, ...more });
const text = (all, ends = "lf", bom = false) => ({ is: "text", text: all, bom, ends });
const none = { is: "none" };

test("a changed file has two texts, a new and a deleted one", () => {
  const two = shown(file("changed"), { old: text("1\n"), new: text("2\n"), same: null });
  assert.deepEqual(two.texts, [{ side: "old", label: W.old, text: "1\n" }, { side: "new", label: W.now, text: "2\n" }]);
  assert.equal(two.notes.length, 1);
  assert.deepEqual(shown(file("deleted"), { old: text("1\n"), new: none, same: null }).texts, [{ side: "old", label: W.old, text: "1\n" }]);
  assert.deepEqual(shown(file("new"), { old: none, new: text("2\n"), same: null }).texts, [{ side: "new", label: W.now, text: "2\n" }]);
});

test("when no line differs it is said what does, and one text is shown", () => {
  const same = (f, old, now, how) => {
    const { notes, texts } = shown(f, { old, new: now, same: how });
    assert.equal(texts.length, 1);
    return notes.at(-1);
  };
  const [a, crlf] = [text("а\n"), text("а\r\n", "crLf")];
  assert.equal(same(file("changed"), a, crlf, "ends"), ends("lf", "crLf"));
  assert.match(ends("lf", "crLf"), /само краищата.*LF.*CRLF/);
  assert.equal(same(file("changed"), a, text("а\n", "lf", true), "bom"), W.same.bomAdded);
  assert.equal(same(file("renamed", { was: "б.md" }), a, a, "whole"), W.same.name);
  assert.equal(same(file("changed"), a, a, "whole"), W.same.other);
  assert.equal(same(file("changed", { taken: "part" }), a, a, "whole"), W.same.taken);
});

test("other ends beside other lines are a note", () => {
  const notes = (a, b) => shown(file("changed"), { old: a, new: b, same: null }).notes;
  assert.equal(notes(text("а\n"), text("б\r\n", "crLf"))[1], endsToo("lf", "crLf"));
  assert.equal(notes(text("а", "none"), text("б\r\n", "crLf")).length, 1);
});

test("what is not shown has its reason, once when it is one", () => {
  const secret = { is: "secret" };
  const hidden = shown(file("changed", { secret: true }), { old: secret, new: secret, same: null });
  assert.deepEqual(hidden.texts, []);
  assert.equal(hidden.notes.length, 2);
  const grown = shown(file("changed"), { old: text("1\n"), new: { is: "tooLarge", size: 6.5 * 1024 * 1024 }, same: null });
  assert.deepEqual(grown.texts, [{ side: "old", label: W.old, text: "1\n" }]);
  assert.match(grown.notes[1], /На диска сега: Голям е 6,5 MB/);
  assert.deepEqual(shown(file("deleted"), { old: none, new: none, same: null }).notes[1], W.nowhere);
  assert.equal(shown(file("changed", { filtered: true }), { old: text("1"), new: text("2"), same: null }).notes.at(-1), W.filtered);
});

test("only what can be opened is offered", () => {
  const now = (is) => ({ old: none, new: { is }, same: null });
  assert.ok(opens(file("changed"), now("text")) && opens(file("new"), now("notText")));
  for (const f of [file("deleted"), file("new", { secret: true }), file("new", { folder: true })]) assert.ok(!opens(f, now("text")));
  for (const is of ["none", "outside", "folder", "secret"]) assert.ok(!opens(file("changed"), now(is)), is);
});

test("the list goes by kind, with the whole number of each", () => {
  const all = groups([file("new"), file("conflict"), file("changed")], { new: 700, conflict: 1, changed: 1 });
  assert.deepEqual(all.map((g) => [g.kind, g.count, g.files.length]), [["conflict", 1, 1], ["changed", 1, 1], ["new", 700, 1]]);
  assert.deepEqual([parted("а/б/в.md"), parted("в.md")], [["а/б/", "в.md"], ["", "в.md"]]);
  assert.deepEqual([W.differ(1), W.differ(2)], ["1 файл е различен", "2 файла са различни"]);
});
