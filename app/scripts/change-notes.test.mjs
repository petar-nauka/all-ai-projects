// The notes on lines in „Промени“: where they stand, what goes to a session, and that none is lost:
// node --test scripts/change-notes.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, test } from "node:test";
import * as commands from "@codemirror/commands";
import * as merge from "@codemirror/merge";
import * as state from "@codemirror/state";
import * as view from "@codemirror/view";
import { bothLanguages, buttonsOf, inLanguage, openPages } from "../../panels/overview/scripts/pages.mjs";

// The panels have no packages of their own in a copy of the program: those of the window, the same ones as here.
globalThis.editorParts = { commands, merge, state, view };
const files = { "": Object.fromEntries(Object.entries(globalThis.editorParts).map(([name, all]) => [`@codemirror/${name}`, `export const { ${Object.keys(all).filter((one) => one !== "default").join(", ")} } = globalThis.editorParts.${name};`])) };
let pages, n, lines, ChangeNotes, holdsKeys, kindOf;
before(async () => {
  pages = await openPages(join(import.meta.dirname, ".."), { files });
  n = await pages.load("../../panels/changes/src/notes.ts");
  lines = await pages.load("../../panels/changes/src/lines.ts");
  ({ ChangeNotes } = await pages.load("../../panels/changes/src/notes.svelte.ts"));
  ({ holdsKeys, kindOf } = await pages.load("../../panels/files/src/holdsKeys.ts"));
});
after(async () => {
  await pages?.close();
  delete globalThis.editorParts;
});

const text = (all) => ({ is: "text", text: all, bom: false, ends: "lf" });
const texts = (old, now) => ({ old: text(old), new: text(now), same: null });
const place = (more = {}) => ({ path: "src/cart.ts", side: "new", from: 2, lines: ["two"], before: "one", after: null, removed: false, ...more });
const note = (number, more = {}) => ({ number, project: 1, text: `n${number}`, sent: null, ...place(), ...more });

test("a note stands where its words are, and is never put on other lines by itself", () => {
  const where = (now, more) => n.whereNow(place(more), texts("one\ntwo", now));
  assert.deepEqual(where("one\ntwo\nthree"), { is: "here" }, "only the line after it is another");
  assert.deepEqual(where("one\r\ntwo\r\nthree"), { is: "here" });
  assert.deepEqual(where("zero\none\ntwo"), { is: "moved", from: 3 });
  assert.deepEqual(where("two\none\ntwo\n"), { is: "changed" }, "in two places nobody knows which");
  assert.deepEqual(where("two\n\none\ntwo"), { is: "moved", from: 4 }, "the lines beside it tell which");
  const end = { from: 3, lines: ["}"], before: "  x", after: "b {" };
  assert.deepEqual(where("a {\n  x\n}\nb {\n  y\n}", end), { is: "here" });
  assert.deepEqual(where("n {\n  z\n}\na {\n  x\n}\nb {\n  y\n}", end), { is: "moved", from: 6 }, "the same sign on the same line, and of another block");
  assert.deepEqual(where("n {\n  z\n}\na {\n  2\n}\nb {\n  y\n}", end), { is: "changed" });
  assert.deepEqual(where("b {\n  y\n}", end), { is: "moved", from: 3 }, "the block was taken out, and the line of another has its number");
  assert.deepEqual(where("b {\n  y\n", { ...end, lines: [""] }), { is: "changed" }, "an empty line says nothing");
  assert.deepEqual(where("one\n2"), { is: "changed" });
  assert.deepEqual(where("one"), { is: "changed" }, "the file is shorter now");
  assert.deepEqual(where("one\nx\n\n", { lines: [""] }), { is: "changed" }, "an empty line is not looked for");
  assert.deepEqual(where("one", { side: "old" }), { is: "here" });
  for (const is of ["gone", "unread"]) assert.deepEqual(n.whereNow(place(), is), { is });
  const sides = (now) => n.whereNow(place(), { old: text("one\ntwo"), new: now, same: null });
  assert.deepEqual([sides({ is: "none" }), sides({ is: "tooLarge", size: 1 }), sides({ is: "notText" })], [{ is: "changed" }, { is: "unread" }, { is: "unread" }]);
});

