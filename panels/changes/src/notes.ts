// The notes on lines in „Промени“: where one stands now, and the text that goes to a session. Without a page,
// for the tests. A note keeps the words of its lines, and is never put on other lines by itself.
import { withoutCommands } from "../../files/src/excerpt.ts";
import type { Texts } from "./bridge";
import { W } from "./words.ts";

/** Of the last commit, or of the disk. */
export type Which = "old" | "new";
export interface Place {
  /** From the folder of the project, with `/`. */
  path: string;
  side: Which;
  /** The number of the first line, from 1. */
  from: number;
  /** The words of the lines, as they were when the note was written. */
  lines: string[];
  /** The line before them and the one after them; null at an end of the file. */
  before: string | null;
  after: string | null;
  /** The lines of the last commit are not on the disk. */
  removed: boolean;
}
export interface Note extends Place {
  number: number;
  project: number;
  text: string;
  /** To whom and when it went. A note that is changed after that has not gone yet. */
  sent: { to: string; at: number } | null;
}

/** A note is about some lines. For more, the file itself is named to the session. */
export const MOST_LINES = 200;
const MOST_SIGNS = 20_000;
export const LONGEST = 10_000;
export const fits = (lines: string[]) => lines.length <= MOST_LINES && lines.reduce((sum, line) => sum + line.length, 0) <= MOST_SIGNS;

/** As the editor cuts them. */
export const linesOf = (text: string) => text.split(/\r\n?|\n/);

export type Where =
  | { is: "here" }
  /** The same words stand in one other place, and only there: also on a line with the same number, of which all
   * around is another. */
  | { is: "moved"; from: number }
  | { is: "changed" }
  /** The file is not among the changes now. */
  | { is: "gone" }
  /** Its text is not known now: nobody can say more. */
  | { is: "unread" };

/** So much of a line beside the chosen ones is kept: it only has to tell one place from another. */
const BESIDE = 300;
export const besideLine = (text: string | undefined) => text?.slice(0, BESIDE) ?? null;

/** `texts`: of the file now, or why there are none. */
export function whereNow({ side, from, lines, before, after }: Place, texts: Texts | "gone" | "unread"): Where {
  if (typeof texts === "string") return { is: texts };
  const now = texts[side];
  if (now.is === "none") return { is: "changed" };
  if (now.is !== "text") return { is: "unread" };
  const all = linesOf(now.text);
  const found: number[] = [];
  for (let at = 0; at + lines.length <= all.length; at++) if (lines.every((line, n) => all[at + n] === line)) found.push(at + 1);
  // „}“ and an empty line stand in many places: then the lines beside them have to be the same too.
  const beside = (at: number) => [besideLine(all[at - 2]) === before, besideLine(all[at - 1 + lines.length]) === after];
  const sure = found.length > 1 ? found.filter((at) => beside(at).every(Boolean)) : found;
  if (sure.includes(from) && beside(from).some(Boolean)) return { is: "here" };
  return sure.length === 1 && lines.some((line) => line.trim()) ? { is: "moved", from: sure[0]! } : { is: "changed" };
}

/** „Ред 11“, „Редове 3–4“, and of which text. */
export const placeWords = ({ side, from, lines, removed }: Place) =>
  (side === "new" ? W.notes.onDisk : removed ? W.notes.removed : W.notes.inCommit)(linesWords(from, lines.length));
export const linesWords = (from: number, many: number) => (many === 1 ? W.notes.line(from) : W.notes.linesOf(from, from + many - 1));

/** What is said of a note whose lines are not as they were, or nothing. */
export const whereWords = (note: Place, where: Where) =>
  where.is === "here" ? "" : where.is === "moved" ? W.notes.moved(linesWords(where.from, note.lines.length)) : W.notes[where.is];

/** By file, and in it from top to bottom. */
export const inOrder = <T extends Place>(notes: T[]): T[] =>
  [...notes].sort((a, b) => (a.path === b.path ? a.from - b.from || (a.side === b.side ? 0 : a.side === "old" ? -1 : 1) : a.path < b.path ? -1 : 1));

/** What goes to the session, what of it each note is, without its number, and how many hidden signs were left out. */
export function textFor(notes: Note[], where: (note: Note) => Where): { text: string; parts: Map<Note, string>; dropped: number } {
  const all = inOrder(notes);
  const parts = all.map((note) => {
    const now = whereWords(note, where(note));
    return [
      W.notes.file(note.path),
      placeWords(note),
      ...(now ? [now] : []),
      ...note.lines.map((line) => `> ${line}`),
      W.notes.says(note.text.trim()),
    ].join("\n");
  });
  const whole = [W.notes.head(notes.length), ...parts.map((part, n) => `${n + 1}. ${part}`)].join("\n\n");
  const text = withoutCommands(whole);
  return { text, parts: new Map(all.map((note, n) => [note, withoutCommands(parts[n]!)])), dropped: whole.length - text.length };
}

/** Which of them went with this text: he may have taken some out of it before the press. One counts only when all of
 * its part is there, and each place in the text only once. The longest first: another may be its beginning. */
export function wentWith(parts: Map<Note, string>, sent: string): Note[] {
  let left = sent;
  const went = new Set<Note>();
  for (const [note, part] of [...parts].sort(([, a], [, b]) => b.length - a.length))
    for (let at = left.indexOf(part); at >= 0; at = left.indexOf(part, at + 1)) {
      const rest = left.slice(at + part.length);
      if (!/^[^\S\n]*(\n[^\S\n]*\n|\s*$)/.test(rest)) continue;
      left = `${left.slice(0, at)}\0${rest}`;
      went.add(note);
      break;
    }
  return [...parts.keys()].filter((note) => went.has(note));
}

/** From the disk: what is no note stays out of the page. */
export const notesFrom = (given: unknown): Note[] =>
  (Array.isArray(given) ? given : []).filter(
    (one: Partial<Note> | null): one is Note =>
      typeof one?.number === "number" && typeof one.project === "number" && typeof one.path === "string" && typeof one.text === "string" &&
      typeof one.from === "number" && (one.side === "old" || one.side === "new") && Array.isArray(one.lines) && one.lines.length > 0 && one.lines.every((line) => typeof line === "string"),
  );
