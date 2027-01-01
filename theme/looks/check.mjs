// The names and the contrast of every colour file: the seven here and the two beside this folder.
//   node project-desk/theme/looks/check.mjs [--all]
// Node alone: no browser, no package. It reads the files as text and computes, so it says what the
// values give, not what a window draws. Ends with 1 if something is wrong; --all prints every pair.
//
// The names: the first block of each file holds the same names, each once, as
// `--name: light-dark(#…, #…);`, and what is more than them is told in README.md, for that look.
// The contrast (WCAG 2; what is see-through is laid over what is under it first): words 4.5 to 1,
// signs and large words 3 to 1, light and dark; where the look has the colours of the projects, with
// each of the ten in front and with none. The two older looks are measured too and only told about:
// what is under the limit there is VS Code's own, with its reasons in
// work/2026-12-27-themes/report.md. The 16 colours of the terminal are only told about in every
// look: xterm.js is asked to hold 4.5 to 1 as it draws (theme/README.md, "The terminal"), and where
// a look keeps those of VS Code it does so.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const here = import.meta.dirname;
const LOOKS = ["islands", "thin-line", "warm-paper", "project", "glass", "console", "colour-islands"];
const FILES = [...["modern", "2026"].map((word) => ({ word, path: join(here, "..", `colours-${word}.css`), older: true })), ...LOOKS.map((word) => ({ word, path: join(here, `colours-${word}.css`) }))];
const all = process.argv.includes("--all");
const faults = [];

// ---------------------------------------------------------------- reading

