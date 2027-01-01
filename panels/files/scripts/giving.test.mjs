// Which file of the tree can be given to a session, and what is written in a terminal.
import assert from "node:assert/strict";
import { test } from "node:test";
import { canBeGiven, excerptPut, excerptWaits, fileOf, forTerminal, whatHappens } from "../src/giving.ts";

const FOLDER = "C:\\Проекти\\Моят проект";

test("the keys, what is of Git, and a name that hides something are not given", () => {
  for (const path of [".env", "сайт/.env", ".ENV", ".env.local", "а/.Env.Production", ".git/config", "а/.GIT/HEAD", "а\u202eгнп.txt", "а\u200b.md", "а\u0085.md"])
    assert.equal(canBeGiven(path), false, JSON.stringify(path));
  for (const path of [".env.example", "а/.env.example", ".environment", "env.txt", ".gitignore", ".github/a.yml", "Бележка „ѝ“ № 5.md"]) assert.equal(canBeGiven(path), true, path);
});

test("a picture is what both programs take as one", () => {
  for (const name of ["а.png", "а.JPG", "а.jpeg", "а.gif", "а.webp"]) assert.equal(fileOf(name).picture, true, name);
  for (const name of ["а.svg", "а.bmp", "а.ico", "а.avif", "png", "а.png.md"]) assert.equal(fileOf(name).picture, false, name);
});

test("a file in a terminal: its path in the project, and for Claude Code with @", () => {
  for (const [path, plain] of [
    ["README.md", "README.md"],
    ["src/main-1.rs", "src/main-1.rs"],
    ["Статии/водород.md", "Статии/водород.md"],
    ["Моят файл.md", '"Моят файл.md"'],
    // Without quotes Claude Code loses the last letters of a name that ends in Cyrillic.
    ["Бележка", '"Бележка"'],
    ["да'не.md", `"да'не.md"`],
    ["а (1).md", '"а (1).md"'],
    ["@types/a.ts", '"@types/a.ts"'],
  ]) {
    assert.equal(forTerminal("Codex", fileOf(path), FOLDER), `${plain} `);
    assert.equal(forTerminal("Claude Code", fileOf(path), FOLDER), `@${plain} `);
  }
  // Claude Code reads what follows # as lines, also in quotes, and looks for a shorter name.
  assert.equal(forTerminal("Claude Code", fileOf("задача #5.md"), FOLDER), '"задача #5.md" ');
});

test("a picture in a terminal: its whole path alone, for both", () => {
  for (const program of ["Claude Code", "Codex"]) {
    assert.equal(forTerminal(program, fileOf("Снимки/Изгрев.png"), FOLDER), '"C:\\Проекти\\Моят проект\\Снимки\\Изгрев.png"');
    assert.equal(forTerminal(program, fileOf("а.png"), "C:\\Проект\\"), "C:\\Проект\\а.png");
  }
});

test("the card says what happens, and that nothing is sent", () => {
  const [talk, terminal] = ["conversation", "terminal"].map((kind) => ({ id: "1", name: "Статия", program: "Codex", kind }));
  for (const path of ["а.md", "а.png"]) {
    assert.match(whatHappens(talk, fileOf(path)), /^„Статия“: .*Нищо не се изпраща\./);
    assert.match(whatHappens(terminal, fileOf(path)), /^„Статия“: .*в терминала\. Enter не се натиска\./);
  }
});

test("an excerpt: before and after the press it says that Enter is still to be pressed", () => {
  assert.match(excerptWaits(), /не се изпраща\. Ти натискаш Enter там\.$/);
  const said = excerptPut("Статия", new Date(2026, 0, 2, 13, 45, 6));
  assert.match(said, /^Откъсът е поставен в „Статия“ в 13:45:06.* и чака да натиснеш Enter там\.$/);
  for (const words of [excerptWaits(), said]) assert.doesNotMatch(words, /Ще се изпрати|предаден/);
});
