// What a person types as the name of a file or a folder.
import { W } from "./words.ts";

/** An ending of a file: `.md`, `.txt`, `.html`. The 0 of „Версия 2.0“ is none. */
const ENDING = /[^\s.]\.[a-z][a-z\d]{0,9}$/i;

/** The field holds a name whose ending stands after the caret, so that only the rest is typed.
 * Who types the ending too gets it once: `kept` goes away as soon as what stands before the caret
 * has an ending of its own. */
export function oneEnding(value: string, caret: number, kept: string): string {
  const typed = value.slice(0, caret);
  return kept && value === typed + kept && ENDING.test(typed) ? typed : value;
}

/** The names that Windows keeps for its devices, with any ending. */
const DEVICE = /^(con|prn|aux|nul|conin\$|conout\$|(com|lpt)[0-9¹²³])$/i;

/** Why Windows would not take this name, in words. The Rust side has the last word. */
export function refusal(name: string): string | null {
  if (!name.trim()) return W.names.empty;
  if (/[<>:"/\\|?*]/.test(name)) return W.names.signs;
  if (/[\0-\x1f]/.test(name)) return W.names.hidden;
  if (/[. ]$/.test(name)) return W.names.end;
  const first = name.split(".")[0]!.trimEnd();
  if (DEVICE.test(first)) return W.names.device(first);
  if (name.length > 255) return W.names.long;
  return null;
}
