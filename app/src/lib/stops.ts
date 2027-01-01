// Whether a session can be stopped with nothing lost, and what is said before a stop that could end the work of
// others too. Without a window: what is asked here comes from `Processes.svelte` and `second.ts`.
import type { LoadRow } from "./desk";
import { W } from "./words.ts";

export type Client = "claude-code" | "codex";
export const NAMES: Record<Client, string> = { "claude-code": "Claude Code", codex: "Codex" };

/** What is known of a session whose program runs. */
export interface Stand {
  /** Its program has said that the turn ended by itself, and that nothing of it goes on in the background. */
  rests: boolean;
  /** Commands with a key, helpers, questions about them: each in words. */
  behind: string[];
  /** The number of the task that it has. */
  task: number | null;
  /** A text of his waits to go into it. */
  message: boolean;
  /** In its terminal something was pressed after the last Enter. A conversation keeps its field itself. */
  typed: boolean;
  /** Its conversation has a number, and it can go on with it. */
  goesOn: boolean;
  /** A second program of its kind works in its group. */
  second: string | null;
  /** What still runs of that which its work has started. */
  left: LoadRow["left"];
}

export const programsOf = (all: { name: string; count: number }[]) => all.map((p) => (p.count > 1 ? `${p.name} (${p.count})` : p.name)).join(", ");

/** The first thing that stands in the way; empty when nothing would be lost. Null: it is not at rest, and its
 * mark says that already. */
export function whyNot(s: Stand): string | null {
  const T = W.processes.stays;
  if (!s.rests) return null;
  if (s.behind.length) return s.behind.join(", ");
  if (s.task !== null) return T.task(s.task);
  if (s.message) return T.message;
  if (s.typed) return T.typed;
  if (!s.goesOn) return T.goesOn;
  if (s.second) return T.second(s.second);
  if (!s.left) return T.leftNotKnown;
  if (s.left.length) return T.left(programsOf(s.left));
  return "";
}
