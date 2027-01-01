import type { Pasted } from "desk-terminal-panel";
import { W } from "./words.ts";

/** Why a session did not take a text, in the words for the user. Then nothing is typed in it.
 * A terminal answers "pasted", a conversation "put". */
export const refusal = (answer: Pasted | "put"): string | null =>
  ({
    pasted: null,
    put: null,
    notUnderstood: W.refused.notUnderstood,
    notRunning: W.refused.notRunning,
  })[answer];
