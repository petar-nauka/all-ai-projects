// The commands of the Rust side (bridge/src/lib.rs), with its forms (bridge/src/view.rs).
import { Channel, invoke } from "@tauri-apps/api/core";

export type Where = { project: number; session: number; task: number | null };
export type Class = "not-known" | "open" | "works" | "waits" | "over" | "failed" | "closed";
/** How a state is drawn. Finer than its class: a turn that was stopped is not done. */
export type Look = Class | "not-started" | "stopped";
export type Colour = "waits" | "failed" | "works" | "over";
export type GroupId = "waits" | "failed" | "works" | "review";

export type Group = { id: GroupId; words: string };
export type Mark = {
  session: number;
  class: Class;
  look: Look;
  kept: boolean;
  words: string;
  /** One word of it, for a narrow place. */
  short: string;
  since: number | null;
  behind: string[];
  /** What the program itself says, whatever stands over it: a question of a task, the check of the account.
   * Nothing of what was before the closing. */
  own: Class | null;
  /** The program does nothing, also not in the background, so nothing of it can ask by itself. */
  rests: boolean;
};
export type Project = { project: number; works: number; waits: number; colour: Colour | null; words: string };
export type Row = {
  key: string;
  group: GroupId;
  where: Where;
  projectName: string | null;
  sessionName: string | null;
  accountName: string | null;
  taskName: string | null;
  question: string | null;
  /** What can be answered here, as the window gave it from Rust. Only the window knows its form. */
  answer?: unknown;
  words: string;
  /** One word of it, for a narrow place. */
  short: string;
  since: number | null;
  kept: boolean;
};
export type Switch = { on: boolean; trouble: string | null };

export type Update = {
  whole: boolean;
  groups: Group[];
  marks: Mark[];
  marksGone: number[];
  projects: Project[];
  projectsGone: number[];
  rows: Row[];
  order: string[] | null;
  notices: Switch | null;
  diagnostic: string | null;
};

export type Word = { picture: Update } | { go: Where };

export function watch(take: (word: Word) => void) {
  const page = new Channel<Word>();
  page.onmessage = take;
  return invoke<void>("plugin:desk-overview|watch", { page });
}

export const setNotices = (on: boolean) => invoke<void>("plugin:desk-overview|set_notices", { on });
