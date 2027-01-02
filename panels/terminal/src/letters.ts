// The letters of a terminal and the height of its rows. xterm.js draws by itself and wants numbers;
// a look says both in points, as the names --f-terminal-letters and --f-terminal-row. What the user
// wants more or less than that is --terminal-letters-more.

export type Letters = { fontSize: number; lineHeight: number };

export const FAMILY = '"Cascadia Mono", Consolas, monospace';
/** What a terminal has when no look says anything: rows as high as the letters are. */
export const LETTERS: Letters = { fontSize: 14, lineHeight: 1 };

const points = (text: string) => Number(/^\s*(-?\d+(?:\.\d+)?)px\s*$/.exec(text)?.[1] ?? 0);
const MORE = "--terminal-letters-more";
/** The window keeps the number. After it `terminalLook()` tells the terminals. */
export const terminalLetters = (more: number) => document.documentElement.style.setProperty(MORE, `${more}px`);

/** The numbers for xterm.js. `name` gives the value of a name, or "" for one that is not given;
 * `high` is the height of the letters of this size; `ratio` the points of the screen in one of the
 * page. xterm.js 6.0 wants the row as so many times the height of the letters, which it has rounded
 * up, and rounds the row down: so a little more than the wanted row is asked. */
export function lettersOf(name: (name: string) => string, high: (size: number) => number, ratio: number): Letters {
  const own = Math.max(0, points(name("--f-terminal-letters"))) || LETTERS.fontSize;
  const fontSize = own + points(name(MORE));
  // The rows grow with their letters.
  const row = (Math.max(0, points(name("--f-terminal-row"))) * fontSize) / own;
  if (!row) return { fontSize, lineHeight: LETTERS.lineHeight };
  return { fontSize, lineHeight: Math.max(1, (Math.round(row * ratio) + 0.01) / Math.ceil(high(fontSize) * ratio)) };
}

let pen: OffscreenCanvasRenderingContext2D | null | undefined;
/** The height of the letters of this size, asked in the way of xterm.js 6.0 (`CharSizeService`). */
export function heightOf(size: number) {
  pen ??= new OffscreenCanvas(1, 1).getContext("2d")!;
  pen.font = `${size}px ${FAMILY}`;
  const { fontBoundingBoxAscent, fontBoundingBoxDescent } = pen.measureText("W");
  return fontBoundingBoxAscent + fontBoundingBoxDescent;
}
