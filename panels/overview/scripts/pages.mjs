// The pages of a panel drawn without a window, for the test of its two languages. One for the panels, as
// `outside.mjs` is. What a page gets from a bridge or from a press is put in by `given`:
// `files` has the source of a module that stands in the place of another one, or its path, by the file that
// asks for it ("" for any) and by the name that it asks for; `starts` has what stands in a file and what is to
// stand there instead. Both can read `globalThis.deskGiven`: the last part of the page that is drawn.
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createServer } from "vite";

const isPath = (source) => /\.(svelte|mjs)$/.test(source);
const put = ({ files = {}, starts = {} }) => ({
  name: "given",
  enforce: "pre",
  resolveId(name, importer = "") {
    for (const file of [basename(importer), ""]) {
      const source = files[file]?.[name];
      if (source !== undefined) return isPath(source) ? source.replaceAll("\\", "/") : `\0given:${file}:${name}:js`;
    }
  },
  load(id) {
    const [, file, name] = /^\0given:([^:]*):(.*):js$/.exec(id) ?? [];
    return name && files[file][name];
  },
  transform(code, id) {
    return starts[basename(id)]?.reduce((now, [from, to]) => {
      assert.ok(now.includes(from), `${id} no longer has ${from}`);
      return now.replace(from, () => to);
    }, code);
  },
});

/** What it gives while the language of the window is this one. */
export async function inLanguage(language, what) {
  const before = globalThis.deskLanguage;
  globalThis.deskLanguage = () => language;
  try {
    return await what();
  } finally {
    globalThis.deskLanguage = before;
  }
}

export async function openPages(panel, given) {
  const cacheDir = mkdtempSync(join(tmpdir(), "desk-pages-"));
  const vite = await createServer({
    root: panel, configFile: false, plugins: [put(given), svelte({ configFile: false })], cacheDir,
    resolve: { dedupe: ["svelte", "desk-words"], preserveSymlinks: true },
    logLevel: "error", appType: "custom", server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    optimizeDeps: { noDiscovery: true }, ssr: { noExternal: [/^desk-/] },
  });
  const { render } = await vite.ssrLoadModule("svelte/server");
  const load = (file) => vite.ssrLoadModule(`/src/${file}`);
  return {
    load,
    /** The page as it is drawn, without what Svelte writes for itself. */
    async draw([, file, props, given]) {
      const page = (await load(file)).default;
      globalThis.deskGiven = given;
      return render(page, { props }).body.replace(/<!--.*?-->/gs, "").replace(/\s+/g, " ");
    },
    async close() {
      delete globalThis.deskGiven;
      await vite.close();
      rmSync(cacheDir, { recursive: true, force: true });
    },
  };
}

/** The buttons of a page: `[data-do, its words or else its name for the reader]`. */
export const buttonsOf = (page) =>
  [...page.matchAll(/<button([^>]*)>(.*?)<\/button>/gs)].map(([, given, words]) => [/data-do="([^"]*)"/.exec(given)?.[1], words.replace(/<[^>]*>/g, "").trim() || (/aria-label="([^"]*)"/.exec(given)?.[1] ?? "")]);

/** No button on these pages is without words, in both languages. */
export async function noBlankButton(pages, all) {
  let seen = 0;
  for (const page of all)
    for (const language of ["bg", "en"])
      for (const [what, words] of buttonsOf(await inLanguage(language, () => pages.draw(page)))) {
        assert.ok(words && words !== "undefined", `${page[0]}, ${language}: „${what}“ is blank`);
        seen += 1;
      }
  assert.ok(seen, "no button was drawn");
}

const CYRILLIC = /[Ѐ-ӿ]/;
/** Each of these pages, `[name, file, props, given]`, has words in both languages or in none, and not one
 * Bulgarian letter in the English, but for `allowed`. */
export async function bothLanguages(pages, all, allowed = "") {
  for (const page of all) {
    const draw = (language) => inLanguage(language, () => pages.draw(page));
    const [bg, en] = [await draw("bg"), await draw("en")];
    const words = en.replace(/ (?!title=|aria-label=|placeholder=)[\w-]+="[^"]*"/g, "").replace(/<\/?\w+|>/g, "");
    if (CYRILLIC.test(bg)) assert.match(words, /[a-z]/i, `${page[0]}: nothing in English`);
    assert.doesNotMatch(allowed ? en.replaceAll(allowed, "") : en, CYRILLIC, page[0]);
  }
}
