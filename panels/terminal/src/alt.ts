// Keys told to the console of Windows as keys and not as characters: Alt and a letter, a digit, a
// sign or Backspace, and Esc.
//
// xterm.js 6.0 sends ESC and the letter. For a program that reads keys and not bytes, the console
// looks that letter up in the layout that is on. A Bulgarian one has no Latin letters, so the
// program gets the letter with Ctrl, Alt and Shift and with no known key: Codex takes that for a
// letter typed with the right Alt, and writes it.
//
// So the key is told as Windows Terminal tells it: its number, its place on the keyboard, its
// character, down or up, what is held, how many times. A program that reads bytes gets the same ESC
// and letter from the console as before.
//
// It has to be all of them. After the first key in this form the console takes a lone ESC, and ESC
// with a sign that can begin a command, for a part of something longer, and waits for the rest: Esc
// would not arrive, and the next key would have Alt.

/** The keys of the English layout, row by row, with the place of the first one of each row. */
const ROWS: [string, number][] = [["1234567890", 2], ["QWERTYUIOP", 16], ["ASDFGHJKL", 30], ["ZXCVBNM", 44]];
/** What the digits from 0 on write with Shift. */
const SHIFTED = ")!@#$%^&*(";
/** The other keys: the place, and what each writes alone and with Shift. The numbers are those that
 * Windows and xterm.js have for the English layout. */
const OTHERS: Record<number, [number, string, string]> = {
  8: [14, "\b", "\b"],
  186: [39, ";", ":"],
  187: [13, "=", "+"],
  188: [51, ",", "<"],
  189: [12, "-", "_"],
  190: [52, ".", ">"],
  191: [53, "/", "?"],
  192: [41, "`", "~"],
  219: [26, "[", "{"],
  220: [43, "\\", "|"],
  221: [27, "]", "}"],
  222: [40, "'", '"'],
};
/** As the console counts what is held. */
const [ALT, SHIFT] = [0x02, 0x10];

type Key = Pick<KeyboardEvent, "keyCode" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey" | "getModifierState">;

/** Pressed and let go. */
const told = (number: number, place: number, sign: string, held: number) =>
  [1, 0].map((down) => `\x1b[${number};${place};${sign.charCodeAt(0)};${down};${held};1_`).join("");

export const ESC = told(27, 1, "\x1b", 0);

function placeAndSign(number: number, shift: boolean): [number, string] | undefined {
  const other = OTHERS[number];
  if (other) return [other[0], other[shift ? 2 : 1]];
  const name = String.fromCharCode(number);
  for (const [row, first] of ROWS) {
    const at = row.indexOf(name);
    if (at < 0) continue;
    const digit = /\d/.test(name);
    return [first + at, digit ? (shift ? SHIFTED[Number(name)]! : name) : shift ? name : name.toLowerCase()];
  }
}

/** The key with Alt, or nothing when it is not one of these. The right Alt of a layout that writes
 * with it is left alone: Windows tells of it as Ctrl and Alt, or by a name of its own. */
export function altKey(e: Key) {
  if (!e.altKey || e.ctrlKey || e.metaKey || e.getModifierState("AltGraph")) return;
  const found = placeAndSign(e.keyCode, e.shiftKey);
  return found && told(e.keyCode, ...found, ALT + (e.shiftKey ? SHIFT : 0));
}
