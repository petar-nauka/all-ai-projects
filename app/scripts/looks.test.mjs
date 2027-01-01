// The names of the forms of the window stand in four places that must say the same: the styles of
// the window, forms.css, the file of each of the seven looks, and the list FORMS.md. Those of the
// panels stand in three: see panel-forms.mjs.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { SEVEN } from "./contrast.mjs";
import { panelFaults } from "./panel-forms.mjs";

const app = join(import.meta.dirname, "..");
const looks = join(app, "../theme/looks");
const read = (...path) => readFileSync(join(...path), "utf8").replace(/\r\n/g, "\n");
const plain = (css) => css.replace(/\/\*[^]*?\*\//g, "");
const given = (css) => [...plain(css).matchAll(/^\s*(--f-[\w-]+):/gm)].map((m) => m[1]);
const names = (text) => new Set(text.match(/--f-[a-z][\w-]*[a-z\d]/g));
const without = (some, others) => [...new Set(some)].filter((n) => !new Set(others).has(n));

const all = given(read(looks, "forms.css"));
const inWindow = readdirSync(join(app, "src"), { recursive: true })
  .filter((f) => /\.(svelte|css|ts)$/.test(f))
  .map((f) => read(app, "src", f))
  .join("\n");

test("no name is given twice", () => assert.deepEqual(all.filter((n, at) => all.indexOf(n) !== at), []));

test("the window reads the names of forms.css, and all of them", () => {
  const used = names(inWindow);
  assert.deepEqual([without(used, all), without(all, [...used, ...names(plain(read(looks, "forms.css")).replace(/^\s*--f-[\w-]+:/gm, ""))])], [[], []]);
});

test("FORMS.md tells of every name, and of no other", () => {
  const told = names(read(looks, "FORMS.md"));
  assert.deepEqual([without(all, told), without(told, all)], [[], []]);
});

for (const look of SEVEN)
  test(`the forms of ${look}: names of forms.css, colours of its own file, no colour as a value but in a shadow`, () => {
    const css = plain(read(looks, `forms-${look}.css`));
    const colours = new Set(plain(read(looks, `colours-${look}.css`)).match(/--[\w-]+(?=:)/g));
    const own = given(css);
    assert.deepEqual([without(own, all), own.filter((n, at) => own.indexOf(n) !== at)], [[], []]);
    assert.deepEqual([...css.matchAll(/var\((--[\w-]+)/g)].map((m) => m[1]).filter((n) => !colours.has(n)), []);
    const coloured = css.split("\n").filter((l) => /#[\da-f]{3}/i.test(l) && !/shadow:|-mark:/.test(l) && !/linear-gradient\(#0000/.test(l));
    assert.deepEqual(coloured, []);
  });

test("what the window styles in the overview panel is still called so there", () => {
  const mark = read(app, "../panels/overview/src/SessionMark.svelte");
  assert.deepEqual([/<span class="mark"/, /<i style:color=/, /<time /].map((what) => what.test(mark)), [true, true, true]);
});

test("the look says how to read a gap: a whole number of points", () => {
  for (const file of ["forms.css", ...SEVEN.map((l) => `forms-${l}.css`)]) {
    const gap = /--f-between: ([^;]+);/.exec(read(looks, file))?.[1];
    assert.match(gap ?? "7px", /^\d+px$/, file);
  }
});

test("the head over the tabs of the files gives back its whole height, and nothing around it has a position", () => {
  for (const look of SEVEN) {
    const css = plain(read(looks, `forms-${look}.css`));
    const [back, head] = ["tabs-head-back", "part-head"].map((n) => new RegExp(`--f-${n}: ([^;]+);`).exec(css)?.[1]);
    assert.equal(back, `-${head}`, look);
  }
  const rules = [...plain(read(app, "src/lib/ProjectView.svelte")).matchAll(/\.tabbed[^{]*\{([^}]*)\}/g)].map((m) => m[1]);
  assert.deepEqual([rules.length > 0, rules.filter((r) => /position:/.test(r))], [true, []]);
});

test("the names of the panels: read, listed and given are the same", () => {
  assert.deepEqual(panelFaults(join(looks, ".."), join(app, "../panels")), []);
});

test("the window takes the files of the panels by a pattern that finds them all, after its own forms", () => {
  const source = read(app, "src/lib/look.svelte.ts");
  assert.match(source, /import\.meta\.glob<string>\("\.\.\/\.\.\/\.\.\/theme\/looks\/panels\/\*\/\*\.css", \{ query: "\?inline", import: "default", eager: true \}\)/);
  assert.match(source, /\[LOOKS\[colours\], \.\.\.Object\.keys\(PANELS\)/);
});

// Each on a small theme and panel made here, and each must be told by its own words.
const MADE = {
  "theme/looks/forms.css": ":root {\n  --f-ground: var(--page);\n}\n",
  "theme/looks/colours-project.css": ":root {\n  --page: light-dark(#FFFFFF, #000000);\n  --p: light-dark(#3847A1, #96ACFE);\n}\n",
  "theme/looks/panels/talk/README.md": "Names begin with `--f-talk-…`.\n\n| `--f-talk-said` | Your words |\n| `--f-talk-shadow` | Under them |\n",
  "theme/looks/panels/talk/project.css": ":root {\n  --f-talk-said: var(--p); /* not #123456 */\n  --f-talk-shadow: 0 1px 2px #00000040;\n}\n\n[data-project-colour] {\n  --f-talk-said: var(--p);\n}\n",
  "panels/talk/src/Said.svelte": "<!-- --f-talk-told -->\n<style>\n  p {\n    background: var(--f-talk-said, var(--chosen));\n    box-shadow: var(--f-talk-shadow, none);\n  }\n</style>\n",
};
const README = "theme/looks/panels/talk/README.md";
const GIVEN = "theme/looks/panels/talk/project.css";
const DRAWN = "panels/talk/src/Said.svelte";
for (const [what, file, from, to, told] of [
  ["nothing, when all is well", README, "", "", null],
  ["a name that is read and not listed", README, "| `--f-talk-shadow` | Under them |\n", "", "--f-talk-shadow: a panel reads it, and"],
  ["a name that is listed and not read", README, "Under them |\n", "Under them |\n| `--f-talk-old` | Gone |\n", "--f-talk-old: theme/looks/panels/talk/README.md lists it"],
  ["a name that is given and not read", GIVEN, "  --f-talk-shadow", "  --f-talk-sayd: none;\n  --f-talk-shadow", "--f-talk-sayd is given, and no panel reads it"],
  ["a name with no second value", DRAWN, "var(--f-talk-shadow, none)", "var(--f-talk-shadow)", "has no second value"],
  ["a name with no folder", DRAWN, "    box-shadow", "    margin: var(--f-tolk-space, 0);\n    box-shadow", "reads --f-tolk-space, and no folder"],
  ["a name of the window that a panel file gives", GIVEN, "  --f-talk-shadow", "  --page: none;\n  --f-talk-shadow", "--page is not a name of this panel"],
  ["a rule instead of a name", GIVEN, "[data-project-colour] {", ".talk {\n  color: red;\n}\n[data-project-colour] {", "color is a rule"],
  ["a colour of its own", GIVEN, "--f-talk-said: var(--p); /*", "--f-talk-said: #3847A1; /*", "has a colour of its own, #3847A1"],
  ["a colour that the look does not have", GIVEN, "--f-talk-said: var(--p); /*", "--f-talk-said: var(--said); /*", "uses --said, which this look does not have"],
  ["a word that gives nothing", GIVEN, "  --f-talk-shadow: 0 1px 2px #00000040;", "  --f-talk-shadow: inherit;", "--f-talk-shadow is given as inherit"],
  ["a name twice in one block", GIVEN, "  --f-talk-shadow", "  --f-talk-said: none;\n  --f-talk-shadow", "--f-talk-said is given twice"],
  ["a name of the window that begins as one of a panel", "theme/looks/forms.css", "--f-ground", "--f-talk-ground", "--f-talk-ground begins as a name of the panel talk"],
  ["a file that is no look", "theme/looks/panels/talk/projekt.css", null, ":root {}\n", "projekt.css: not the name of a look"],
  ["a folder that is no panel", "theme/looks/panels/tolk/README.md", null, "Nothing yet.\n", "theme/looks/panels/tolk: there is no such panel"],
])
  test(`the names of the panels, found on a copy: ${what}`, () => {
    const copy = mkdtempSync(join(tmpdir(), "project-desk-looks-"));
    try {
      for (const [path, text] of Object.entries(from === null ? { ...MADE, [file]: to } : MADE)) {
        if (from && path === file) assert.ok(text.includes(from), `${file} has no ${from}`);
        mkdirSync(dirname(join(copy, path)), { recursive: true });
        writeFileSync(join(copy, path), from && path === file ? text.replace(from, () => to) : text);
      }
      const faults = panelFaults(join(copy, "theme"), join(copy, "panels"));
      assert.equal(faults.length, told ? 1 : 0, faults.join("\n"));
      if (told) assert.ok(faults[0].includes(told), faults[0]);
    } finally {
      rmSync(copy, { recursive: true });
    }
  });
