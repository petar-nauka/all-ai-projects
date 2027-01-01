// The terminals of the panel in project-desk/panels/terminal: one for each started session,
// and the plain ones of a project.
import { terminalAt } from "desk-terminal-panel";
import { W } from "./words";

export type Terminal = ReturnType<typeof terminalAt>;

/** The name of the terminal, and of its program on the Rust side (src-tauri/src/terminals.rs). */
export const placeOf = (session: number) => `session-${session}`;

/** A PowerShell in the folder of a project. It has no account and is no agent. */
export type Plain = {
  place: string;
  project: number;
  number: number;
  name: string;
  /** It is from before the closing, and its PowerShell was not started again. */
  rests: boolean;
};

export const terminalOf = (t: Plain): Terminal => terminalAt(t.place, t.place);

/** Whether closing it would end something, the programs left by one that has ended among them. */
export const isLive = (t: Terminal | undefined) =>
  !!t && (["starting", "alive", "unknown"].includes(t.stage) || t.left > 0);

export const isPlainLive = (t: Plain) => !t.rests && isLive(terminalOf(t));

const ENDED_BY_DESK = 0xde5c;
const INTERRUPTED = 0xc000013a;

/** With which code a program ended by itself, when it says something: the mark says the rest. */
export const exitCode = (t: Terminal | undefined): string =>
  t?.stage === "ended" && t.code && ![ENDED_BY_DESK, INTERRUPTED].includes(t.code) ? ` · ${W.stands.code(t.code)}` : "";

/** What is known of the process. That it runs does not mean that the agent in it works. */
export function standing(t: Terminal | undefined, what: "session" | "terminal" = "session"): string {
  const S = W.stands;
  const of = S[what];
  if (!t) return of.none;
  const ended = t.code === ENDED_BY_DESK ? of.byDesk : t.code === INTERRUPTED ? of.byKeys : S.ended(t.code);
  return { starting: S.starts, alive: of.alive, unknown: S.notKnown, failed: S.failed, ended }[t.stage];
}

export const plainStanding = (t: Plain) => (t.rests ? W.stands.terminal.none : standing(terminalOf(t), "terminal"));
