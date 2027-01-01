// Every text that a person reads stands in two languages, one beside the other. A text that is missing in one
// of them, or is there in one alone, does not pass `npm run check`. No package from outside, no file read at the
// start. The panels that the window has by a link, and `talk`, take it as `desk-words`; the others by its path.

export type Language = "bg" | "en";

declare global {
  /** Set once by the window: see language.svelte.ts. Global, because some panels reach this file by a link and
   * would otherwise have a language of their own. */
  var deskLanguage: (() => Language) | undefined;
}

export const language = (): Language => globalThis.deskLanguage?.() ?? "bg";

/** The name of the program, changed in all its places by `name.mjs`. It stands in no text of its own. A name does
 * not differ by language, so this may be put in a text that is made once. In an English sentence it reads as a
 * description of something else: there it is “the app”, or the name in quotation marks where a stranger has to
 * know which program is meant. */
export const NAME = "All AI Projects";

type Text = string | ((...given: never[]) => string);
export interface Texts {
  [name: string]: Text | Texts;
}
/** The same names, and for a text with something put in it the same things in the same order. */
type Same<T> = { [K in keyof T]: T[K] extends string ? string : T[K] extends (...given: never[]) => string ? T[K] : Same<T[K]> };

const PAIR = Symbol("the two languages");

/** The texts in the language of now. Each is asked anew where it is used, so a page that shows it draws it
 * again when the language is changed: never put one in a constant that is made only once. */
export function inBoth<T extends Texts>(bg: T, en: Same<NoInfer<T>>): Same<T> {
  const all = {};
  for (const name of Object.keys(bg)) {
    const [one, other] = [bg[name]!, (en as Texts)[name]!];
    const inside = typeof one === "object" ? inBoth(one, other as Texts) : null;
    Object.defineProperty(all, name, { enumerable: true, get: () => inside ?? (language() === "bg" ? one : other) });
  }
  Object.defineProperty(all, PAIR, { value: [bg, en] });
  return all as Same<T>;
}

const GAP = "\u0000";
/** A sentence in which something is drawn in its own way: the words before it and after it. It stands in
 * another place in each language, so the sentence is not cut in the page. */
export const around = (say: (what: string) => string) => {
  const [before = "", after = ""] = say(GAP).split(GAP);
  return { before, after };
};
/** The same with several things: the sentence in its pieces, with the number of the thing where it stands. */
export const pieces = (things: number, say: (...what: string[]) => string): (string | number)[] => {
  const marks = Array.from({ length: things }, (_, n) => String.fromCharCode(0xe000 + n));
  return say(...marks)
    .split(/([\ue000-\ue00f])/)
    .filter(Boolean)
    .map((piece) => (marks.includes(piece) ? marks.indexOf(piece) : piece));
};

/** For the check of the texts. */
export const pairOf = (words: object) => (words as { [PAIR]?: [Texts, Texts] })[PAIR];

/** „1 файл“ and „3 файла“; both languages have two forms, and 21 takes the second in both. */
export const count = (n: number, one: string, many: string) => `${number(n)} ${n === 1 ? one : many}`;

/** One for each language, made when it is first needed. The English is that of Britain: the day before the
 * month, and 24 hours. */
const PLACE = { bg: "bg", en: "en-GB" } as const;
const each = <T>(make: (place: string) => T) => {
  const made: Partial<Record<Language, T>> = {};
  return () => (made[language()] ??= make(PLACE[language()]));
};
const numbers = each((place) => new Intl.NumberFormat(place));
export const number = (n: number) => numbers().format(n);
/** Names in order, with numbers as numbers. */
export const inOrder = each((place) => new Intl.Collator(place, { numeric: true, sensitivity: "base" }));
