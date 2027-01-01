// What is found in the text of a terminal, on lines as Claude Code, Codex and the tools that they run
// write them. The lines are made up. Whether a path is a file is tried in bridge/tests/files.rs.
import assert from "node:assert/strict";
import test from "node:test";
import { addresses, LONGEST, pageOf, pathsAt } from "../src/links.ts";

const found = (text) => addresses(text).map((a) => text.slice(a.from, a.to));

test("an address ends where it ends", () => {
  for (const [text, ...is] of [
    ["● Виж https://example.com/docs.", "https://example.com/docs"],
    ["https://example.com, http://example.org; и https://example.net!", "https://example.com", "http://example.org", "https://example.net"],
    ["(https://example.com/a)", "https://example.com/a"],
    ["(https://example.com/a_(b))", "https://example.com/a_(b)"],
    ["[страницата](https://example.com/a?b=1&c=2#d).", "https://example.com/a?b=1&c=2#d"],
    ["[https://example.com/a]: x", "https://example.com/a"],
    ["http://[::1]:8080/a", "http://[::1]:8080/a"],
    ['"https://example.com/a"', "https://example.com/a"],
    ["„https://example.com/a“, «https://example.com/b»", "https://example.com/a", "https://example.com/b"],
    ["fetch('https://example.com/a').then(b)", "https://example.com/a"],
    ["https://example.com/it's", "https://example.com/it's"],
    ["`https://example.com/a`", "https://example.com/a"],
    ["**https://example.com/a**", "https://example.com/a"],
    ["<https://example.com/a>", "https://example.com/a"],
    ["│ https://example.com/a │", "https://example.com/a"],
    ["  ➜  Local:   http://localhost:5173/", "http://localhost:5173/"],
    ["https://пример.example/път/ѝ?в=1.", "https://пример.example/път/ѝ?в=1"],
    ["HTTPS://EXAMPLE.COM/A", "HTTPS://EXAMPLE.COM/A"],
    ["https://example.com/?u=https://example.org/b", "https://example.com/?u=https://example.org/b"],
    ["адрес:https://example.com/a", "https://example.com/a"],
    ["https://example.com/a...", "https://example.com/a"],
  ])
    assert.deepEqual(found(text), is, text);
});

test("what is no address of the web, or not a whole one, is not found", () => {
  for (const text of [
    "file:///C:/Windows/win.ini",
    "javascript:alert(1)",
    "data:text/html,a",
    "ftp://example.com/a",
    "view-source:https://example.com",
    "blob:https://example.com/1",
    "git+https://example.com/a.git",
    "xhttps://example.com",
    "https://",
    "https:///a",
    "https:example.com",
    "www.example.com",
    "https://name:word@example.com/",
    "https://example.com@example.org/",
    "https://@example.org/",
    "https://example.com/a\u202egnp.exe",
    "https://exam\u200bple.com/",
    "https://example.com/very-long…",
    "https://exa%mple.com/",
    `https://example.com/${"a".repeat(LONGEST)}`,
  ])
    assert.deepEqual(found(text), [], text);
});

test("only http and https are opened, and what is shown is what is opened", () => {
  for (const other of ["file:///C:/a.txt", "javascript:alert(1)", "data:text/html,a", "vscode://file/a", "ms-settings:", "", "a", " https://example.com", "https://example.com/a b", "https:\\\\example.com", "https://a@example.com/", "https://a:b@example.com/"])
    assert.equal(pageOf(other), null, other);
  assert.deepEqual(pageOf("https://example.com"), { href: "https://example.com/", written: null, host: "example.com", network: null });
  assert.deepEqual(pageOf("https://example.com:443/a").network, null);
  assert.deepEqual(pageOf("http://example.com:8080/a").host, "example.com:8080");
});

test("a name that is not Latin, and one that only looks so, has the form of the network beside it", () => {
  assert.deepEqual(pageOf("https://пример.example/път"), {
    href: "https://xn--e1afmkfd.example/%D0%BF%D1%8A%D1%82",
    written: "https://пример.example/път",
    host: "пример.example",
    network: "xn--e1afmkfd.example",
  });
  // The first letter is Cyrillic.
  assert.match(pageOf("https://еxample.com/").network, /^xn--/);
  assert.equal(pageOf("http://0x7f.1/").network, "127.0.0.1");
});

