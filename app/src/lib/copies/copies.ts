// The separate copies of a project: what src-tauri/src/copies.rs answers, and what of it is said. The page names a
// project, a session and a copy by their numbers, and never a folder.
import { Channel, invoke } from "@tauri-apps/api/core";
import type { Sessions } from "../desk";
import { type Is, type Left, named, type Side, type Step, type Texts, type Trouble, type Went } from "../versions/versions.ts";
import { V } from "../versions/words.ts";
import { K } from "./words.ts";

export interface Chosen {
  on: boolean;
  with: string[];
  offered: Left[];
  size: { files: number; bytes: number; longest: number; left: Left[] } | null;
  points: string[];
  long: boolean;
  trouble: Trouble | null;
}
export interface Copy {
  /** In seconds. */
  number: number;
  project: number;
  name: string;
  /** Null: only what was not taken is left of it. */
  folder: string | null;
  git: boolean;
  rest: number | null;
  hidden: number[];
  session: number | null;
  sessionName: string | null;
}
export interface Line {
  path: string;
  was: string | null;
  start: Is | null;
  copy: Is | null;
  project: Is | null;
  needs: string[];
}
export type Way = { is: "left"; left: Left } | { is: "file" | "folder"; path: string };
export interface Three {
  gone: Line[];
  changed: Line[];
  come: Line[];
  both: Line[];
  blocked: { path: string; way: Way }[];
  named: Left[];
}
/** What he asked the session to bring together: whether it changed its file since. */
export interface Asked {
  path: string;
  /** The file of the project, laid in the copy. */
  beside: string;
  changed: boolean;
}
export type Compared = Three & { number: number; asked: Asked[] };
export interface Untaken {
  files: string[];
  lost: Left[];
}
export type Removed = { is: "done"; rest: number | null; stays: boolean } | { is: "other"; now: Untaken };
export interface Made {
  files: number;
  bytes: number;
  longest: number;
  without: string[];
  left: Left[];
}
type Far = (step: Step) => void;

function heard(far: Far) {
  const channel = new Channel<Step>();
  channel.onmessage = far;
  return channel;
}
export const bridge = {
  /** It walks through the project. While they are off it does not, unless `whole` says so. */
  choice: (project: number, whole = false) => invoke<Chosen>("copies_choice", { project, whole }),
  choose: (project: number, on: boolean, files: string[]) => invoke<void>("choose_copies", { project, on, with: files }),
  give: (session: number, much: boolean, far: Far) => invoke<{ sessions: Sessions; made: Made }>("give_copy", { session, much, far: heard(far) }),
  list: (project: number) => invoke<{ copies: Copy[]; damaged: string[] }>("copies_of", { project }),
  size: (copy: number) => invoke<number>("size_of_copy", { copy }),
  compare: (project: number, copy: number, far: Far) => invoke<{ compared: Compared; trouble: Trouble | null }>("compare_copy", { project, copy, far: heard(far) }),
  file: (project: number, copy: number, number: number, path: string) => invoke<{ project: Side; copy: Side }>("file_of_copy", { project, copy, number, path }),
  take: (project: number, copy: number, number: number, paths: string[], far: Far) =>
    invoke<{ is: "went"; went: Went } | { is: "other"; compared: Compared }>("take_from_copy", { project, copy, number, paths, far: heard(far) }),
  gather: (project: number, copy: number, number: number, path: string, far: Far) =>
    invoke<{ is: "laid"; asked: Asked } | { is: "other"; compared: Compared }>("gather_in_copy", { project, copy, number, path, far: heard(far) }),
  untaken: (project: number, copy: number, far: Far) => invoke<Untaken>("untaken_of_copy", { project, copy, far: heard(far) }),
  remove: (project: number, copy: number, read: Untaken, far: Far) => invoke<Removed>("remove_copy", { project, copy, read, far: heard(far) }),
  forget: (project: number, copy: number) => invoke<void>("forget_copy", { project, copy }),
  stop: (project: number) => invoke<void>("stop_version", { project }),
};

/** What is ticked when a list comes: all that only the copy changed, and nothing that both changed. */
export const first = (list: Three) => new Set([...list.gone, ...list.changed, ...list.come].map((one) => one.path));

/** One that was asked for opens its tick only when he has looked at both: the program does not know whether the two
 * changes are in it. */
export const shutUntilSeen = (list: Compared, path: string, seen: ReadonlySet<string>) => list.asked.some((one) => one.path === path) && !seen.has(path);

/** The press names only what stands in the list, in its order. */
export const chosen = (list: Three, ticked: ReadonlySet<string>) =>
  [...list.gone, ...list.changed, ...list.come, ...list.both].map((one) => one.path).filter((path) => ticked.has(path));

export const nothingIn = (list: Three) => ![list.gone, list.changed, list.come, list.both, list.blocked].some((all) => all.length);

export function inTheWay(way: Way): string {
  if (way.is === "left") return K.inTheWay.left(way.left.path, V.why[way.left.why]);
  return K.inTheWay[way.is](way.path);
}

/** What the project has comes first, as the older one. Null: it cannot be shown. */
export function textsOf({ project, copy }: { project: Side; copy: Side }): Texts | null {
  if (project.is === "other" || copy.is === "other") return null;
  const texts: Texts = [];
  if (project.is === "text") texts.push({ side: "old", label: K.inProject, text: project.text });
  if (copy.is === "text") texts.push({ side: "new", label: K.inCopy, text: copy.text });
  return texts;
}

/** What would be missing, without what he lets in. */
export const lacks = ({ size, with: files }: Pick<Chosen, "size" | "with">) =>
  (size?.left ?? []).filter((one) => !files.some((path) => path.toLowerCase() === one.path.toLowerCase())).map((one) => (one.folder ? `${one.path}/` : one.path));

/** What goes with a project that is removed from the program, by copy. Null files: it could not be looked at. */
export type Goes = { name: string; files: string[] | null; rest: boolean }[];
export async function goesWith(project: number): Promise<Goes> {
  const { copies } = await bridge.list(project);
  const all: Goes = [];
  // One work of a project at a time.
  for (const one of copies) {
    const name = one.sessionName ?? one.name;
    if (one.folder === null) all.push({ name, files: [], rest: true });
    else all.push({ name, files: await bridge.untaken(project, one.number, () => {}).then(({ files, lost }) => [...files, ...lost.map((left) => left.path)], () => null), rest: false });
  }
  return all;
}
export const saidOfGoes = (all: Goes) =>
  [
    K.goes(all.length),
    ...all.map(({ name, files, rest }) => (rest ? K.goesRest(name) : files === null ? K.goesNotLooked(name) : files.length ? K.goesNotTaken(name, named(files)) : "")),
  ].filter(Boolean).join(" ");

/** The sentences of the question before a copy is removed. */
export function beforeRemoving({ files, lost }: Untaken): string[] {
  return [K.removeSure, files.length ? K.notTaken(files.length, named(files)) : K.allTaken, lost.length ? K.lost(named(lost.map((one) => one.path))) : ""].filter(Boolean);
}
export const saidOfRemoved = (done: { rest: number | null; stays: boolean }) => [done.stays ? K.doneStays : done.rest === null ? K.done : "", done.rest !== null ? K.doneRest : ""].filter(Boolean).at(-1)!;
