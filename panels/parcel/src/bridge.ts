// The commands of the Rust side (bridge/src/lib.rs), with its forms (bridge/src/desk.rs). A page
// sends no path: a place is chosen in a dialog of Windows, and Rust keeps it.
import { Channel, invoke } from "@tauri-apps/api/core";

/** How far a work is, in bytes. `all: 0`: it is not known yet. */
export type Far = { done: number; all: number };
export type Tell = (far: Far) => void;
export type Many = { many: number; len: number };
/** A file or a folder, by its path in the project. */
export type Item = Many & { path: string };
export type Named = { number: number; name: string };
/** Whether a draft goes into the file, by the path of its own file. `withTick`: it looks like a key. */
export type Drafted = { path: string; goes: "always" | "withTick" | "never" };

/** What can go into the file. */
export type Counted = {
  name: string;
  /** Whether the folder of the project is there. */
  folder: boolean;
  files: Many;
  git: Many;
  again: Item[];
  keys: Item[];
  heavy: Item[];
  kept: Many;
  /** Whether a session has a conversation of which Claude Code keeps a record. How many there are
   * is known only after the tick: until then its folders are not opened. */
  records: boolean;
};
export type Ticks = { files: boolean; git: boolean; keys: string[]; again: string[]; without: string[]; records: boolean };
/** `most`: how long the file will be at most. `records`: nothing without their tick. */
export type Fits = { most: number; records: Many | null };
export type Way = { samePlace: boolean; withoutUnread: boolean };
export type Why = "madeAgain" | "key" | "login" | "notChosen" | "link" | "name" | "unread" | "gitProgram" | "gitPart" | "gitNotWhole" | "damaged";
export type LeftOut = { path: string; why: Why };
export type Saved = { name: string; folder: string; len: number; leftOut: LeftOut[]; noRecord: string[] };

/** What a file that is whole says of itself. */
export type Checked = {
  name: string;
  computer: string;
  at: number;
  sessions: number;
  files: number;
  /** Of Claude Code. */
  records: number;
  len: number;
  hasFiles: boolean;
  newer: boolean;
  madeHere: boolean;
  leftOut: LeftOut[];
  known: Named | null;
  alike: Named | null;
};
/** A project of the list, or `null` for a folder that he chooses in a dialog. */
export type Target = { number: number; restore: boolean } | null;
export type Since = "newerThere" | "newerHere" | "both" | "goneThere" | "goneHere";
export type Take = "here" | "there" | "both";
export type Line = {
  what: "file" | "git" | "session" | "draft";
  name: string;
  since: Since;
  there: number | null;
  here: number | null;
  take: Take | null;
  ways: Take[];
};
/** `paid`: nobody logs in there, a model of another maker answers for a key. */
export type Asked = { program: string; name: string; paid: boolean; choices: { id: string; name: string }[] };
/** Of the project here and that of the file. `known`: it is the same one, by its mark. `same`,
 * `there` and `here` are files. `other`: the project here has a mark of its own. */
export type InCommon = { known: boolean; same: number; there: number; here: number; history: boolean; other: boolean };
/** `strangers`: they have nothing in common, or almost nothing, and nothing is proposed. */
export type View = { project: Named | null; folder: string; files: number; sessions: number; differences: Line[]; common: InCommon | null; strangers: boolean; accounts: Asked[]; keepsTexts: boolean };
/** `id: null`: its sessions wait. */
export type Given = { program: string; name: string; id: string | null };

export type Finished = { kind: "finished"; project: number; name: string; files: number; sessions: number; histories: number; drafts: number; removed: number; replaced: string | null; texts: string | null; stayed: string[]; records: number; without: string[] };
export type Told = { kind: "nothing" } | { kind: "undone"; name: string } | Finished | { kind: "away"; name: string; folder: string } | { kind: "refused"; words: string };

/** What a command refuses, it refuses with this. The words are for him. */
export type Trouble = { kind: string; words: string; project: Named | null };
export type Work = "save" | "bring";

const ask = <T>(name: string, what: Record<string, unknown> = {}) => invoke<T>(`plugin:desk-parcel|${name}`, what);
const work = <T>(name: string, what: Record<string, unknown> = {}, tell?: Tell) => {
  const far = new Channel<Far>();
  if (tell) far.onmessage = tell;
  return ask<T>(name, { ...what, far });
};

/** Ends what was cut by a sudden end. The projects are shown after its answer. */
export const resumed = () => work<Told>("resumed");
export const resumeAgain = () => work<Told>("resume_again");
export const heard = () => ask<void>("heard");
export const forget = () => ask<void>("forget");

export const count = (project: number, tell: Tell) => work<Counted>("count", { project }, tell);
/** With the tick for the records this looks for them. */
export const sized = (ticks: Ticks, locks: boolean) => ask<Fits>("sized", { ticks, locks });
export const madeUp = () => ask<string>("made_up");
export const good = (password: string) => ask<void>("good", { password });
export const copy = (password: string) => ask<void>("copy", { password });
/** Opens the dialog for the place. `null`: he closed it. */
export const save = (ticks: Ticks, password: string | null, when: string, way: Way, tell: Tell) => work<Saved | null>("save", { ticks, password, when, way }, tell);

export const choose = () => work<{ name: string } | null>("choose");
export const check = (password: string | null, tell: Tell) => work<Checked>("check", { password }, tell);
export const compare = (target: Target, tell: Tell) => work<View | null>("compare", { target }, tell);
export const bring = (takes: (Take | null)[], accounts: Given[], tell: Tell) => work<Finished>("bring", { takes, accounts }, tell);

/** `texts`: the replaced texts of the sessions. `before`: what was replaced some earlier time. */
export const show = (what: "saved" | "replaced" | "texts" | "before") => ask<void>("show", { what });
/** Whether there is a `before` to show. */
export const replacedBefore = () => ask<boolean>("replaced_before");
/** The drafts of a project that are on the disk. */
export const draftsGo = (project: number) => ask<Drafted[]>("drafts_go", { project });
export const stop = (which: Work) => ask<void>("stop", { work: which });
export const close = (which: Work) => work<void>("close", { work: which });