/** The candidates at the sign "¦", which is taken out. */
const at = (marked) => {
  const place = marked.indexOf("¦");
  const text = marked.replace("¦", "");
  return pathsAt(text, place).map((p) => [p.path, p.line, p.column, text.slice(p.from, p.to)]);
};
const has = (marked, path, line = null, column = null, part) => {
  const all = at(marked);
  const mine = all.find((p) => p[0] === path && p[1] === line && p[2] === column);
  assert.ok(mine, `${marked}\n${JSON.stringify(all)}`);
  if (part) assert.equal(mine[3], part, marked);
};

test("the path is among what is asked, with its line and column", () => {
  has("● Read(src/A¦pp.svelte)", "src/App.svelte", null, null, "src/App.svelte");
  has("● Update(Нова па¦пка/бележки 1.md)", "Нова папка/бележки 1.md");
  has("• Edited Нова¦ папка/бележки 1.md (+3 -1)", "Нова папка/бележки 1.md");
  has("  └ Read READ¦ME.md", "README.md");
  has("  └ src/App.svelte:4¦2", "src/App.svelte", 42, null, "src/App.svelte:42");
  has("src/App.svelte:42:¦7: error", "src/App.svelte", 42, 7, "src/App.svelte:42:7");
  has("src/Ap¦p.svelte:42:const a = 1", "src/App.svelte", 42);
  has("src/Ap¦p.svelte:42-50", "src/App.svelte", 42);
  has("src\\Ap¦p.svelte(12,5): error TS2322", "src\\App.svelte", 12, 5, "src\\App.svelte(12,5)");
  has("[App](src/A¦pp.svelte#L12-L20)", "src/App.svelte", 12);
  has("  --> src/ma¦in.rs:12:5", "src/main.rs", 12, 5);
  has('  File "C:\\Моят проект\\a¦ b.py", line 12, in f', "C:\\Моят проект\\a b.py", 12);
  has("    at f (C:\\Моят проект\\src\\a¦.js:1:2)", "C:\\Моят проект\\src\\a.js", 1, 2);
  has("Записах C:\\Моят проект и още нещо тук\\src\\a¦.js.", "C:\\Моят проект и още нещо тук\\src\\a.js");
  has("„Нова папка/беле¦жки 1.md“", "Нова папка/бележки 1.md");
  has("`src/A¦pp.svelte`,", "src/App.svelte");
  has("--file=src/A¦pp.svelte", "src/App.svelte");
  has("│ src/A¦pp.svelte │ 3 │", "src/App.svelte");
  has("C:/x/src/A¦pp.svelte:3", "C:/x/src/App.svelte", 3);
  has("Виж README.m¦d.", "README.md", null, null, "README.md");
  // A name can hold what otherwise says a line: both are asked, the whole name too.
  has("a(1¦)", "a(1)");
  has("a(1¦)", "a", 1);
});

test("no path is taken out of an address, and none leaves for another computer", () => {
  for (const text of ["file:///C:/x/READ¦ME.md", "https://example.com/READ¦ME.md", "vscode://file/C:/x/READ¦ME.md", "https://a:b@example.com/READ¦ME.md", "\\\\server\\share\\READ¦ME.md", "//server/share/READ¦ME.md", "READ\u202e¦ME.md", " ¦ ", "¦"])
    assert.deepEqual(at(text), [], text);
});

test("what is asked is little, and a long line costs little", () => {
  const words = Array(3000).fill("дума/друга(1)").join(" ");
  let all;
  // The least of five: what other programs take of the processor is not its cost.
  const times = Array.from({ length: 5 }, () => {
    const from = performance.now();
    all = pathsAt(words, 20_000);
    addresses(words);
    return performance.now() - from;
  });
  assert.ok(Math.min(...times) < 200, `${times.map(Math.round).join(", ")} ms`);
  assert.ok(all.length > 0 && all.length <= 32);
});
