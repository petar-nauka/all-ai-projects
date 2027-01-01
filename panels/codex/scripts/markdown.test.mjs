// What an answer becomes on the page: `node --test scripts/markdown.test.mjs`. The rules are
// those of the preview of the files panel, and both copies are held to the same texts here.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { render as preview } from "../../files/src/markdown.ts";
import { blocks, render } from "../../talk/src/markdown.ts";
import { asWritten, signs, visible } from "../../talk/src/visible.ts";
import { fillOf } from "../../talk/src/words.ts";

const desk = join(import.meta.dirname, "../../..");
const plays = join(desk, "crates/desk-codex/plays");
const read = (file) => readFileSync(file, "utf8").replaceAll("\r\n", "\n");

/** Made for the edges: each could be read in two ways, or tries to become more than a text. */
const EDGES = [
  "",
  "\n\n",
  "ред\nдруг ред\n\nабзац",
  "---\nname: x\n---\n\nтекст",
  "---\nбез край",
  "- [ ] не\n- [x] да\n  - вътре\n\n    ```js\n    a\n    ```\n",
  "1. а\n\n   абзац в точката\n2. б",
  "| а | б |\n|---|--:|\n| 1 | `|` |\n\nслед",
  "| а | б |\n|---",
  "```python\nбез край",
  "~~~\n```\n~~~",
  "Заглавие\n===\n\nдруго\n---",
  "[а][б] и ![в][б]\n\n[б]: https://example.com/a.png 'име'",
  "[а](https://example.com 'x\"y') <https://example.com> https://example.com/а?b=c&d example.bg a@example.com",
  '<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\nтук <b onclick="x()">б</b>',
  '![Снимка "1"](https://example.com/a.png)\n\n[a](https://example.com/?x="><script>1</script>)',
  '[с кавички](<x" onclick="alert(1)>)\n\n```js"onclick=\n</code><script>\n```',
  "[a](javascript:alert(1)) [b](data:text/html,x) [c](file:///C:/x) [d](vbscript:x)",
  "&lt;b&gt; &amp; &#x202e; \\<b> \\*не е наклонено\\*",
  "> цитат\n> > в цитат\n\n***\n\n**а** _б_ ~~в~~ `г` ***д***",
  "\r\nред\r\n\r\n```\r\nкод\r\n```",
  "бележки\u202etxt.exe и дума\u200b",
];
const files = [
  ...readdirSync(plays).map((name) => join(plays, name)),
  join(desk, "panels/files/README.md"),
  join(desk, "panels/codex/README.md"),
  join(desk, "theme/README.md"),
];
const TEXTS = [...EDGES, ...files.map(read), read(files[0]) + read(files[1])];

test("both copies make the same of every text", () => {
  assert.ok(files.length > 4);
  for (const text of TEXTS) assert.equal(render(text), preview(text), text.slice(0, 200));
});

test("the blocks are the whole, in pieces", () => {
  for (const text of TEXTS) {
    const all = blocks(text);
    assert.equal(all.map((block) => block.html).join(""), render(text), text.slice(0, 200));
    all.forEach(({ from, to }, i) => assert.ok(from < to && to === (all[i + 1]?.from ?? text.length), `${from} ${to}`));
  }
});

test("from the beginning of its last block a text is read as it was", () => {
  // So the page can draw only that one again. A name for a link that comes later is the
  // exception, and the last drawing, of the whole, puts it right.
  for (const text of TEXTS.filter((one) => !/^\[.+\]: /m.test(one) && !one.startsWith("---"))) {
    for (let end = 1; end <= Math.min(text.length, 1500); end += 7) {
      const part = text.slice(0, end);
      const now = blocks(part);
      const last = now.at(-1);
      if (!last) continue;
      const more = text.slice(0, end + 40);
      const again = [...now.slice(0, -1).map((b) => b.html), ...blocks(more.slice(last.from)).map((b) => b.html)];
      assert.deepEqual(again, blocks(more).map((b) => b.html), JSON.stringify(part.slice(-60)));
    }
  }
});

test("each block knows the text that it was made of", () => {
  const text = "# А\n\nпърви\nред\n\n```js\nкод\n```\n\n- б\n- в\n";
  assert.deepEqual(blocks(text).map(({ from, to, code }) => [text.slice(from, to), code]), [
    ["# А\n\n", undefined],
    ["първи\nред\n\n", undefined],
    ["```js\nкод\n```\n\n", "код\n"],
    ["- б\n- в\n", undefined],
  ]);
});

test("nothing in the text becomes a tag of its own, and nothing is fetched", () => {
  for (const text of TEXTS) {
    const out = render(text);
    assert.doesNotMatch(out, /<(script|img|b|iframe|style|svg|link|form|input|object|video|audio)\b/i);
    // Without what stands between quotes: there a word like onclick is only text. The side to
    // which a column of a table stands is the only style.
    const plain = out.replace(/ style="text-align:(left|right|center)"/g, "");
    assert.doesNotMatch(plain.replace(/"[^"]*"/g, '""'), /<[^>]*\s(href|src|srcset|style|on\w+)\s*=/i);
  }
});

test("a hidden sign is written out, in its place, and comes back whole", () => {
  const text = "бележки\u202etxt.exe, дума\u200b и край";
  assert.equal(visible(text), "бележки⟨U+202E⟩txt.exe, дума⟨U+200B⟩ и край");
  assert.deepEqual(signs(text), [
    { at: 7, sign: "\u202e", written: "⟨U+202E⟩" },
    { at: 21, sign: "\u200b", written: "⟨U+200B⟩" },
  ]);
  assert.equal(asWritten(visible(text), text), text);
  // Words that only look so are left.
  const looks = "знакът ⟨U+202E⟩ обръща";
  assert.equal(asWritten(looks, looks), looks);
  assert.equal(asWritten("⟨U+202E⟩", "друго"), "⟨U+202E⟩");
});

test("a picture made of several is no hidden sign in an answer, and in a request it is", () => {
  const family = "👩‍👩‍👧 и 👍🏽";
  assert.deepEqual(signs(family), []);
  assert.match(visible(family), /U\+200D/);
  assert.equal(signs("а\u200dб").length, 1);
});

test("how full the conversation is, in words", () => {
  assert.equal(fillOf({ used: 41000, whole: 200000 }).replace(/\s/g, " "), "21% (41 000 от 200 000 токена)");
  assert.equal(fillOf({ used: 300, whole: 200 }).replace(/\s/g, " "), "100% (300 от 200 токена)");
  assert.equal(fillOf({ used: 41, whole: null }), "41 токена");
});
