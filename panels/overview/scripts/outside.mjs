// What a panel loads by path from outside its own folder. The window reaches this panel through a
// link in its `node_modules` and keeps to the link (`preserveSymlinks`), so there such a path leads
// into the folder of the window, to nothing, and its build stops.
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

/** `from "…"`, `import "…"`, `import("…")`, and in a style `@import "…"` and `url(…)`. */
const LOADS = /(?:\bfrom|\bimport|\burl)\s*\(?\s*(["'`]?)(\.{1,2}\/[^"'`)\s]+)\1/g;

/** Each as „file:line: path“; `src` is the folder that the window takes, `panel` the whole one. */
export function outsideOf(panel, src = join(panel, "src")) {
  return readdirSync(src, { recursive: true, withFileTypes: true })
    .filter((one) => one.isFile() && /\.(svelte|ts|js|mjs|css)$/.test(one.name))
    .flatMap((one) => {
      const file = join(one.parentPath, one.name);
      const text = readFileSync(file, "utf8");
      return [...text.matchAll(LOADS)]
        .filter(([, , path]) => relative(resolve(panel), resolve(dirname(file), path)).startsWith(".."))
        .map((found) => `${relative(panel, file).replaceAll("\\", "/")}:${text.slice(0, found.index).split("\n").length}: ${found[2]}`);
    });
}
