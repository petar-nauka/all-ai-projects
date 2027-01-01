// The words around a thing that goes to the Recycle Bin of Windows, and what is chosen after it.
import { W } from "./words.ts";

type Kind = "folder" | "file" | "link";

/** What goes. A folder does not count itself. */
export interface Going {
  kind: Kind;
  files: number;
  folders: number;
  links: number;
}

/** Why it did not go. `path` is what stands in the way inside a folder; `goes` is what would go
 * now, or what is left. */
export interface Stopped {
  code: string;
  detail: string | null;
  path: string | null;
  goes: Going | null;
}

const together = (parts: string[]) => (parts.length < 2 ? parts.join("") : W.delete.and(parts.slice(0, -1).join(", "), parts.at(-1)!));

const inside = ({ files, folders, links }: Going) =>
  together([files ? W.delete.files(files) : "", folders ? W.delete.folders(folders) : "", links ? W.delete.links(links) : ""].filter(Boolean));

export function question(name: string, goes: Going): string {
  if (goes.kind === "file") return W.delete.file(name);
  if (goes.kind === "link") return W.delete.link(name);
  const all = inside(goes);
  if (!all) return W.delete.emptyFolder(name);
  return `${W.delete.folder(name, all)}${goes.links ? ` ${W.delete.linksStay}` : ""}`;
}

/** What becomes of the open files whose text is not saved. */
export function unsavedWords(names: string[]): string {
  if (!names.length) return "";
  if (names.length === 1) return W.delete.unsavedOne(names[0]!);
  const shown = names.slice(0, names.length > 4 ? 3 : 4).map((name) => W.delete.quoted(name));
  const more = names.length - shown.length;
  return W.delete.unsavedMany(together(more ? [...shown, W.delete.moreFiles(more)] : shown));
}

/** `explain` has the words for the errors of the disk. */
export function why(e: unknown, name: string, kind: Kind, explain: (e: unknown) => string): string {
  const { code, path, goes } = (typeof e === "object" && e !== null && "code" in e ? e : {}) as Partial<Stopped>;
  if (!code || code === "broken") return explain(e);
  if (code === "partly" && goes) {
    const all = inside(goes);
    return all ? W.delete.partly(name, all) : W.delete.partlyEmpty(name);
  }
  if (code === "unsure") return W.delete.unsure(name);
  const nothing = (words: string) => `${words} ${W.delete.nothing}`;
  if (code === "kept") return nothing(W.delete.kept);
  if (code === "pathTooLong") return nothing(W.delete.longPath);
  if (code === "noBin") return nothing(W.delete.noBin);
  if (path) return nothing(W.delete.stands(path, explain(e)));
  if (code === "locked" && kind === "folder") return nothing(W.delete.folderLocked);
  return nothing(explain(e));
}

interface Line {
  path: string;
  depth: number;
  row?: unknown;
}

/** The row to choose when `path` is gone: the next one in the same folder, the one before it, or
 * the folder. */
export function beside(lines: Line[], path: string): string | null {
  const at = lines.findIndex((l) => l.path === path);
  if (at < 0) return null;
  const { depth } = lines[at]!;
  const until = (list: Line[]) => {
    const end = list.findIndex((l) => l.depth < depth);
    return (end < 0 ? list : list.slice(0, end)).find((l) => l.depth === depth && l.row);
  };
  const before = lines.slice(0, at).reverse();
  const next = until(lines.slice(at + 1)) ?? until(before) ?? before.find((l) => l.depth < depth && l.row);
  return next?.path ?? null;
}
