// The commands of the Rust side (bridge/src/lib.rs), with its forms (bridge/src/view.rs and
// desk-tasks).
import { Channel, invoke } from "@tauri-apps/api/core";

export type State = "Queued" | "Working" | "Waiting" | "Review" | "Done" | "Interrupted" | "Failed";
export type GroupId = "waits" | "failed" | "mayStart" | "handed" | "works" | "queued" | "review" | "done";
export type Why =
  | { Depends: { task: number; state: State } }
  | { File: { file: string; task: number } }
  | { Session: { task: number } }
  | { Total: { limit: number } }
  | { Project: { limit: number } };

/** `hour`: when it was last written or came to its place, in milliseconds. */
export type ChangedFile = { path: string; how: "Changed" | "Gone" | "Added"; hour: number | null };
/** `checks`: those that are older than a change, by their id. `since`: others, that no check knows of:
 * changed since the result was saved, or since his last press. */
export type Stale = { files: ChangedFile[]; checks: number[]; since: ChangedFile[] };
/** A command of the session that the app has seen end. `folder`: empty for that of the project.
 * `sure`: false when it may have run in another one. */
export type Ran = { id: number; command: string; folder: string; sure: boolean; good: boolean; code: number | null; began: number; at: number };
/** `Seen`: a command, with `ran`; `again`: when the user looked at the files that were changed after it.
 * `Before`: it was written before the program kept who has checked, and when. */
export type Check = {
  id: number;
  accept: number;
  kind: "Own" | "Seen" | "Before";
  text: string;
  at: number | null;
  ran: Ran | null;
  again: number | null;
};
export type Row = {
  number: number;
  project: number;
  name: string;
  session: number;
  group: GroupId;
  state: State;
  aside: boolean;
  answered: boolean;
  cause: "Person" | "Restart" | null;
  failure: string | null;
  question: string | null;
  why: Why[];
  /** Changed after he checked them. */
  stale: ChangedFile[];
  since: ChangedFile[];
  changedAt: number;
  revision: number;
};
export type Project = { number: number; lead: number | null; taken: number };
export type Session = { number: number; project: number; name: string | null; program: string; accountName: string };
export type Limits = { total: number; inProject: number; taken: number };

export type Update = {
  whole: boolean;
  rows: Row[];
  gone: number[];
  order: number[] | null;
  projects: Project[] | null;
  sessions: Session[] | null;
  limits: Limits | null;
  trouble: Trouble | null;
};

export type Field = "name" | "goal" | "expected" | "files" | "depends" | "accept";
export type Fault =
  | "NoBegin"
  | "NoEnd"
  | "Twice"
  | "NoTasks"
  | "TooMany"
  | "TooLong"
  | "NotOfTheForm"
  | "OutsideATask"
  | "Again"
  | "Missing"
  | "SameName"
  | "BadFile"
  | "UnknownTask"
  | "Circle"
  | "HiddenSign";
export type Problem = { line: number | null; draft: number | null; field: Field | null; at: number; fault: Fault };
export type Draft = {
  name: string;
  goal: string;
  expected: string;
  files: string[];
  depends: string[];
  accept: string[];
};
export type Proposal = { key: string | null; drafts: (Draft & { line: number })[]; problems: Problem[] };
export type Order = { draft: Draft; session: number; ownCopy: boolean };

