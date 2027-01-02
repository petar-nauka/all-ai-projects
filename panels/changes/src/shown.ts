// What is put on the page for one file: words, and one text or two. Without a page, for the tests.
import type { File, Kind, Texts } from "./bridge";
import { ends, endsToo, KINDS, W, why } from "./words";

export type Shown = {
  notes: string[];
  /** Two are compared, one is only shown. */
  texts: { side: "old" | "new"; label: string; text: string }[];
};

export function shown(file: File, { old, new: now, same }: Texts): Shown {
  const notes = [W.one[file.kind]];
  const texts: Shown["texts"] = [];
  if (old.is === "text" && now.is === "text") {
    if (same === "ends") notes.push(ends(old.ends, now.ends));
    else if (same === "bom") notes.push(now.bom ? W.same.bomAdded : W.same.bomRemoved);
    else if (same === "whole") notes.push(file.kind === "renamed" ? W.same.name : file.taken === "no" ? W.same.other : W.same.taken);
    else {
      texts.push({ side: "old", label: W.old, text: old.text });
      // One line without an end says nothing of the ends of the others.
      if (old.ends !== now.ends && old.ends !== "none" && now.ends !== "none") notes.push(endsToo(old.ends, now.ends));
    }
    texts.push({ side: "new", label: W.now, text: now.text });
  } else if (old.is === "none" && now.is === "none") notes.push(W.nowhere);
  else if (old.is !== "text" && now.is !== "text" && why(old) === why(now)) notes.push(why(now));
  else
    for (const [which, label, side] of [["old", W.old, old], ["new", W.now, now]] as const) {
      if (side.is === "text") texts.push({ side: which, label, text: side.text });
      // That a new file was not there, and a deleted one is not, is said by its kind.
      else if (side.is !== "none") notes.push(`${label}: ${why(side)}`);
    }
  if (file.filtered) notes.push(W.filtered);
  return { notes, texts };
}

/** The kinds that have files, in their order, with those of the list. */
export function groups(files: File[], counts: Partial<Record<Kind, number>>) {
  return KINDS.filter((kind) => counts[kind]).map((kind) => ({
    kind,
    title: W.kinds[kind],
    count: counts[kind]!,
    files: files.filter((f) => f.kind === kind),
  }));
}

/** The name of a file and the folder before it. */
export function parted(path: string): [folder: string, name: string] {
  const at = path.lastIndexOf("/") + 1;
  return [path.slice(0, at), path.slice(at)];
}

/** `path` as the page can send it to „Отвори“: only what is on the disk and may be read. */
export const opens = (file: File, texts: Texts | null) =>
  file.kind !== "deleted" && !file.secret && !file.folder && !["none", "outside", "folder", "secret"].includes(texts?.new.is ?? "");
