// The name of a file in the line for writing can be read. Its colour is a layer over the line, so it
// lies on the letters and on the ground alike. Worked out from the shared colours, both looks, light
// and dark, and from those that stand here in case the window has none.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { THEMES, valueOf } from "../../terminal/scripts/colours.mjs";

const LEAST = 4.5;
const source = (name) => readFileSync(join(import.meta.dirname, "../src", name), "utf8");
const rgb = (hex) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
const over = (layer, ground, part) => ground.map((one, n) => layer[n] * part + one * (1 - part));
const light = (colour) => {
  const [r, g, b] = colour.map((one) => ((one /= 255) <= 0.04045 ? one / 12.92 : ((one + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const contrast = (a, b) => {
  const [low, high] = [light(a), light(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
};

/** The colour of the layer when the window has none, and how much of it there is. */
export function layerOf(style) {
  const rule = /\.marks mark \{[^}]*background: color-mix\(in srgb, var\(--accent, light-dark\((#\w{6}), (#\w{6})\)\) (\d+)%, transparent\)/.exec(style);
  assert.ok(rule, "the rule for the name of a file has another form");
  return { light: rule[1], dark: rule[2], part: rule[3] / 100 };
}

/** The contrast of a name in each place, by the name of the place. */
function measured(part, own) {
  const all = THEMES.map(([look, theme]) => [`${look}, ${theme}`, ...["accent", "field", "on-field"].map((name) => valueOf(look, theme, name))]);
  // Without the colours of a window the field is as clear as glass: the ground is that of the panel.
  const panel = source("Panel.svelte");
  const pair = (name) => new RegExp(`var\\(--${name}, light-dark\\((#\\w{6}), (#\\w{6})\\)\\);`).exec(panel).slice(1);
  const [ground, letters] = [pair("card"), pair("text")];
  for (const [n, theme] of ["light", "dark"].entries()) all.push([`no window, ${theme}`, own[theme], ground[n], letters[n]]);
  return all.map(([where, ...colours]) => {
    const [accent, field, text] = colours.map(rgb);
    return [where, contrast(over(accent, text, part), over(accent, field, part))];
  });
}

test("the name of a file in the line is at 4.5 to 1 or more in every look and theme", () => {
  const own = layerOf(source("Write.svelte"));
  const all = measured(own.part, own);
  assert.equal(all.length, 6);
  for (const [where, at] of all) console.log(`${where}: ${(Math.floor(at * 100) / 100).toFixed(2)}`);
  assert.deepEqual(all.filter(([, at]) => at < LEAST).map(([where]) => where), []);
});

test("the colour that was there before is found too faint", () => {
  const own = layerOf(source("Write.svelte"));
  assert.deepEqual(measured(0.28, own).filter(([, at]) => at < LEAST).map(([where]) => where), ["modern, dark"]);
});