/** The blocks of a file: `{ of: [selectors], names: Map(name → [light, dark]) }`. */
function blocks(css, word) {
  const bare = css.replace(/\/\*[\s\S]*?\*\//g, "");
  return [...bare.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, of, body]) => {
    const names = new Map();
    for (const line of body.split(";").map((l) => l.trim()).filter((l) => l.startsWith("--"))) {
      const found = /^--([a-z0-9-]+): light-dark\((#[0-9A-F]{6}(?:[0-9A-F]{2})?), (#[0-9A-F]{6}(?:[0-9A-F]{2})?)\)$/.exec(line);
      if (!found) faults.push(`${word}: „${line}“ is not --name: light-dark(#…, #…)`);
      else if (names.has(found[1])) faults.push(`${word}: --${found[1]} stands twice in one block`);
      else names.set(found[1], [found[2], found[3]]);
    }
    return { of: of.split(",").map((s) => s.trim()), names };
  });
}

/** The names as an element has them: the blocks of its selectors, in their order. */
const seen = (list, ...selectors) => new Map(list.filter((b) => b.of.some((s) => selectors.includes(s))).flatMap((b) => [...b.names]));

// ---------------------------------------------------------------- contrast

const rgba = (hex) => [1, 3, 5, 7].map((i) => (i < hex.length ? parseInt(hex.slice(i, i + 2), 16) : 255)).map((v, i) => (i === 3 ? v / 255 : v));
const over = (top, under) => [...top.slice(0, 3).map((v, i) => v * top[3] + under[i] * (1 - top[3])), 1];
const light = ([r, g, b]) => [r, g, b].map((v) => v / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
const ratio = (a, b) => { const [x, y] = [light(a), light(b)].sort((m, n) => n - m); return (x + 0.05) / (y + 0.05); };

const TEN = ["page", "card", "side", "float", "bar", "tab", "tab-front", "status", "editor", "chosen"]; // where a control may stand
const CODE = ["comment", "keyword", "control", "string", "number", "constant", "function", "type", "variable", "property", "tag", "attribute", "regexp", "escape", "operator", "invalid"].map((n) => `code-${n}`);
const MD = ["heading", "strong", "emphasis", "code", "link", "mark", "quote"].map((n) => `md-${n}`);
const TERM = ["red", "green", "yellow", "blue", "magenta", "cyan", "white"].flatMap((n) => [`term-${n}`, `term-bright-${n}`]).concat("term-bright-black");
/** Over the base of „Стъкло“, where a name lies on the tint and the tint on the picture. */
const base = (...tops) => tops.flatMap((top) => ["least", "most"].map((w) => `${top}glass/wall-${w}`));
// What is on what: a ground is written from the top down, "hover/side" is the ground of the mouse over the side.
const WORDS = [
  ["text", [...TEN, "hover/card", "hover/side", "hover/page", "hover/float", "hover/tab", "hover/chosen", "chosen/card", "chosen/side", "button-quiet/card"]],
  ["soft", ["page", "card", "side", "float", "status", "hover/side", "hover/card", "chosen/side", "chosen/card", "button-quiet/card", "button-quiet/float"]],
  ["accent", ["page", "card", "side", "float", "hover/side", "chosen/side", "chosen/card"]],
  ...["good", "bad", "wait"].map((n) => [n, ["page", "card", "side", "float", "hover/side", "chosen/side", "chosen/card"]]), ["bad", ["status", ...TEN]],
  ["on-accent", ["accent"]], ["on-bar", ["bar", "tab-front/bar", "tab-hover/bar"]], ["on-bar-soft", ["bar", "tab"]], ["on-side", ["side", "hover/side"]],
  ["on-chosen", ["chosen/side", "chosen/card"]], ["on-chosen-focus", ["side", "card", "float", "page", "tab"].map((g) => `chosen-focus/${g}`)],
  ["on-status", ["status"]], ["on-status-hover", ["status-hover/status"]], ["on-button", ["button", "button-hover"]],
  ["on-button-quiet", ["card", "side", "float"].flatMap((g) => [`button-quiet/${g}`, `button-quiet-hover/${g}`])], ["on-field", ["field"]], ["field-hint", ["field"]], ["on-badge", ["badge"]],
  ["on-editor", ["editor", ...["line-here", "marked", "marked-idle", "marked-same", "found", "found-other"].map((g) => `editor-${g}/editor`)]], ["editor-number", ["editor"]], ["editor-number-here", ["editor", "editor-line-here/editor"]],
  ...[...CODE, ...MD].map((n) => [n, ["editor"]]), ["term-text", ["term-page"]], ["term-on-cursor", ["term-cursor"]],
  // More than the 106: only where the look has both names.
  ["work", ["page", "card", "side", "float", "hover/side", "chosen/side", "chosen/card"]], ...["work", "wait", "good", "bad"].flatMap((n) => [[n, [`${n}-tint/card`]], ["text", [`${n}-tint/card`]], [`on-${n}-fill`, [`${n}-fill`]]]),
  ["on-signal", ["signal"]], ["text", ["said", "code-ground", "folder", "pair", "raised", "glass-card/page"]], ["soft", ["code-ground", "folder", "pair", "raised", "glass-card/page"]], ["strong", ["raised", "card", "page"]], ["on-bar", ["pair"]],
  // The base of „Стъкло“: a tint over a picture.
  ["text", base("", "hover/", "tab-hover/", "chosen/", "hover/chosen/", "tab-front/", "glass-card/", "hover/glass-card/")], ["soft", base("", "hover/", "tab-hover/", "chosen/", "hover/chosen/", "tab-front/", "glass-card/", "hover/glass-card/")],
  ...["accent", "work", "wait", "good", "bad"].map((n) => [n, base("", "hover/", "chosen/", "hover/chosen/", "tab-front/", "glass-card/", "hover/glass-card/")]),
  ...["on-bar", "on-bar-soft"].map((n) => [n, base("", "tab-hover/", "tab-front/")]), ["on-side", base("", "hover/")], ["on-status", base("")], ["on-status-hover", base("status-hover/")], ["on-chosen", base("chosen/", "hover/chosen/")], ["on-chosen-focus", base("chosen-focus/")],
  ["p-on", ["p"]], ["p", ["p-tint"]], ["text", ["p-tint", "p-soft", "p-pair", "p-front"]], ["soft", ["p-tint", "p-pair", "p-front"]], ["on-bar", ["p-tint", "p-pair", "p-front"]], ["on-bar-soft", ["p-tint"]], ["on-chosen", ["p-soft"]], ...["work", "wait", "good", "bad"].map((n) => [n, ["p-tint"]]),
];
const HELD = TERM.map((n) => [n, ["term-page"]]); // by xterm.js
const SIGNS = [
  ["soft", TEN], ["accent", ["chosen/card", "chosen/side"]], ["bar-mark", ["bar", "tab-front/bar"]], ["editor-caret", ["editor"]], ["term-cursor", ["term-page"]],
  ["strong-line", ["bar", "card", "chosen/card"]], ["focus", ["p-tint", "p-pair", "p-front", "pair"]], ["on-wait-fill", ["wait-fill"]], ["p", ["p-tint", "p-sea", "side", "card", "hover/side", "chosen/side"]], // the chip
  ["focus", base("", "tab-front/", "chosen/", "glass-card/")], ["bar-mark", base("", "tab-front/")],
];

/** Every pair whose names the look has, in one theme. */
function measured(names, theme) {
  // The patches of a picture lie over each other, so every point of it is a mix of the five: each
  // of its red, green and blue is between the least and the most of the five.
  const walls = [...names].filter(([n]) => /^wall-\d$/.test(n)).map(([, v]) => rgba(v[theme]));
  if (walls.length) names = new Map([...names, ...[["wall-least", Math.min], ["wall-most", Math.max]].map(([n, of]) => { const hex = "#" + [0, 1, 2].map((i) => of(...walls.map((w) => w[i])).toString(16).padStart(2, "0")).join(""); return [n, [hex, hex]]; })]);
  const at = (n) => rgba(names.get(n)[theme]);
  // Under everything lies the ground of the window; a name that is see-through itself is laid on it.
  const ground = (path) => path.split("/").reverse().reduce((under, n) => over(at(n), under), at("page"));
  const rows = [];
  for (const [list, least, held] of [[WORDS, 4.5], [SIGNS, 3], [HELD, 4.5, true]]) for (const [n, grounds] of list) for (const g of grounds) {
    if (!names.has(n) || !g.split("/").every((x) => names.has(x))) continue;
    const under = ground(g);
    rows.push({ what: `--${n} on --${g.replaceAll("/", " over --")}`, r: ratio(over(at(n), under), under), least, held });
  }
  // The keyboard is seen by a ring in --focus and a line in the colour of the words: the better of the two (theme/README.md).
  for (const g of TEN) { const under = ground(g); rows.push({ what: `the ring --focus, or the line --text in it, on --${g}`, r: Math.max(ratio(over(at("focus"), under), under), ratio(over(at("text"), under), under)), least: 3 }); }
  return rows;
}

// ---------------------------------------------------------------- the run

const readme = existsSync(join(here, "README.md")) ? readFileSync(join(here, "README.md"), "utf8") : "";
/** From README.md: a row `| `--name` | what | where |`, where the last cell names the looks by their word. */
const told = new Map([...readme.matchAll(/^\| `--([a-z0-9-]+)` \|.*\| ([^|]+) \|$/gm)].map((m) => [m[1], m[2].split(",").map((s) => s.replaceAll("`", "").trim())]));
let first;
for (const { word, path, older } of FILES) {
  if (!existsSync(path)) { faults.push(`${word}: there is no file ${path}`); continue; }
  const css = readFileSync(path, "utf8"), list = blocks(css, word);
  const base = [...(list.find((b) => b.of.includes(":root"))?.names.keys() ?? [])];
  first ??= base;
  for (const n of first) if (!base.includes(n)) faults.push(`${word}: --${n} is missing`);
  for (const n of base) if (!first.includes(n)) faults.push(`${word}: --${n} is not one of the ${first.length}; it belongs in a block after the first`);
  if (!css.split("--page: light-dark(")[1]?.startsWith(list[0]?.names.get("page")?.[0])) faults.push(`${word}: the first „--page: light-dark(“ of the file is not that of the first block; look.rs reads it as text`);
  for (const [theme, scheme] of [["light", "light"], ["dark", "dark"]]) if (!css.includes(`:root[data-theme="${theme}"] {\n  color-scheme: ${scheme};`)) faults.push(`${word}: no block for data-theme="${theme}"`);

  const names = seen(list, ":root"), more = [...names.keys()].filter((n) => !first.includes(n));
  if (!older) {
    for (const n of more) if (!told.get(n)?.includes(word)) faults.push(`${word}: --${n} is not told in README.md for this look`);
    for (const [n, where] of told) if (where.includes(word) && !names.has(n)) faults.push(`${word}: README.md tells of --${n}, and the file has no such name`);
  }
  if (first.some((n) => !names.has(n))) { console.log(`${word}: not measured, a name is missing`); continue; }
  // The ten: the same names for each, and on <html> the same names of the 106 for each. With none in
  // front the first block holds, and there the names that follow the project are no project's.
  const colours = [...Array(10).keys()].map((i) => String(i + 1)), has = names.has("p");
  if (has) for (const [where, what] of [[(n) => `[data-project-colour="${n}"]`, "colour"], [(n) => `:root[data-project-colour="${n}"]`, "the project in front, colour"]]) {
    const sets = colours.map((n) => seen(list, where(n))), keys = sets.map((s) => [...s.keys()].join());
    keys.forEach((s, i) => { if (!s) faults.push(`${word}: ${what} ${colours[i]} has no names`); else if (keys[0] && s !== keys[0]) faults.push(`${word}: ${what} ${colours[i]} has other names than ${what} 1`); });
    // White and the letter on a colour are the same for all ten, so they are the same with none.
    for (const n of sets[0].keys()) for (const theme of [0, 1]) { const of = sets.map((s) => s.get(n)?.[theme]), i = of.indexOf(names.get(n)?.[theme]); if (i >= 0 && new Set(of).size > 1) faults.push(`${word}: --${n} with no project in front is that of colour ${colours[i]}, ${["light", "dark"][theme]}`); }
  }
  const rows = (has ? ["none", ...colours] : [""]).flatMap((n) => ["light", "dark"].flatMap((theme, i) => measured(seen(list, ":root", `[data-project-colour="${n}"]`, `:root[data-project-colour="${n}"]`), i).map((r) => ({ ...r, where: `${theme}${n && (n === "none" ? ", no project" : `, project ${n}`)}` }))));
  const low = rows.filter((r) => r.r < r.least), under = low.filter((r) => !r.held), held = new Set(low.filter((r) => r.held).map((r) => r.what + r.where.split(",")[0]));
  const lowest = (least) => rows.filter((r) => r.least === least && !r.held).reduce((m, r) => (r.r < m.r ? r : m));
  console.log(`${word}: ${base.length} names${more.length ? ` and ${more.length} more` : ""}; ${rows.length} pairs, ${under.length} under the limit${older && under.length ? " (told, not a fault: VS Code's own)" : ""}; of the 16 of the terminal ${held.size} that xterm.js has to strengthen`);
  for (const [least, what] of [[4.5, "words"], [3, "signs"]]) { const m = lowest(least); console.log(`  lowest of the ${what}: ${m.r.toFixed(2)}, ${m.what}, ${m.where}`); }
  for (const r of older ? [] : under) faults.push(`${word}, ${r.where}: ${r.what} = ${r.r.toFixed(2)}, needs ${r.least}`);
  if (all) for (const r of rows) console.log(`    ${r.r.toFixed(2)}\t${r.where}\t${r.what}`);
}
console.log(faults.length ? `\n${faults.length} wrong:\n  ${faults.join("\n  ")}` : "\nNothing is wrong.");
process.exitCode = faults.length ? 1 : 0;
