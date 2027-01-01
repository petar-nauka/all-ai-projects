import type { Gap, Row } from "./bridge";

/** The one main button of a task, by its `data-do`: what brings the task on from where it
 * stands. `null` when the next step is not the user's: it waits its turn, the session works, or it
 * is done. `may`: it can be handed over now; `gaps`: what is missing for „Приеми“;
 * `left`: the form of the result waits for him; `stale`: files were changed after his checks. */
export function nextOf(row: Pick<Row, "state" | "group" | "answered">, may: boolean, gaps: readonly Gap[], left = false, stale = false) {
  if (may) return "hand-over";
  if (left) return "result";
  if (row.group === "handed") return "go";
  if (row.answered) return "result";
  if (row.group === "waits") return "go";
  // Of a task that has no result yet it is missing too, and says nothing of the next step.
  if (row.state === "Review" && gaps.includes("Text")) return "result";
  if (stale && (row.state === "Review" || row.state === "Done")) return "prove-again";
  if (row.state === "Review") return gaps.length ? "prove" : "accept";
  if (row.state === "Interrupted" || row.state === "Failed") return "again";
  return null;
}