test("the text for a session has the file, the lines, their words and the note, in both languages", async () => {
  const all = [
    note(1, { path: "b.md", from: 3, lines: ["a", "b"], text: " на български \n" }),
    note(2, { side: "old", removed: true, lines: ["gone\u001b[201~"], text: "върни го" }),
    note(3, { from: 9, text: "и тук" }),
  ];
  const where = (one) => (one.number === 3 ? { is: "moved", from: 12 } : { is: "here" });
  const { parts, ...rest } = n.textFor(all, where);
  assert.deepEqual([...parts].map(([one, part]) => [one.number, part.split("\n")[0]]), [[1, "Файл: b.md"], [2, "Файл: src/cart.ts"], [3, "Файл: src/cart.ts"]]);
  assert.deepEqual(rest, {
    text: [
      "Бележки към промените в проекта: 3",
      "1. Файл: b.md\nНа диска: редове 3–4\n> a\n> b\nБележка: на български",
      "2. Файл: src/cart.ts\nМахнато от последния commit: ред 2\n> gone[201~\nБележка: върни го",
      "3. Файл: src/cart.ts\nНа диска: ред 9\nФайлът е променен след бележката. Същите думи сега са на ред 12.\n> two\nБележка: и тук",
    ].join("\n\n"),
    dropped: 1,
  });
  const english = (await inLanguage("en", () => n.textFor([note(1)], () => ({ is: "changed" })))).text;
  assert.equal(english, "A note on the changes in the project\n\n1. File: src/cart.ts\nOn the disk: line 2\nThe file has changed since the note. These words are no longer in this place.\n> two\nNote: n1");
});

const made = (kept = []) => {
  const disk = { now: kept, why: "" };
  const notes = new ChangeNotes(async (list) => {
    disk.asked?.();
    await new Promise((r) => setTimeout(r));
    if (disk.why) throw new Error(disk.why);
    disk.now = structuredClone(list);
  });
  notes.take(kept, "");
  return { notes, disk };
};
const begun = (more) => ({ ...place(more), number: null, text: "" });

test("a note is on the disk before it is seen, is changed and removed, and of another project nothing is touched", async () => {
  const { notes, disk } = made([note(4, { project: 2 })]);
  await notes.begin(1, begun());
  await assert.rejects(notes.save(1), /Напиши бележката/);
  notes.type(1, "на български");
  await notes.save(1);
  assert.deepEqual(disk.now, [note(4, { project: 2 }), note(5, { text: "на български" })]);
  assert.deepEqual([notes.all, notes.drafts.size], [disk.now, 0]);

  await notes.begin(1, { ...notes.of(1)[0] });
  notes.type(1, "на английски");
  await notes.save(1);
  assert.deepEqual(disk.now.map((one) => one.text), ["n4", "на английски"]);
  await notes.remove(5);
  assert.deepEqual(disk.now, [note(4, { project: 2 })]);
  await notes.forget(2);
  assert.deepEqual(disk.now, []);
});

test("when the disk refuses, what was typed stays in the field and the old notes stay", async () => {
  const { notes, disk } = made([note(1)]);
  await notes.begin(1, begun({ from: 7 }));
  notes.type(1, "важно");
  disk.why = "пълен диск";
  await assert.rejects(notes.save(1), /пълен диск/);
  assert.equal(notes.drafts.get(1).text, "важно");
  await assert.rejects(notes.begin(1, begun({ from: 9 })), /пълен диск/);
  assert.equal(notes.drafts.get(1).from, 7, "another one does not take its place");
  assert.deepEqual(notes.all, [note(1)]);
  disk.why = "";
  await notes.begin(1, begun({ from: 9 }));
  assert.deepEqual([disk.now.at(-1).text, notes.drafts.get(1).from], ["важно", 9], "the one before it is saved");
});

test("what is typed while the disk answers is not lost", async () => {
  const { notes, disk } = made();
  await notes.begin(1, begun());
  notes.type(1, "ед");
  disk.asked = () => notes.type(1, "едно");
  await notes.save(1);
  disk.asked = null;
  assert.deepEqual([disk.now.map((one) => one.text), notes.drafts.get(1)?.text], [["ед"], "едно"]);
  await notes.save(1);
  assert.deepEqual(disk.now.map((one) => one.text), ["едно"]);
});

test("a second saving, or another note at once, does not put the first one twice", async () => {
  const { notes, disk } = made();
  await notes.begin(1, begun());
  notes.type(1, "first");
  const saving = notes.save(1);
  await Promise.all([saving, notes.save(1), notes.begin(1, begun({ from: 9 }))]);
  assert.deepEqual([disk.now.map((one) => [one.number, one.text]), notes.drafts.get(1).from], [[[1, "first"]], 9]);
});

