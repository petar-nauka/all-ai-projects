// The work of a turn that ended well becomes one line. Here is only which entries it hides and what
// it says; the line itself is in WorkLine.svelte.
import type { Entry, Kind } from "./view";

/** What the panel of a program can say of an entry: a step, something that stands outside the line,
 * or the beginning of a turn that is never folded. */
export type Part = "step" | "apart" | "begins";
export type Folds<Own extends Kind = never> = (entry: Entry | Own) => Part | undefined;

export type Work = {
  /** The line stands before this entry. */
  at: number;
  hides: ReadonlySet<number>;
  /** All steps of the turn, also those that stand outside the line. */
  steps: number;
  /** null: nobody measured it, and nothing is made up. */
  ms: number | null;
};

type Turn = { hides: number[]; steps: number; ms: number | null; well: boolean };

/** Only what is known to have gone well is hidden. Everything else, also what is new here, is seen. */
function partOf(entry: Entry): "step" | "seen" | "agreed" | "badly" {
  if (entry.kind === "command" || entry.kind === "files") return entry.status === "completed" ? "step" : "badly";
  if (entry.kind === "did") return "step";
  return entry.kind === "request" && entry.state === "accepted" ? "agreed" : "seen";
}

/** `going`: the last turn still goes on, and stays open. `says` is asked first for every entry. */
export function worksOf<Own extends Kind = never>(entries: readonly (Entry | Own)[], going: boolean, says?: Folds<Own>): Work[] {
  const all: Work[] = [];
  let turn: Turn | null = null;
  const close = () => {
    if (turn?.well && turn.hides.length) all.push({ at: turn.hides[0]!, hides: new Set(turn.hides), steps: turn.steps, ms: turn.ms });
    turn = null;
  };
  const steps = (at: number, hidden: boolean) => {
    if (!turn) return;
    turn.steps++;
    if (hidden) turn.hides.push(at);
  };
  for (const [at, one] of entries.entries()) {
    const said = says?.(one);
    if (said === "begins") close();
    else if (said === "step") steps(at, true);
    else if (said === "apart") {
      if (one.kind === "command" || one.kind === "files" || one.kind === "did") steps(at, false);
    } else {
      const entry = one as Entry;
      if (entry.kind === "person" && !entry.middle) {
        close();
        turn = { hides: [], steps: 0, ms: null, well: entry.sent.how === "yes" };
      } else if (entry.kind === "worked") {
        if (turn) turn.ms = entry.ms;
        close();
      } else if (entry.kind === "turnEnded") turn = null;
      else if (entry.kind === "returned" || entry.kind === "brought") close();
      else {
        const part = partOf(entry);
        if (part === "step") steps(at, true);
        else if (part === "badly") steps(at, false);
        else if (part === "agreed") (turn as Turn | null)?.hides.push(at);
      }
    }
  }
  if (!going) close();
  return all;
}
