// How far a message given to one of several sessions has come, from what is heard of that session. „Done“ says
// only that its turn is over: what the session wrote down nobody here can know. Needs no page:
// scripts/messages.test.mjs.

/** `waiting`: on the queue, or held for the end of a turn. `given`: sent, and no turn is heard yet. */
export type Step = "waiting" | "given" | "works" | "asks" | "done" | "stopped" | "failed" | "ended" | "put" | "unclear" | "not";

export interface Followed {
  step: Step;
  /** Why it was not taken, in words. */
  why?: string;
  /** Of a conversation: its turn when last heard. Of a terminal: how its last turn before this one is named. */
  was?: string | null;
}

/** Its own turn is over, whatever came of it. */
export const isOver = (step: Step) => step === "done" || step === "stopped" || step === "failed" || step === "ended";
/** Nothing more is heard of it. */
export const isLast = (step: Step) => isOver(step) || step === "put" || step === "unclear" || step === "not";

export interface HeardInTalk {
  alive: boolean;
  turn: "asked" | "works" | "stops" | null;
  waits: boolean;
  /** How the last turn ended; null while one goes on. */
  last: "done" | "interrupted" | "failed" | "lost" | null;
}

const ENDS = { done: "done", interrupted: "stopped", failed: "failed", lost: "ended" } as const;

export function inTalk(now: Followed, { alive, turn, waits, last }: HeardInTalk, notGone: string): Followed {
  if (isLast(now.step)) return now;
  if (now.step === "waiting") {
    // The queue lets a message go only after a turn that ended well.
    if (!alive || (!turn && last && last !== "done")) return { step: "not", why: notGone };
    const begins = turn === "asked" ? now.was !== "asked" : !!turn && now.was === null;
    if (!begins) return now.was === turn ? now : { ...now, was: turn };
  } else if (!alive) return { step: "ended" };
  if (turn) {
    const step = waits ? "asks" : "works";
    return now.step === step ? now : { step };
  }
  return now.step !== "given" && last ? { step: ENDS[last] } : now;
}

export interface HeardInTerminal {
  own: "not-known" | "open" | "works" | "waits" | "over" | "failed" | "closed" | null;
  /** The turn did not end by itself. */
  stopped: boolean;
  /** Names the last end of a turn: another name is another end. */
  end: string;
}

export function inTerminal(now: Followed, { own, stopped, end }: HeardInTerminal): Followed {
  // Whether a held one goes is told by who holds it.
  if (isLast(now.step) || now.step === "waiting") return now;
  if (own === "works" || own === "waits") {
    const step = own === "waits" ? "asks" : "works";
    return now.step === step ? now : { ...now, step };
  }
  // What is told is still of the turn before, or of a command that begins none.
  if (now.step === "given" && (own === "open" || end === now.was)) return now;
  if (own === "over") return { step: stopped ? "stopped" : "done" };
  return { step: own === "failed" ? "failed" : "ended" };
}
