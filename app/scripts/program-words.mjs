// Every text of the program that stands alone, in both languages, with where it stands: for a test that a name
// of a button, given on a page for the user, is the one that the button has.
import { readdirSync } from "node:fs";
import { join, relative } from "node:path";

/** As `pairOf` of words/both.ts, which a panel may have by a link, and then it is another one with a sign of its own. */
const pairOf = (words) => words[Object.getOwnPropertySymbols(words).find((sign) => sign.description === "the two languages")];

const root = join(import.meta.dirname, "../..");
const found = (folder, deep = true) =>
  readdirSync(join(root, folder), { withFileTypes: true }).flatMap((one) =>
    one.isDirectory() ? (deep ? found(`${folder}/${one.name}`) : []) : /words\.ts$/i.test(one.name) ? [`${folder}/${one.name}`] : [],
  );
/** The files of words: those of the window and those of each panel. */
export const FILES = ["app/src/lib", ...readdirSync(join(root, "panels"), { withFileTypes: true }).filter((one) => one.isDirectory()).map((one) => `panels/${one.name}/src`)].flatMap((folder) => found(folder));

function texts(words, at, all) {
  const [bg, en] = pairOf(words);
  for (const name of Object.keys(bg)) {
    const where = `${at}.${name}`;
    if (typeof bg[name] === "string") all.push({ where, bg: bg[name], en: en[name] });
    // A button that is called in one of two ways: both are its names.
    else if (typeof bg[name] === "function" && bg[name].length === 1)
      for (const given of [true, false])
        try {
          const [one, other] = [bg[name](given), en[name](given)];
          if (!/true|false/.test(one + other)) all.push({ where: `${where}(${given})`, bg: one, en: other });
        } catch {
          // It wants something else than yes or no.
        }
    else if (typeof bg[name] === "object") texts(words[name], where, all);
  }
}

/** `pages`: opened by `openPages`, because some of the files are found only through the window. */
export async function wordsOf(pages) {
  const all = [];
  for (const file of FILES) {
    const inside = await pages.load(relative(join(root, "app/src"), join(root, file)).replaceAll("\\", "/"));
    for (const [name, words] of Object.entries(inside)) if (words && typeof words === "object" && pairOf(words)) texts(words, `${file}:${name}`, all);
  }
  return all;
}
