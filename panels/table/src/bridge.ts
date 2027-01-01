// The commands of the Rust side (bridge/src/lib.rs), with its forms (bridge/src/desk.rs and
// crates/desk-table/src/tables.rs).
import { Channel, invoke } from "@tauri-apps/api/core";

export type Session = {
  number: number;
  project: number;
  name: string | null;
  program: string;
  /** „Личен“ or „Служебен“. */
  account: string;
  maker: string | null;
  /** Whether it can change a file by itself. */
  writes: boolean;
};
export type Row = { file: string; title: string; turns: number; closed: boolean; waits: boolean };
export type Project = { sessions: Session[]; tables: Row[]; allowed: boolean; /** How the next table will name its owner. */ owner: string; long: number };

export type Seat = { name: string; program: string; account: string; maker: string | null; session: number | null; writes: boolean; turns: number };
export type Section = {
  kind: "top" | "question" | "rules" | "seats" | "turn" | "owner" | "closed";
  heading: string;
  number: number | null;
  seat: number | null;
  text: string;
  /** The first line of the text in the file, from 1. */
  line: number;
  /** The new lines of the text, each from and to, from 0. */
  added: [number, number][];
  /** In this turn more than the part of the seat was changed. */
  strayed: boolean;
};
export type Turn = { number: number; seat: number; since: number; handed: boolean; begun: boolean; ended: boolean };
export type Strayed = { section: number | null; line: number; added: number; gone: number; heading: boolean };
export type View = {
  file: string;
  title: string;
  version: string;
  size: number;
  closed: boolean;
  seats: Seat[];
  top: Section;
  sections: Section[];
  turns: number;
  turn: Turn | null;
  strayed: Strayed[];
  barred: boolean;
};
export type Prepared = { text: string; number: number; version: string; news: number | null };

/** What a command refuses, it refuses with this. */
export type Trouble = { kind: string; more: string };
export type Told = { project: Project } | { table: View } | { trouble: Trouble };

const ask = <T>(name: string, what: Record<string, unknown>) => invoke<T>(`plugin:desk-table|${name}`, what);

/** The commands of a window run beside each other, and here the last one must stay the last. */
let last: Promise<unknown> = Promise.resolve();
/** From now on this page hears of this project and of this one table. Gives what ends it. */
export function watch(project: number, file: string | null, take: (told: Told) => void) {
  let here = true;
  const start = (project: number | null, file: string | null) => {
    const page = new Channel<Told>();
    page.onmessage = (told) => here && take(told);
    last = last.then(() => ask<void>("watch", { project, file, page })).catch(() => {});
  };
  start(project, file);
  return () => {
    here = false;
    start(null, null);
  };
}
export const begin = (project: number, question: string, sessions: number[]) => ask<string>("begin", { project, question, sessions });
export const allow = (project: number, yes: boolean) => ask<void>("allow", { project, yes });

export const rename = (name: string) => ask<void>("rename", { name });

/** What can be done with one table. */
export const at = (project: number, file: string) => {
  const here = { project, file };
  return {
    assign: (seat: number, session: number) => ask<void>("assign", { ...here, seat, session }),
    prepare: (seat: number, note: string, news: boolean) => ask<Prepared>("prepare", { ...here, seat, note, news }),
    give: (seat: number, version: string) => ask<{ number: number; session: number }>("give", { ...here, seat, version }),
    handed: (number: number) => ask<void>("handed", { ...here, number }),
    seen: (version: string) => ask<void>("seen", { ...here, version }),
    take: (version: string) => ask<void>("take", { ...here, version }),
    stop: () => ask<void>("stop", here),
    answer: (text: string) => ask<void>("answer", { ...here, text }),
    line: (text: string) => ask<void>("line", { ...here, text }),
    close: (summary: string) => ask<void>("close", { ...here, summary }),
  };
};
