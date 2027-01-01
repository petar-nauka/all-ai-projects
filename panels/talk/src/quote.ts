// A passage of an answer as a quotation in the next message. Only texts are here; which passage is
// selected is seen in Quote.svelte.

/** What gives the passage of a selection in this part of the page, in Markdown. The one that draws
 * the text says it. */
export const passages = new WeakMap<Element, (selected: Range) => string>();

/** Every line behind the sign of a quotation. */
export const quoted = (passage: string) =>
  passage
    .split(/\r\n?|\n/)
    .map((line) => (line ? `> ${line}` : ">"))
    .join("\n");

/** Code between two fences that are longer than any in it. */
export function codeQuoted(code: string, language: string) {
  const longest = Math.max(2, ...Array.from(code.matchAll(/`+/g), (run) => run[0].length));
  const fence = "`".repeat(longest + 1);
  return `${fence}${language}\n${code.replace(/\n$/, "")}\n${fence}`;
}

/** What is put at this place of the line, so that the quotation stands on lines of its own and what
 * comes after it is not a part of it. */
export const placed = (text: string, at: number, quotation: string) => `${at && text[at - 1] !== "\n" ? "\n" : ""}${quotation}\n\n`;
