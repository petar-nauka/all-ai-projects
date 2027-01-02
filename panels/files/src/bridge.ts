import { Channel, invoke } from "@tauri-apps/api/core";
import { W } from "./words";
import type { Going } from "./going";
import type { Known, Opens } from "./outside";

// The shapes of bridge/src/shapes.rs. A root is a number that the Rust side gave; a path lies
// inside it, with `/` between the names, and the empty path is the root itself.

export type Kind = "folder" | "file" | "link";

export interface Row {
  name: string;
  kind: Kind;
  size: number;
  modified: number | null;
  broken: boolean;
}

/** The version of a file. It is given back when the file is saved. */
export interface Version {
  size: number;
  modified: number | null;
  sha256: string;
  stamp: string;
}

export type Endings = "none" | "lf" | "crLf" | "cr" | "mixed";
export type Encoding = "utf-8" | "windows-1251";

export interface TextFile {
  text: string;
  bom: boolean;
  endings: Endings;
  version: Version;
}

export type Reading =
  | ({ as: "text" } & TextFile)
  | { as: "notUtf8" }
  | { as: "tooLarge"; size: number; limit: number };

export interface Hit {
  path: string;
  kind: Kind;
}

/** A folder or a file, and how it looked when it was read. The text is only kept and compared.
 * It is empty when nothing was read yet, and in a change when the thing is gone. */
export interface Seen {
  path: string;
  stamp: string;
}

export interface FoundLine {
  number: number;
  column: number;
  before: string;
  hit: string;
  after: string;
}

/** What was found in one file. */
export interface Inside {
  path: string;
  lines: FoundLine[];
  more: boolean;
}

export interface Shown {
  text: string;
  size: number;
  truncated: boolean;
  stamp: string;
}

/** A text that was not saved, and the version of its file when the text was taken from it. */
export interface Draft {
  path: string;
  text: string;
  bom: boolean;
  endings: Endings;
  version: Version;
}

/** `written` is in milliseconds since 1970. A damaged draft is told once and set aside; one that
 * could not be read now is tried again the next time. */
export interface DraftList {
  drafts: { path: string; written: number }[];
  damaged: number;
  unreadable: number;
}

export interface Problem {
  code: string;
  detail: string | null;
  onDisk: Version | null;
}

const call = <T>(command: string, given: Record<string, unknown>) =>
  invoke<T>(`plugin:desk-files|${command}`, given);

/** So many seconds without a new portion, after the call was answered, and the rest is given up. */
export const PATIENCE = 5;

/** Takes an answer that comes in portions. The answer to the call itself can arrive before the
 * last portions do, so `all` waits until as many as it names are here. A portion that never comes
 * holds back those after it too: then `all` says `false`, and what came may not be everything. */
function portions<T>(give: (part: T[]) => void) {
  const channel = new Channel<T[]>();
  let got = 0;
  let silent = 0;
  let wake = () => {};
  channel.onmessage = (part) => {
    got += part.length;
    silent = 0;
    give(part);
    wake();
  };
  const all = (count: number) =>
    new Promise<boolean>((done) => {
      silent = 0;
      // Counted, not measured: a computer that slept meanwhile did not wait.
      const clock = setInterval(() => ++silent >= PATIENCE && end(false), 1000);
      const end = (whole: boolean) => {
        clearInterval(clock);
        done(whole);
      };
      wake = () => got >= count && end(true);
      wake();
    });
  return { channel, all };
}

/** Answers with the stamp of the folder, and whether all its rows came. */
export async function list(root: number, path: string, give: (rows: Row[]) => void) {
  const { channel, all } = portions(give);
  const { count, stamp } = await call<{ count: number; stamp: string }>("list", { root, path, rows: channel });
  return { stamp, whole: await all(count) };
}
export const read = (root: number, path: string) => call<Reading>("read", { root, path });
export const view = (root: number, path: string, encoding: Encoding) =>
  call<Shown>("view", { root, path, encoding });
/** The bytes of a picture: PNG, JPEG, GIF, WebP, BMP, ICO or AVIF. */
export const picture = (root: number, path: string) => call<ArrayBuffer>("picture", { root, path });
/** How a file looks from outside, for `watch`, and whether `picture` gives it. */
export const about = (root: number, path: string) =>
  call<{ stamp: string; size: number; picture: boolean }>("about", { root, path });
export const save = (root: number, path: string, version: Version, text: string) =>
  call<Version>("save", { root, path, version, text });
export const createText = (root: number, path: string, text: string, bom: boolean, endings: Endings) =>
  call<Version>("create_text", { root, path, text, bom, endings });
