// The menu of a project, which its tab, its row at the left and its row in „Общ преглед“ have alike:
// node --test scripts/of-project.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { isOfHost, isPage, menuOf, ofHost } from "../src/ofProject.ts";

const project = (more = {}) => ({ favourite: false, inGroup: false, open: false, front: false, ...more });
const all = () => true;
const ids = (items) => items.map((one) => one.id);

test("„Настройки“ is first, „Премахни от програмата…“ last and alone in red", () => {
  const items = menuOf(project({ inGroup: true, open: true }), all);
  assert.deepEqual(ids(items), ["settings", "helpers", "ideas", "harness", "favourite", "up", "down", "group", "out", "versions", "copies", "save", "open", "close", "remove"]);
  assert.equal(items[0].words, "Настройки");
  assert.deepEqual(items.filter((one) => one.danger).map((one) => one.words), ["Премахни от програмата…"]);
});

test("what does not fit the project now is left out", () => {
  assert.deepEqual(ids(menuOf(project(), all)).filter((id) => ["out", "open", "close"].includes(id)), ["open"]);
  assert.deepEqual(ids(menuOf(project({ open: true, front: true }), all)).filter((id) => ["out", "open", "close"].includes(id)), ["close"]);
  const of = (favourite) => menuOf(project({ favourite }), all).find((one) => one.id === "favourite").words;
  assert.deepEqual([of(false), of(true)], ["Добави в любими", "Махни от любими"]);
});

test("what the place cannot do is left out, and a line stands only between two parts", () => {
  assert.deepEqual(menuOf(project(), (act) => ["save", "remove"].includes(act)).map((one) => [one.id, !!one.apart]), [["save", false], ["remove", false]]);
  assert.deepEqual(menuOf(project(), all).filter((one) => one.apart).map((one) => one.id), ["favourite", "versions"]);
});

test("each act is done by the panel itself or by the window, and none falls through to another", () => {
  const own = ["favourite", "up", "down", "group", "out", "open", "remove"];
  const shown = ids(menuOf(project({ inGroup: true, open: true }), all));
  assert.deepEqual(shown.filter((id) => own.includes(id) === isOfHost(id)), []);
  assert.deepEqual(ofHost.filter(isPage), ["settings", "helpers", "ideas", "versions", "copies"]);
});
