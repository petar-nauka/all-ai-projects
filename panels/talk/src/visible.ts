/** Signs that have no picture, or that turn the direction of the letters around. The same as `is_hidden_sign` in
 * core/src/view.rs: `hidden-signs.json` holds both to one list. */
const HIDDEN = /\r(?!\n)|(?![\r\n\t])[\p{Cc}\p{Cf}\p{Zl}\p{Zp}\u115f\u1160\u2065\u2800\u3164\uffa0]/gu;
/** The sign that joins several pictures into one, as in a family, hides nothing. */
const JOINER = /[\p{Extended_Pictographic}\p{Emoji_Modifier}\ufe0f]\u200d(?=\p{Extended_Pictographic})/gu;

const written = (sign: string) => `⟨U+${sign.codePointAt(0)!.toString(16).toUpperCase().padStart(4, "0")}⟩`;

/** A text in which nothing is hidden: such signs are written out. What is allowed is then what
 * is seen. */
export const visible = (text: string) => text.replace(HIDDEN, written);

/** The hidden signs in a text to be read, each with its place and the way it is written out. */
export function signs(text: string): { at: number; sign: string; written: string }[] {
  const joiners = new Set(Array.from(text.matchAll(JOINER), (m) => m.index + m[0].length - 1));
  return Array.from(text.matchAll(HIDDEN), (m) => ({ at: m.index, sign: m[0], written: written(m[0]) })).filter(
    ({ at }) => !joiners.has(at),
  );
}

/** Puts the signs of `source` back in a part of it that was shown with them written out. */
export function asWritten(shown: string, source: string): string {
  if (source.includes("⟨U+")) return shown;
  return shown.replace(/⟨U\+([0-9A-F]{4,6})⟩/g, (all, number) => {
    const sign = String.fromCodePoint(parseInt(number, 16));
    return source.includes(sign) ? sign : all;
  });
}
