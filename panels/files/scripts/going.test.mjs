// The words of the question before something goes to the Recycle Bin, and of a refusal.
import assert from "node:assert/strict";
import { test } from "node:test";
import { beside, question, unsavedWords, why } from "../src/going.ts";

/** Without the signs that keep a number on one line with its word. */
const plain = (text) => text.replaceAll("\u00a0", " ");
const going = (kind, files = 0, folders = 0, links = 0) => ({ kind, files, folders, links });

test("the question names what goes, and that it can be brought back", () => {
  const ask = (...given) => plain(question(...given));
  const back = (it) => `Отива в Кошчето на Windows, откъдето можеш да ${it} върнеш.`;
  assert.equal(ask("а.md", going("file", 1)), `Да се изтрие ли файлът „а.md“? ${back("го")}`);
  assert.equal(ask("Архив", going("folder", 12, 1)), `Да се изтрие ли папката „Архив“ с всичко в нея: 12 файла и 1 папка? ${back("я")}`);
  assert.match(ask("Архив", going("folder", 1, 0)), / с всичко в нея: 1 файл\? /);
  assert.match(ask("Архив", going("folder", 0, 2)), / с всичко в нея: 2 папки\? /);
  assert.match(ask("Архив", going("folder", 3, 2, 1)), /: 3 файла, 2 папки и 1 връзка\? .* Това, към което връзките водят, не се пипа\.$/);
  assert.match(ask("Архив", going("folder", 21)), / 21 файла\?/);
  assert.match(ask("Архив", going("folder", 10000)), / 10 000 файла\?/);
  assert.equal(ask("Празна", going("folder")), `Да се изтрие ли празната папка „Празна“? ${back("я")}`);
  assert.equal(ask("навън", going("link", 0, 0, 1)), `Да се изтрие ли връзката „навън“? ${back("я")} Това, към което води, не се пипа.`);
});

test("text that is not saved is named, and what becomes of it", () => {
  assert.equal(unsavedWords([]), "");
  assert.equal(
    unsavedWords(["а.md"]),
    "В „а.md“ има незаписан текст. Табът остава отворен с него, а в Кошчето отива последният записан вариант.",
  );
  assert.equal(
    unsavedWords(["а.md", "б.md"]),
    "Незаписан текст има в „а.md“ и „б.md“. Табовете остават отворени с него, а в Кошчето отива последният записан вариант.",
  );
  assert.match(unsavedWords(["1", "2", "3", "4", "5"]), /в „1“, „2“, „3“ и още 2 файла\./);
});

test("a refusal says what stands in the way and what became of the rest", () => {
  const explain = (e) => ({ locked: "Друга програма държи файла.", readOnly: "Файлът е само за четене." })[e.code] ?? "Друго.";
  const stopped = (code, more = {}) => ({ code, detail: null, path: null, goes: null, ...more });
  const say = (e, kind = "file") => plain(why(e, "Архив", kind, explain));
  assert.equal(say(stopped("locked")), "Друга програма държи файла. Нищо не е изтрито.");
  assert.equal(say(stopped("locked"), "folder"), "Друга програма държи папката. Нищо не е изтрито.");
  assert.equal(say(stopped("readOnly", { path: "Архив/б.md" }), "folder"), "„Архив/б.md“: Файлът е само за четене. Нищо не е изтрито.");
  assert.match(say(stopped("noBin")), /^Windows не може да го сложи в Кошчето.* Нищо не е изтрито\.$/);
  assert.match(say(stopped("pathTooLong")), /твърде дълъг.* Нищо не е изтрито\.$/);
  assert.match(say(stopped("kept")), /Нищо не е изтрито\.$/);
  // Here something did go, so that is not said.
  const left = say(stopped("partly", { goes: going("folder", 3, 1) }), "folder");
  assert.equal(left, "Windows премести само част от папката и спря. В „Архив“ остават 3 файла и 1 папка. Потърси останалото в Кошчето.");
  assert.match(say(stopped("partly", { goes: going("folder") }), "folder"), /Остава самата папка „Архив“, вече празна\./);
  assert.doesNotMatch(say(stopped("unsure")), /Нищо/);
  assert.equal(say(new Error("x")), "Друго.");
});

test("the row beside the one that goes", () => {
  const lines = [
    { path: "А", depth: 0, row: 1 },
    { path: "А/1", depth: 1, row: 1 },
    { path: "А/2", depth: 1, row: 1 },
    { path: "Б", depth: 0, row: 1 },
    { path: "Б/", depth: 1, note: "Празна папка" },
    { path: "в.md", depth: 0, row: 1 },
  ];
  assert.equal(beside(lines, "А"), "Б");
  assert.equal(beside(lines, "А/1"), "А/2");
  assert.equal(beside(lines, "А/2"), "А/1");
  assert.equal(beside(lines, "Б"), "в.md");
  assert.equal(beside(lines, "в.md"), "Б");
  assert.equal(beside(lines.slice(3, 4), "Б"), null);
  assert.equal(beside([lines[0], lines[1]], "А/1"), "А");
});
