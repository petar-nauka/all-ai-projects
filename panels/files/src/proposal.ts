import { type EditorState, Text } from "@codemirror/state";

/** A part of a file as it was when it was handed out: where it began, and its exact text. */
export interface Passage {
  /** From 1. */
  line: number;
  /** Signs before it on that line. */
  column: number;
  text: string;
}

/** A text that a session proposes for a file. */
export interface Proposal {
  /** The path inside the project, with `/` between the names. */
  path: string;
  /** Who proposes, for the head of the comparison. */
  by: string;
  /** The new text: of the passage, or of the whole file when there is none. */
  text: string;
  /** What it stands in place of. `send` of the editor gives it with every excerpt. */
  instead?: Passage;
  /** For a whole file: the text that it was made from, if that is known. */
  original?: string;
}

/** A proposal that waits for a decision. */
export interface Waiting {
  by: string;
  text: string;
  instead: Passage | null;
  original: string | null;
  /** Hidden signs that were left out of it. */
  dropped: number;
}

// As in excerpt.ts: everything below a space but the tab and the new line. In a proposal they
// would not be seen, and copied into a terminal they act as commands.
const commands = /[\0-\x08\x0b-\x1f\x7f-\x9f]/g;
const lines = (text: string) => text.replace(/\r\n?/g, "\n");

export function received({ by, text, instead, original }: Proposal): Waiting {
  const whole = lines(text);
  const clean = whole.replace(commands, "");
  return {
    by,
    text: clean,
    instead: instead ? { ...instead, text: lines(instead.text) } : null,
    original: original === undefined ? null : lines(original),
    dropped: whole.length - clean.length,
  };
}

/** The marked part of a text, for a proposal that may come back. Lines that are marked whole go
 * without the new line at the end: an answer seldom has it, and the next line would be joined. */
export function passage({ doc, selection }: EditorState): Passage {
  const { from, to } = selection.main;
  const line = doc.lineAt(from);
  const end = to > from + 1 && doc.lineAt(to).from === to ? to - 1 : to;
  return { line: line.number, column: from - line.from, text: doc.sliceString(from, end) };
}

/** The text with the proposal in it, or `null` when what it stands in place of is not exactly
 * where it was. It is not looked for elsewhere: that would be a guess. */
export function applied(doc: Text, { text, instead, original }: Waiting): Text | null {
  const put = (from: number, to: number) => doc.replace(from, to, Text.of(text.split("\n")));
  if (!instead) return original === null || original === doc.toString() ? put(0, doc.length) : null;
  if (instead.line < 1 || instead.line > doc.lines) return null;
  const from = doc.line(instead.line).from + instead.column;
  const to = from + instead.text.length;
  return to <= doc.length && doc.sliceString(from, to) === instead.text ? put(from, to) : null;
}