export const createFile = (root: number, path: string) => call<void>("create_file", { root, path });
export const createFolder = (root: number, path: string) => call<void>("create_folder", { root, path });
export const rename = (root: number, from: string, to: string) => call<void>("rename", { root, from, to });

/** What would go to the Recycle Bin of Windows with this one. Fails with `Stopped`. */
export const whatGoes = (root: number, path: string) => call<Going>("what_goes", { root, path });
/** Puts it there, if it is still what `asked` says. Fails with `Stopped`. */
export const toBin = (root: number, path: string, asked: Going) => call<void>("to_bin", { root, path, asked });

// Searches and watches are numbered upwards, also after the page was loaded again.
let last = Date.now();

/** Search by name. A newer search ends this one. */
export function search(root: number, words: string, give: (hits: Hit[]) => void) {
  const id = ++last;
  const { channel, all } = portions(give);
  const ended = async () => {
    const end = await call<{ cancelled: boolean; found: number; unreadable: number }>("search", {
      root,
      words,
      id,
      hits: channel,
    });
    return { ...end, whole: end.cancelled || (await all(end.found)) };
  };
  return { ended: ended(), cancel: () => void call("cancel_search", { id }) };
}

export interface EndedInside {
  cancelled: boolean;
  given: number;
  found: number;
  files: number;
  tooLarge: number;
  notText: number;
  unreadable: number;
}

/** Search by what the files hold. A newer one ends this one. */
export function searchInside(root: number, text: string, give: (files: Inside[]) => void) {
  const id = ++last;
  const { channel, all } = portions(give);
  const ended = async () => {
    const end = await call<EndedInside>("search_inside", { root, text, id, found: channel });
    return { ...end, whole: end.cancelled || (await all(end.given)) };
  };
  return { ended: ended(), cancel: () => void call("cancel_search_inside", { id }) };
}

/** Tells what changes on disk, until the function that it gives is called. */
export function watch(root: number, who: "folders" | "files", items: Seen[], tell: (changes: Seen[]) => void) {
  const changes = new Channel<Seen[]>();
  const send = (list: Seen[]) =>
    call<void>("watch", { root, who, turn: ++last, items: list, changes }).catch((e: unknown) => {
      // A project that was just closed is watched no more.
      if (!isProblem(e) || e.code !== "unknownRoot") console.error("watch", e);
    });
  changes.onmessage = tell;
  void send(items);
  return () => {
    changes.onmessage = () => {};
    void send([]);
  };
}

// The drafts of one project. They work after `app.files().keep_drafts(root, &folder)` on the Rust
// side. One draft for one path; a new one takes the place of the old one in one step.
export const listDrafts = (root: number) => call<DraftList>("list_drafts", { root });
export const readDraft = (root: number, path: string) => call<Draft>("read_draft", { root, path });
export const writeDraft = (root: number, draft: Draft) => call<void>("write_draft", { root, draft });
export const removeDraft = (root: number, path: string) => call<void>("remove_draft", { root, path });

/** Opens an http or https address in the browser of the system. */
export const openLink = (address: string) => call<void>("open_link", { address });

/** Opens an .html or .htm file of the project in the browser of the system. */
export const openPage = (root: number, path: string) => call<void>("open_page", { root, path });

/** What would become of a file that is given to its program, before the press. `null` when that is
 * not known: the file may be gone. */
export const howOpens = (root: number, path: string): Promise<Known> =>
  call<Opens>("how_opens", { root, path }).catch((e: unknown) => (isProblem(e) && e.code === "outsideRoot" ? e.code : null));
/** Opens a file of the project with the program that Windows has for it, unless it would run. */
export const openFile = (root: number, path: string) => call<void>("open_file", { root, path });
/** Opens the folder that holds a file or a folder of the project, with it chosen. */
export const showInFolder = (root: number, path: string) => call<void>("show_in_folder", { root, path });
/** Opens a folder of the project in the Explorer; with the empty path the project itself. */
export const openFolder = (root: number, path: string) => call<void>("open_folder", { root, path });
/** The whole path of a file or a folder of the project, as Windows writes it. */
export const wholePath = (root: number, path: string) => call<string>("whole_path", { root, path });

export const isProblem = (e: unknown): e is Problem => typeof e === "object" && e !== null && "code" in e;

export function explain(e: unknown): string {
  if (!isProblem(e)) return W.unexpected(e instanceof Error ? e.message : String(e));
  return (W.problems as Record<string, string>)[e.code] ?? (e.detail ? W.windowsSays(e.detail) : W.windowsFailed);
}
