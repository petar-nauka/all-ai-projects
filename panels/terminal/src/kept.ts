// What a terminal shows, as text that can be kept: letters, new lines and the commands for
// colours, and nothing that a terminal answers. xterm.js gives each cell; no package is needed.
import type { IBufferCell, Terminal } from "@xterm/xterm";
import { LARGEST } from "./starts";
import { W } from "./words";

/** The page is held for no longer than this at once, in milliseconds. */
const SLICE = 8;

const letters = new TextEncoder();

/** From the last line up, until the text is too large: then the oldest lines are left out. A line
 * that the terminal wrapped is one line again. A full terminal is read in many small parts; the
 * screen is in the first, and what is above it only moves up meanwhile. */
export async function textOf(term: Terminal): Promise<{ text: string; cut: boolean }> {
  const buffer = term.buffer.active;
  let from = performance.now();
  const cell = buffer.getNullCell();
  const found: string[] = [];
  let size = 0;
  for (let y = buffer.length - 1; y >= 0; y--) {
    if (performance.now() - from > SLICE && term.buffer.active.type === buffer.type) {
      // The mark goes with its row. It is lost when the row is: then nothing is left above it.
      const mark = term.registerMarker(y - buffer.baseY - buffer.cursorY);
      await new Promise((r) => setTimeout(r));
      y = mark?.line ?? -1;
      mark?.dispose();
      from = performance.now();
    }
    const line = buffer.getLine(y);
    if (!line) break;
    let row = "";
    let now = "";
    let end = line.length;
    while (end > 0 && !line.getCell(end - 1, cell)!.getChars()) end--;
    // Under the last text the screen is empty.
    if (!end && !found.length) continue;
    for (let x = 0; x < end; x++) {
      line.getCell(x, cell);
      // The second half of a wide sign.
      if (!cell.getWidth()) continue;
      const style = cell.isAttributeDefault() ? "" : styleOf(cell);
      if (style !== now) row += `\x1b[0${(now = style)}m`;
      const sign = cell.getChars();
      row += sign < " " || (sign >= "\x7f" && sign < "\xa0") ? " " : sign;
    }
    // Each row begins and ends with the usual colours, so any of them can be the first.
    if (now) row += "\x1b[0m";
    // What the terminal wrapped is one line, and is wrapped again by the width it is shown in.
    if (found.length && !buffer.getLine(y + 1)?.isWrapped) row += "\n";
    size += letters.encode(row).length;
    if (size > LARGEST) return { text: found.reverse().join(""), cut: true };
    found.push(row);
  }
  return { text: found.reverse().join(""), cut: false };
}

/** Blinking is left out: it would draw all the time. */
function styleOf(cell: IBufferCell) {
  let style = "";
  if (cell.isBold()) style += ";1";
  if (cell.isDim()) style += ";2";
  if (cell.isItalic()) style += ";3";
  if (cell.isUnderline()) style += ";4";
  if (cell.isInverse()) style += ";7";
  if (cell.isInvisible()) style += ";8";
  if (cell.isStrikethrough()) style += ";9";
  if (cell.isOverline()) style += ";53";
  if (!cell.isFgDefault()) style += colour(cell.getFgColor(), cell.isFgRGB(), 30);
  if (!cell.isBgDefault()) style += colour(cell.getBgColor(), cell.isBgRGB(), 40);
  return style;
}

function colour(n: number, rgb: boolean, first: number) {
  if (rgb) return `;${first + 8};2;${n >> 16};${(n >> 8) & 255};${n & 255}`;
  return n < 8 ? `;${first + n}` : n < 16 ? `;${first + 52 + n}` : `;${first + 8};5;${n}`;
}

/** The day and the hour of the keeping. */
export function dayAndHour(at: number): [day: string, hour: string] {
  const day = new Date(at);
  const two = (n: number) => `${n}`.padStart(2, "0");
  return [W.before.day(two(day.getDate()), two(day.getMonth() + 1), `${day.getFullYear()}`), `${two(day.getHours())}:${two(day.getMinutes())}`];
}

const turns = new Map<string, Promise<unknown>>();

/** When everything that was asked so far is on the disk. */
export const allTurns = () => Promise.allSettled(turns.values());

/** One at a time for each place, in the order they were asked: a text that is still being
 * written when the place is forgotten does not come back. */
export function inTurn<T>(place: string, job: () => Promise<T>): Promise<T> {
  const mine = (turns.get(place) ?? Promise.resolve()).then(job, job);
  turns.set(place, mine);
  const over = () => void (turns.get(place) === mine && turns.delete(place));
  mine.then(over, over);
  return mine;
}