test("one that is being changed while the sent ones are taken away is not lost", async () => {
  const { notes, disk } = made([note(1, { sent: { to: "x", at: 1 } }), note(2)]);
  await notes.begin(1, { ...notes.of(1)[0] });
  notes.type(1, "нови думи");
  await notes.removeSent(1);
  await notes.save(1);
  assert.deepEqual(disk.now.map((one) => [one.number, one.text, one.sent]), [[2, "n2", null], [3, "нови думи", null]]);
});

test("nothing is written before what was kept has been read", async () => {
  const disk = [];
  const notes = new ChangeNotes(async (list) => void disk.push(list.map((one) => one.number)));
  await notes.begin(1, begun());
  notes.type(1, "бърз");
  const saving = notes.save(1);
  await new Promise((r) => setTimeout(r, 20));
  assert.deepEqual(disk, []);
  notes.take([note(1), note(2)], "");
  await saving;
  assert.deepEqual(disk, [[1, 2, 3]]);
});

test("a note that he took out of the text before the press has not gone", () => {
  const went = (all, change) => {
    const { text, parts } = n.textFor(all, () => ({ is: "here" }));
    return n.wentWith(parts, change(text)).map((one) => one.number);
  };
  const first = (text) => text.slice(0, text.indexOf("2. Файл"));
  const second = (text) => text.replace(/1\. Файл[^]*(?=2\. Файл)/, "");
  const two = [note(1, { text: "първа" }), note(2, { text: "втора" })];
  assert.deepEqual([went(two, (text) => text), went(two, first), went(two, (text) => `Моля: ${text}\n\nБлагодаря.`)], [[1, 2], [1], [1, 2]]);
  const same = [note(1, { text: "на български" }), note(2, { from: 7, text: "на български" })];
  assert.deepEqual([went(same, first), went(same, second)], [[1], [2]], "the same words on two lines");
  const longer = [note(1, { text: "махни" }), note(2, { text: "махни и това" }), note(3, { text: "махни\n\nи другото" })];
  assert.deepEqual([went(longer, (text) => text), went(longer, second)], [[1, 2, 3], [2, 3]], "one is the beginning of another");
  const twice = [note(1, { text: "ей" }), note(2, { text: "ей" })];
  assert.equal(went(twice, first).length, 1, "the same note twice on one line");
  assert.deepEqual(went(two, (text) => text.replace("> two", "> друго")), [2], "its lines were changed: not surely sent");
});

test("those that went are marked and taken away in one press; one that was changed meanwhile has not gone", async () => {
  const { notes, disk } = made([note(1), note(2), note(3, { project: 2, sent: { to: "x", at: 1 } })]);
  const went = notes.of(1);
  await notes.begin(1, { ...note(2) });
  notes.type(1, "друго");
  await notes.save(1);
  await notes.went(went, "Кошница", 5);
  assert.deepEqual(disk.now.map((one) => one.sent), [{ to: "Кошница", at: 5 }, null, { to: "x", at: 1 }]);
  await notes.begin(1, { ...notes.of(1)[0] });
  await notes.save(1);
  assert.ok(notes.of(1)[0].sent, "saved as it was it is still the one that went");
  await notes.removeSent(1);
  assert.deepEqual(disk.now.map((one) => one.number), [2, 3]);
});

test("a file that does not open is not written over", async () => {
  const { notes, disk } = made();
  notes.take([], "Файлът е повреден.");
  await notes.begin(1, begun());
  notes.type(1, "а");
  await assert.rejects(notes.save(1), /повреден/);
  assert.deepEqual(disk.now, []);
  assert.deepEqual(n.notesFrom([note(1), { number: 2 }, null, note(3, { lines: [] })]), [note(1)]);
});

const unified = (old, now, at) => state.EditorState.create({ doc: now, selection: { anchor: at }, extensions: merge.unifiedMergeView({ original: old }) });

test("in a narrow place the removed lines are found where the cursor is", () => {
  const old = state.Text.of("one\ntwo\nthree\nfour\nfive".split("\n"));
  const found = (now, line) => {
    const made = unified(old, now, 0);
    return lines.removedAt(unified(old, now, made.doc.line(line).from), old);
  };
  assert.deepEqual(found("one\n2\nthree\nfour\nfive", 2), { from: 2, to: 2 });
  assert.equal(found("one\n2\nthree\nfour\nfive", 1), null);
  assert.equal(found("one\n2\nthree\nfour\nfive", 3), null);
  assert.deepEqual(found("one\nfour\nfive", 2), { from: 2, to: 3 }, "what came after the removed lines");
  assert.equal(found("one\nfour\nfive", 3), null);
  assert.equal(found("one\ntwo\nnew\nthree\nfour\nfive", 3), null, "only added");
  assert.deepEqual(found("one\ntwo\nthree\nfour", 4), { from: 5, to: 5 }, "the last line is gone");
});

