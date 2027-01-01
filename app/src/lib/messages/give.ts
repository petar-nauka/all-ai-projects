// A text into a terminal with an Enter after it, step by step. It stops before the Enter at the first doubt:
// then the text stays in the field. It never presses twice.
import type { Pasted } from "desk-terminal-panel";

export interface Terminal {
  paste: (text: string) => Promise<Pasted>;
  enter: () => boolean;
  /** How many times something was typed or pasted there. */
  typed: () => number;
  /** Whether the program still rests, as it did when it was looked at first. */
  rests: () => boolean;
  /** Another value once a turn has begun. */
  turn: () => unknown;
  pause: (ms: number) => Promise<void>;
  /** By the clock: a pause can last longer than it was asked to. */
  now: () => number;
}

/** The program first takes in what was pasted. */
export const AFTER_PASTE = 150;
export const HEARD_IN = 10_000;
const LOOK_EVERY = 50;

export type Given = "sent" | "put" | "unclear" | Exclude<Pasted, "pasted">;

export async function giveTo(t: Terminal, text: string): Promise<Given> {
  const before = t.typed();
  const answer = await t.paste(text);
  if (answer !== "pasted") return answer;
  await t.pause(AFTER_PASTE);
  // Only our own text may have come, and only into a program that does nothing.
  if (t.typed() !== before + 1 || !t.rests()) return "put";
  const turn = t.turn();
  if (!t.enter()) return "put";
  // Of its own commands Claude Code does not say that it has begun one.
  if (text.trimStart().startsWith("/")) return "sent";
  for (const until = t.now() + HEARD_IN; t.now() < until; ) {
    if (t.turn() !== turn) return "sent";
    await t.pause(LOOK_EVERY);
  }
  return t.turn() === turn ? "unclear" : "sent";
}