export type Run = { task: number; attempt: number };
export type Proof = { accept: number; text: string };
/** `proofs`: what the session says of its work. It fills no condition. */
export type Outcome = { text: string; files: string[]; proofs: Proof[] };
/** What the user has typed and not pressed yet, and when it was written, in milliseconds. */
export type Kept<T> = { what: T; at: number };
export type Unsaved = { text: string; files: string; proofs: string[] };
/** A draft in its fields. A list is a text with one on a line. */
export type Unfinished = {
  line: number;
  name: string;
  goal: string;
  expected: string;
  files: string;
  depends: string;
  accept: string;
  session: number | null;
  ownCopy: boolean;
};
export type Unapproved = {
  text: string;
  /** What the drafts were read from, when the field holds something else since then. */
  read: string | null;
  key: string | null;
  changed: boolean;
  /** `null`: the text was not read yet. */
  drafts: Unfinished[] | null;
};
export type Answer = { text: string; files: string[] };
export type Gap = "Text" | { Proof: number };
export type Task = Draft & {
  number: number;
  project: number;
  worker: { session: number; account: string };
  own_copy: boolean;
  state: State;
  handed: boolean;
  aside: boolean;
  attempt: number;
  question: string | null;
  cause: "Person" | "Restart" | null;
  failure: string | null;
  note: string | null;
  outcome: Outcome | null;
  checks: Check[];
  changed_at: number;
};
export type Other = { number: number; name: string; state: State };
export type Detail = {
  task: Omit<Task, "depends">;
  gaps: Gap[];
  outside: string[];
  depends: Other[];
  answer: Answer | null;
  unsaved: Kept<Unsaved> | null;
  toldLead: number | null;
  stale: Stale;
  follows: "Yes" | "NoFiles" | "TooMany" | "OwnCopy" | "Off" | "NoFolder";
  /** `by_size`: followed only by size and hour. Else not at all. */
  apart: { path: string; by_size: boolean }[];
  /** The files that the session was seen to write. */
  wrote: string[];
  /** Those that it wrote after its result, and that the result does not name. */
  later: string[];
  /** Its last commands, the last one first. They go with the app. */
  runs: Ran[];
  /** It was taken before the app was started, so there may have been others. */
  forgot: boolean;
  /** Files that decide what a command tries, and that the session wrote itself. `check`: its id. */
  decides: { check: number; files: string[] }[];
  /** Who was seen to write a changed file last; `null` is the user in the editor. */
  writers: { path: string; session: number | null }[];
};
/** Files that were written while the task was in work. */
export type Written = { files: string[]; more: boolean };
export type Take = { Taken: Run } | { Known: State } | { NotYet: Why[] };
export type Heard = "Changed" | "Same" | "Late";

/** Why something was not done. What a command refuses, it refuses with this. */
export type Trouble =
  | {
      kind:
        | "InUse"
        | "Damaged"
        | "Newer"
        | "InsideProject"
        | "NoTask"
        | "NoProject"
        | "NoSession"
        | "NotLead"
        | "OwnWork"
        | "BadLimits"
        | "ChangedAgain"
        | "NoCommand"
        | "EndedBadly"
        | "Folder"
        | "Database";
    }
  | { kind: "Drafts"; of: Problem[] }
  | { kind: "Text"; of: Fault }
  | { kind: "Not"; of: State }
  | { kind: "Gaps"; of: Gap[] };

const ask = <T>(name: string, what?: Record<string, unknown>) => invoke<T>(`plugin:desk-tasks|${name}`, what);

export function watch(take: (update: Update) => void) {
  const page = new Channel<Update>();
  page.onmessage = take;
  return ask<void>("watch", { page });
}

export const read = (project: number, text: string) => ask<Proposal>("read", { project, text });
export const check = (project: number, drafts: Draft[]) => ask<Problem[]>("check", { project, drafts });
export const approve = (key: string, project: number, orders: Order[]) =>
  ask<number[]>("approve", { key, project, orders });
export const task = (number: number) => ask<Detail>("task", { number });
export const take = (number: number) => ask<Take>("take", { number });
export const giveBack = (run: Run) => ask<Heard>("give_back", { run });
export const result = (run: Run, outcome: Outcome) => ask<Heard>("result", { run, outcome });
/** `seen`, here and below: the changed files that the page shows him. For others he does not speak. */
export const prove = (number: number, proof: Proof, seen: ChangedFile[]) => ask<void>("prove", { number, proof, seen });
/** `ran`: the id of a command of the session. */
export const proveBy = (number: number, accept: number, ran: number, seen: ChangedFile[]) =>
  ask<void>("prove_by", { number, accept, ran, seen });
export const proveAgain = (number: number, seen: ChangedFile[]) => ask<void>("prove_again", { number, seen });
export const unfollow = (number: number) => ask<void>("unfollow", { number });
export const look = (project: number) => ask<void>("look", { project });
/** The user has saved this file of the project in the editor. */
export const saved = (project: number, path: string) => ask<void>("saved", { project, path });
export const written = (number: number) => ask<Written>("written", { number });
export const accept = (number: number, seen: ChangedFile[]) => ask<Heard>("accept", { number, seen });
export const stop = (number: number) => ask<Heard>("stop", { number });
export const again = (number: number, session: number, note: string) => ask<Heard>("again", { number, session, note });
export const setLimits = (total: number, inProject: number) => ask<void>("set_limits", { total, inProject });
export const unapproved = (project: number) => ask<Kept<Unapproved> | null>("unapproved", { project });
export const keepUnapproved = (project: number, what: Unapproved) => ask<void>("keep_unapproved", { project, what });
export const dropUnapproved = (project: number) => ask<void>("drop_unapproved", { project });
export const keepUnsaved = (run: Run, what: Unsaved) => ask<Heard>("keep_unsaved", { run, what });
export const dropUnsaved = (number: number) => ask<void>("drop_unsaved", { number });
export const tellLead = (run: Run) => ask<Heard>("tell_lead", { run });
