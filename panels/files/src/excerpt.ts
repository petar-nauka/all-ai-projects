import type { EditorState } from "@codemirror/state";
import { W } from "./words.ts";

// Everything below a space but the tab and the new line, and the second such row above ASCII.
// Hidden in a file they could end a paste in a terminal and press Enter there.
const COMMANDS = /[\0-\x08\x0b-\x1f\x7f-\x9f]/g;
export const withoutCommands = (text: string) => text.replace(COMMANDS, "");

/** The marked part of a text, as it is offered for a session, and how many hidden signs were
 * left out of it. `null` when nothing is marked. */
export function excerpt(path: string, { doc, selection }: EditorState): { text: string; dropped: number } | null {
  const { from, to, empty } = selection.main;
  if (empty) return null;
  const first = doc.lineAt(from).number;
  const end = doc.lineAt(to);
  // Whole lines are marked up to the beginning of the next one.
  const last = to === end.from ? end.number - 1 : end.number;
  const marked = doc.sliceString(from, to);
  const clean = withoutCommands(marked);
  const head = last > first ? W.excerpt.ofLines(path, first, last) : W.excerpt.ofLine(path, first);
  return { text: `${head}\n\n${clean}`, dropped: marked.length - clean.length };
}
