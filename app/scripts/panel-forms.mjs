// What a look gives a panel stands in three places that must say the same: the styles of the
// panels, the README.md of `theme/looks/panels/<panel>/`, and there a file for each look.
//   node app/scripts/panel-forms.mjs [panel ...]     says what is wrong, and ends with 1 when something is
// `npm test` asks the same of all of them: looks.test.mjs.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { SEVEN } from "./contrast.mjs";

const read = (...path) => readFileSync(join(...path), "utf8").replace(/\r\n/g, "\n");
const folders = (path) => (existsSync(path) ? readdirSync(path).filter((name) => statSync(join(path, name)).isDirectory()) : []);
/** Without comments: a name that is only told about is not read. */
const bare = (text) => text.replace(/\/\*[^]*?\*\/|<!--[^]*?-->|^\s*\/\/.*$/gm, "");
const namesIn = (text) => new Set(text.match(/--f-[a-z][\w-]*[a-z\d]/g));
const without = (some, others) => [...some].filter((name) => !others.has(name)).sort();
/** Every declaration of a file, with the number of the block in which it stands. */
const declared = (css) =>
  css.split("}").flatMap((block, at) => [...block.slice(block.lastIndexOf("{") + 1).matchAll(/([\w-]+)\s*:\s*([^;]+)/g)].map(([, name, value]) => ({ at, name, value })));

/** Everything that is wrong, one sentence each. `theme` is project-desk/theme, `panels` project-desk/panels. */
export function panelFaults(theme, panels, only = []) {
  const looks = join(theme, "looks");
  const faults = [];
  const given = folders(join(looks, "panels"));
  const window = new Set(declared(bare(read(looks, "forms.css"))).map((one) => one.name));
  const sources = folders(panels).flatMap((panel) =>
    (existsSync(join(panels, panel, "src")) ? readdirSync(join(panels, panel, "src"), { recursive: true }) : [])
      .filter((file) => /\.(svelte|css|ts)$/.test(file))
      .map((file) => ({ file: `panels/${panel}/src/${file.replaceAll("\\", "/")}`, text: bare(read(panels, panel, "src", file)) })),
  );
  const of = (name) => given.find((panel) => name.startsWith(`--f-${panel}-`));

  for (const { file, text } of only.length ? [] : sources)
    for (const name of namesIn(text)) if (!of(name)) faults.push(`${file} reads ${name}, and no folder of theme/looks/panels/ has names that begin so`);
  for (const name of window) if (of(name)) faults.push(`forms.css: ${name} begins as a name of the panel ${of(name)}`);

  for (const panel of given.filter((one) => !only.length || only.includes(one))) {
    const here = `theme/looks/panels/${panel}`;
    const own = (names) => new Set([...names].filter((name) => of(name) === panel));
    if (!existsSync(join(panels, panel, "src"))) faults.push(`${here}: there is no such panel`);
    const files = readdirSync(join(looks, "panels", panel));
    for (const file of files)
      if (file !== "README.md" && !SEVEN.some((look) => file === `${look}.css`)) faults.push(`${here}/${file}: not the name of a look, so it is never in force`);
    const told = files.includes("README.md") ? own(namesIn(read(looks, "panels", panel, "README.md"))) : null;
    if (!told) faults.push(`${here}: README.md is missing`);

    const reads = new Set();
    for (const { file, text } of sources) {
      for (const name of own(namesIn(text))) reads.add(name);
      for (const [, name] of text.matchAll(/var\(\s*(--f-[\w-]+)\s*\)/g)) if (of(name) === panel) faults.push(`${file}: ${name} has no second value, so the two older looks would draw nothing there`);
    }
    if (told) for (const name of without(reads, told)) faults.push(`${name}: a panel reads it, and ${here}/README.md does not list it`);
    if (told) for (const name of without(told, reads)) faults.push(`${name}: ${here}/README.md lists it, and no panel reads it`);

    for (const look of SEVEN.filter((one) => files.includes(`${one}.css`))) {
      const file = `${here}/${look}.css`;
      const all = declared(bare(read(looks, "panels", panel, `${look}.css`)));
      const colours = new Set(declared(bare(read(looks, `colours-${look}.css`))).map((one) => one.name));
      const mine = new Set(all.map((one) => one.name));
      const seen = new Set();
      for (const { at, name, value } of all) {
        if (!name.startsWith("--")) faults.push(`${file}: ${name} is a rule, and only names are given here`);
        else if (of(name) !== panel) faults.push(`${file}: ${name} is not a name of this panel`);
        else if (!reads.has(name)) faults.push(`${file}: ${name} is given, and no panel reads it`);
        if (/^(inherit|unset|revert|revert-layer)$/.test(value.trim())) faults.push(`${file}: ${name} is given as ${value.trim()}, which gives nothing: leave the name out`);
        if (seen.has(`${at} ${name}`)) faults.push(`${file}: ${name} is given twice in one block`);
        seen.add(`${at} ${name}`);
        for (const [, used] of value.matchAll(/var\(\s*(--[\w-]+)/g))
          if (!colours.has(used) && !window.has(used) && !mine.has(used)) faults.push(`${file}: ${name} uses ${used}, which this look does not have`);
        const colour = /#(?!0000\b)[\da-f]{3,8}\b|\b(?:rgba?|hsla?|hwb|oklch|oklab|lch|lab)\(/i.exec(value)?.[0];
        if (colour && !name.includes("shadow")) faults.push(`${file}: ${name} has a colour of its own, ${colour}: only a shadow may`);
      }
    }
  }
  return faults;
}

if (process.argv[1] === import.meta.filename) {
  const root = join(import.meta.dirname, "../..");
  const faults = panelFaults(join(root, "theme"), join(root, "panels"), process.argv.slice(2));
  console.log(faults.join("\n") || "Nothing is wrong.");
  process.exitCode = faults.length ? 1 : 0;
}
