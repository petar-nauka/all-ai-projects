import assert from "node:assert/strict";
import test from "node:test";
import { found, landing, partsOf, rowsOf, sameGroup } from "../src/list.ts";

let next = 0;
const project = (name, more = {}) => ({ id: ++next, name, folder: `C:\\Проба\\${name}`, group: null, favourite: null, lastFront: null, open: true, front: false, ...more });
const shown = (parts) => parts.map((p) => [p.title, p.projects.map((one) => one.name)]);

test("three parts from the top, and those in no group last", () => {
  const all = [
    project("Я", { group: "Уроци" }),
    project("Б"),
    project("А", { group: "Клуб", lastFront: 5 }),
    project("Г", { favourite: 2 }),
    project("В", { favourite: 1, group: "Клуб", lastFront: 9 }),
  ];
  assert.deepEqual(shown(partsOf(all, [])), [
    ["Любими", ["В", "Г"]],
    ["Последни", ["А"]],
    ["Клуб", ["А", "В"]],
    ["Уроци", ["Я"]],
    ["Без група", ["Б", "Г"]],
  ]);
});

test("the order of the favourites is the caller's, not the alphabet's", () => {
  const all = [project("А", { favourite: 30 }), project("Б", { favourite: 7 }), project("В", { favourite: 12 })];
  assert.deepEqual(shown(partsOf(all, []))[0], ["Любими", ["Б", "В", "А"]]);
});

test("the recent ones: five, the last in front first, and no favourite", () => {
  const all = [1, 2, 3, 4, 5, 6, 7].map((n) => project(`П${n}`, { lastFront: n, favourite: n === 7 ? 1 : null }));
  assert.deepEqual(shown(partsOf(all, []))[1], ["Последни", ["П6", "П5", "П4", "П3", "П2"]]);
});

test("a part with nothing in it is not there; with no group at all the last one is „Проекти“", () => {
  assert.deepEqual(shown(partsOf([project("А")], [])), [["Проекти", ["А"]]]);
  assert.deepEqual(partsOf([], []), []);
});

test("names in order: Bulgarian and Latin, capitals or not, and numbers as numbers", () => {
  const all = ["Проба 10", "проба 2", "Архив", "ябълка", "Map"].map((n) => project(n));
  const names = shown(partsOf(all, []))[0][1];
  assert.ok(names.indexOf("проба 2") < names.indexOf("Проба 10"));
  assert.ok(names.indexOf("Архив") < names.indexOf("проба 2") && names.indexOf("Проба 10") < names.indexOf("ябълка"));
});

test("a folded group is a row alone, and only it", () => {
  const all = [project("А", { group: "Клуб" }), project("Б", { group: "Уроци" })];
  assert.deepEqual(rowsOf(partsOf(all, ["Клуб"])).map((r) => r.project?.name ?? r.part.title), ["Клуб", "Уроци", "Б"]);
});

test("every row has a key of its own, also when a project stands twice", () => {
  const all = [project("А", { favourite: 1, group: "Клуб" }), project("Б", { lastFront: 1, group: "Клуб" })];
  const keys = rowsOf(partsOf(all, [])).map((r) => r.key);
  assert.equal(new Set(keys).size, keys.length);
  assert.equal(keys.length, 5);
});

const NAMES = ["Пробен магазин", "Училищен сайт", "Weather Station", "Map Editor", "Щастлива къща", "Магазин за чай", "Райна"].map((n) => project(n));
for (const [text, names] of [
  ["магазин", ["Магазин за чай", "Пробен магазин"]],
  ["МАГ", ["Магазин за чай", "Пробен магазин"]],
  ["map", ["Map Editor"]],
  ["MAP", ["Map Editor"]],
  // The same word in the other letters.
  ["magazin", ["Магазин за чай", "Пробен магазин"]],
  ["уедър", []],
  ["щаст", ["Щастлива къща"]],
  ["shtast", ["Щастлива къща"]],
  ["rayna", ["Райна"]],
  ["стейшън", []],
  ["еди", ["Map Editor"]],
  // Each word somewhere in the name, in any order.
  ["чай маг", ["Магазин за чай"]],
  ["  сайт ", ["Училищен сайт"]],
  ["няма такъв", []],
  [".*", []],
])
  test(`„${text}“ finds ${names.join(", ") || "nothing"}`, () => assert.deepEqual(found(NAMES, text).map((p) => p.name), names));

test("while the list is narrowed no project stands twice, folded or not", () => {
  const all = [project("Чай", { favourite: 1, lastFront: 3, group: "Клуб" })];
  assert.deepEqual(shown(partsOf(all, ["Клуб"], "ча")), [["Намерени", ["Чай"]]]);
});

test("where the keyboard goes when its row is gone", () => {
  const all = [project("А", { favourite: 1, group: "Клуб" }), project("Б", { group: "Клуб" }), project("В", { group: "Клуб" })];
  const [a, b, c] = all;
  const before = rowsOf(partsOf(all, []));
  const key = (rows, one, part) => rows.find((r) => r.project === one && r.part.title === part).key;
  // No favourite any more: the same project where it still stands.
  const plain = { ...a, favourite: null };
  const after = rowsOf(partsOf([plain, b, c], []));
  assert.equal(landing(before, after, key(before, a, "Любими")), key(after, plain, "Клуб"));
  // Removed: the one that took its place.
  const less = rowsOf(partsOf([a, c], []));
  assert.equal(landing(before, less, key(before, b, "Клуб")), key(less, c, "Клуб"));
  // The last one removed: the one before it.
  const end = rowsOf(partsOf([a, b], []));
  assert.equal(landing(before, end, key(before, c, "Клуб")), key(end, b, "Клуб"));
  // Its group was folded: the group.
  const shut = rowsOf(partsOf(all, ["Клуб"]));
  assert.equal(landing(before, shut, key(before, b, "Клуб")), "group:Клуб");
  assert.equal(landing(before, [], key(before, b, "Клуб")), null);
});

test("a group that is there already is found by its name, whatever its capitals", () => {
  assert.equal(sameGroup(["Клуб", "Уроци"], " клуб "), "Клуб");
  assert.equal(sameGroup(["Клуб"], "Клубове"), undefined);
});
