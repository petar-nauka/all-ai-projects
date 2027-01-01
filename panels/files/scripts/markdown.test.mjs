// What the preview makes of a text and of a link: `node --test scripts/markdown.test.mjs`.
import assert from "node:assert/strict";
import { test } from "node:test";
import { render, where } from "../src/markdown.ts";

test("nothing in the text becomes a tag of its own, and nothing is fetched", () => {
  const out = render(
    '<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\nтук <b onclick="x()">б</b>\n\n' +
      '![Снимка "1"](https://example.com/a.png)\n\n[a](https://example.com/?x="><script>1</script>)\n\n' +
      '[с кавички](<x" onclick="alert(1)>)\n\n```js"onclick=\n</code><script>\n```\n',
  );
  assert.doesNotMatch(out, /<(script|img|b|iframe|style|svg)\b/i);
  // Without what stands between quotes: there a word like onclick is only text.
  assert.doesNotMatch(out.replace(/"[^"]*"/g, '""'), /<[^>]*\s(href|src|on\w+)\s*=/i);
  assert.match(out, /&lt;script&gt;alert/);
  assert.match(out, /Снимка &quot;1&quot;/);
});

test("the usual Markdown", () => {
  const out = render("# Заглавие\n\n- [ ] не\n- [x] да\n\n| а | б |\n|---|--:|\n| 1 | 2 |\n\n~~старо~~ https://example.bg и example.bg\n");
  assert.match(out, /<h1>Заглавие<\/h1>/);
  assert.match(out, /<li>☐ не<\/li>\s*<li>☑ да<\/li>/);
  assert.match(out, /<td>1<\/td>/);
  assert.match(out, /<s>старо<\/s>/);
  assert.equal(out.match(/data-link=/g).length, 1, "only the full address is a link");
});

test("a link is kept as it was written, so that it can be read", () => {
  assert.match(render("[a](Още/няма.md)"), /data-link="Още\/няма.md" title="Още\/няма.md"/);
});

test("the settings at the top of a file are not a heading", () => {
  const out = render("---\nname: x\n---\n\nтекст\n");
  assert.doesNotMatch(out, /<h[12r]/);
  assert.match(out, /name: x/);
});

test("where a link leads", () => {
  const from = "Статии/2026";
  const web = { web: "https://example.bg/a?b#c" };
  assert.deepEqual(where("https://example.bg/a?b#c", from), web);
  assert.deepEqual(where("HTTP://a.bg", from), { web: "HTTP://a.bg" });
  for (const [link, path] of [
    ["Водород.md", "Статии/2026/Водород.md"],
    ["%D0%92%20%D0%BA.md#част", "Статии/2026/В к.md"],
    ["./а.md?x", "Статии/2026/а.md"],
    ["../2025/а.md", "Статии/2025/а.md"],
    ["..\\..\\Данни\\а.csv", "Данни/а.csv"],
    ["/Данни/а.csv", "Данни/а.csv"],
    ["100%.md", "Статии/2026/100%.md"],
  ])
    assert.deepEqual(where(link, from), { path }, link);
  for (const link of ["", "#част", "mailto:a@b.bg", "javascript:alert(1)", "file:///C:/x", "C:\\Windows\\x", "c:/x", "//server/x", "\\\\server\\x", "../../../вън.md", "ms-settings:x"])
    assert.deepEqual(where(link, from), {}, link);
});
