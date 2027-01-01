// The colour of the pale text, without a window.
import assert from "node:assert/strict";
import { test } from "node:test";
import { isDark, pale, paleRules } from "../src/pale.ts";

const contrast = (a, b) => {
  const light = (rgb) => {
    const [r, g, bl] = rgb.map((n) => n / 255).map((n) => (n <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [x, y] = [light(a), light(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
};
const rgb = (text) => text.match(/\d+/g).map(Number);
const hex = (text) => [1, 3, 5].map((n) => parseInt(text.slice(n, n + 2), 16));

test("read on a light and on a dark ground, and paler than the letters", () => {
  for (const [colour, ground] of [["#3B3B3B", "#F8F8F8"], ["#CCCCCC", "#181818"], ["#000000", "#FAFAFD"]]) {
    const now = rgb(pale(colour, ground, 4.5));
    assert.ok(contrast(now, hex(ground)) >= 4.5);
    assert.ok(contrast(now, hex(ground)) < 6, `${now} is still pale`);
    assert.ok(contrast(now, hex(ground)) < contrast(hex(colour), hex(ground)));
  }
});

test("a colour that is not read by itself becomes stronger", () => {
  for (const [colour, ground] of [["#B5BA00", "#F8F8F8"], ["#000000", "#181818"]]) assert.ok(contrast(rgb(pale(colour, ground, 4.5)), hex(ground)) >= 4.5);
});

test("what is no colour is left", () => {
  assert.equal(pale("", "#F8F8F8", 4.5), null);
  assert.equal(paleRules(".a", {}, 4.5), "");
  assert.equal(paleRules(".a", { background: "#F8F8F8", foreground: "#3B3B3B" }, 4.5).trim().split("\n").length, 2);
});

test("dark and light grounds", () => {
  assert.deepEqual(["#0c0c0c", "#181818", "#F8F8F8", "#FAFAFD"].map(isDark), [true, true, false, false]);
});