test("a line of the last commit that is still on the disk is not called removed", () => {
  const removed = (old, now, line) => {
    const docs = [old, now].map((all) => state.Text.of(all.split("\n")));
    return lines.isRemoved(unified(docs[0], now, 0), ...docs, { from: line, to: line });
  };
  assert.equal(removed("one\ntwo", "one\ntwo\nthree", 2), false, "a line came after the last one");
  assert.equal(removed("one\ntwo\nthree", "one\n2\nthree", 2), true);
  assert.equal(removed("one\ntwo\nthree", "one\n2\nthree", 3), false);
  assert.equal(removed("one\ntwo\nthree", "one\ntwo", 3), true);
  assert.equal(removed("one\ntwo\nthree", "one\ntwo", 2), false);
});

test("files that hold keys are known by their names, as the Rust side knows them", () => {
  const samples = JSON.parse(readFileSync(new URL("../../crates/desk-keys-in-files/samples.json", import.meta.url), "utf8"));
  assert.deepEqual(Object.keys(samples), ["env", "login", "surely", "perhaps", "none"]);
  for (const [kind, paths] of Object.entries(samples))
    for (const path of paths) {
      assert.equal(kindOf(path) ?? "none", kind, path);
      assert.equal(holdsKeys(path), kind !== "none", path);
    }
});

const store = (all, draft, broken = "") => ({ all, broken, of: (project) => all.filter((one) => one.project === project), drafts: new Map(draft ? [[1, draft]] : []) });
const card = (given) => ["card", "../../panels/changes/src/NoteCard.svelte", { project: 1, closed() {}, ...given }];
const list = (all, given = {}) => ["list", "../../panels/changes/src/NotesList.svelte", { notes: store(all), project: 1, where: () => ({ is: "here" }), go() {}, problem: "", close() {}, ...given }];
const doing = (page) => buttonsOf(page).map(([what]) => what);

test("a card: the note, where it was put, the field for it, and what is said when its lines are others", async () => {
  const cards = [
    card({ notes: store([note(1)]), number: 1 }),
    card({ notes: store([note(1, { sent: { to: "Cart", at: 1e12 } })]), number: 1 }),
    ...["here", "changed", "gone", "unread"].map((is) => card({ notes: store([note(1)]), number: 1, whole: true, go() {}, where: { is } })),
    card({ notes: store([note(1)]), number: 1, whole: true, where: null }),
    card({ notes: store([], begun()), number: null }),
    card({ notes: store([note(1)], { ...note(1) }), number: 1 }),
  ];
  const drawn = [];
  for (const one of cards) drawn.push(await pages.draw(one));
  assert.match(drawn[0], />n1</);
  assert.deepEqual(doing(drawn[0]), ["change-note", "remove-note"]);
  assert.match(drawn[1], /Поставена в „Cart“/);
  assert.match(drawn[3], /data-where="changed"/);
  assert.match(drawn[7], /<textarea[^>]*aria-label="Бележка за ред 2"/);
  assert.deepEqual(doing(drawn[8]), ["save-note", "leave-note"]);
  await bothLanguages(pages, cards);
});

test("the list: by file, sent ones apart, no way to a session without one, and a file that does not open", async () => {
  const two = [note(1, { path: "b.md" }), note(2, { sent: { to: "Cart", at: 1e12 } }), note(3, { project: 2, path: "other.md" })];
  const whole = await pages.draw(list(two, { send() {} }));
  assert.ok(whole.indexOf("b.md") < whole.indexOf("src/cart.ts") && !whole.includes("other.md"));
  assert.deepEqual(doing(whole).slice(0, 3), ["remove-sent", "send-notes", "close-notes"]);
  assert.ok(!doing(await pages.draw(list([two[1]], { send() {} }))).includes("send-notes"), "all have gone");
  assert.ok(!doing(await pages.draw(list(two))).includes("send-notes"));
  const broken = list([], { notes: store([], null, "why."), putAside: async () => {} });
  assert.ok(doing(await pages.draw(broken)).includes("aside-notes"));
  await bothLanguages(pages, [list(two, { send() {}, problem: "x" }), list([]), broken]);
});
