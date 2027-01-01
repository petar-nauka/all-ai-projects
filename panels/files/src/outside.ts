// What is opened outside this window: a file with the program that Windows has for it, or its place
// in the Explorer. The words of the choices, and when one of them is not offered.
import type { Kind } from "./bridge";
import { nameOf } from "./paths";
import { W } from "./words";

/** What the Rust side says would become of the file. `folder`: a link that leads to one. */
export type Opens = "opens" | "runs" | "noProgram" | "folder";
/** `outsideRoot`: a link that leads out of the project. `null`: not known yet. The choice is then as
 * for a file that opens, and the Rust side has the last word. */
export type Known = Opens | "outsideRoot" | null;

/** Why the file is not opened from here, in a few words. */
export function whyNot(known: Known): string | undefined {
  if (known === "runs") return W.outside.runs;
  if (known === "folder") return W.outside.toFolder;
  if (known === "outsideRoot") return W.outside.leadsOut;
}

export interface Choice {
  id: "outside" | "show" | "open-folder" | "copy-path";
  words: string;
  /** Then it is pale. */
  why?: string;
}

/** The first lines of the menu of the tree. No row: the empty place, which is the project. */
export function choices(row: { kind: Kind; broken: boolean } | null, known: Known): Choice[] {
  const broken = row?.broken ? W.outside.broken : undefined;
  const copy: Choice = { id: "copy-path", words: W.outside.copy, why: broken };
  if (!row || row.kind === "folder") return [{ id: "open-folder", words: W.outside.folder, why: broken }, copy];
  return [
    { id: "outside", words: W.outside.open, why: broken ?? whyNot(known) },
    { id: "show", words: W.outside.show, why: broken ?? (known === "outsideRoot" ? W.outside.leadsOut : undefined) },
    copy,
  ];
}

/** After the path is in the clipboard. */
export const copied = (path: string) => (path ? W.outside.copied(nameOf(path)) : W.outside.copiedProject);

/** When Windows or the Rust side did not do it. */
export const notDone = (path: string, why: string) => (path ? W.outside.notDone(nameOf(path), why) : why);

/** Before a file opens elsewhere, when its text here is not saved. */
export const unsavedElsewhere = (name: string) => W.outside.unsaved(name);

/** When the save of that question did not go through. */
export const notSaved = (problem: string | null) => `${problem ?? W.outside.changedToo} ${W.outside.notOpened}`;
