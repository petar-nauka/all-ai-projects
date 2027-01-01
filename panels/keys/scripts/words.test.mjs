// What the page says of a change, without a page.
import assert from "node:assert/strict";
import test from "node:test";
import { keysOf, words } from "../src/keys.ts";
import { allWords, missingWords, newsWords, takenWords } from "../src/words.ts";

const LIST = [
  { id: "new", words: "Нова сесия", group: "Сесии", first: "Ctrl+Shift+KeyN", where: "everywhere" },
  { id: "quick", words: "Бърз избор", group: "Прозорец", first: "Ctrl+KeyK", where: "outside-terminal" },
  { id: "table", words: "Маса", group: "Прозорец", first: "Ctrl+Shift+KeyT", where: "everywhere" },
  { id: "save", words: "Запиши", group: "Файлове", first: "Ctrl+KeyS", where: "outside-terminal" },
];
const told = (value, id, key) => {
  const before = keysOf(LIST, value);
  return newsWords(before, keysOf(LIST, before.give(id, key)), id);
};

test("the news of a change names every command that it touched", () => {
  assert.equal(told({}, "new", "F5"), "„Нова сесия“ вече е на F5.");
  assert.equal(told({}, "new", null), "„Нова сесия“ вече е без клавиш.");
  assert.equal(told({}, "save", "Ctrl+KeyK"), "„Запиши“ вече е на Ctrl+K. „Бърз избор“ остана без клавиш.");
  // Given to another while the list had no such command, and free again now.
  assert.equal(told({ new: "Ctrl+Shift+KeyT" }, "new", "F5"), "„Нова сесия“ вече е на F5. „Маса“ пак е на Ctrl+Shift+T.");
});

test("who has the key is named before it is taken", () => {
  assert.equal(takenWords(keysOf(LIST, {}), "Ctrl+K", ["quick"], "save"), "Ctrl+K е на „Бърз избор“. Да го взема ли за „Запиши“? Другата остава без клавиш.");
  assert.match(takenWords(keysOf(LIST, {}), "F5", ["quick", "table"], "save"), /„Бърз избор“ и „Маса“.*Другите остават/);
});

test("a command without the key that it should have says why", () => {
  assert.equal(missingWords(keysOf(LIST, {}), "table", words), "");
  assert.equal(missingWords(keysOf(LIST, { new: "Ctrl+Shift+KeyT" }), "table", words), "Първоначалният му клавиш Ctrl+Shift+T е на „Нова сесия“.");
  assert.equal(missingWords(keysOf(LIST, { new: "F5", save: "F5" }), "save", words), "Избраният клавиш F5 е на „Нова сесия“.");
  assert.match(missingWords(keysOf(LIST, { new: "Ctrl+KeyC" }), "new", words), /^Избраният преди клавиш вече не се ползва\. Ctrl\+C не може/);
});

test("how many keys will change, in words", () => {
  assert.match(allWords(1), /^Ще се смени 1 клавиш\./);
  assert.match(allWords(3), /^Ще се сменят 3 клавиша\./);
});
