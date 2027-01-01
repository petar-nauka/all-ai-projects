// A message at an hour: when that is, and whether it still may go then. Needs no page and no clock:
// scripts/messages.test.mjs.
import type { Way } from "./rules";

/** Later than this it does not go by itself: the program was closed or the computer slept, and what he meant may
 * have changed. */
export const LATEST = 2 * 60_000;
/** The same for one that waits for the end of a turn. */
export const LONGEST_TURN = 30 * 60_000;

/** The next time that the clock shows it, of „03:15“. */
export function nextAt(hour: string, now: Date): Date | null {
  const [, hours, minutes] = /^(\d\d):(\d\d)$/.exec(hour) ?? [];
  if (!hours || +hours > 23 || +minutes! > 59) return null;
  const on = (day: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + day, +hours, +minutes!);
  return on(0) > now ? on(0) : on(1);
}

export const clock = (at: number) => {
  const two = (n: number) => `${n}`.padStart(2, "0");
  return `${two(new Date(at).getHours())}:${two(new Date(at).getMinutes())}`;
};

/** Why it did not go, once for each: the words are in words.ts. */
export type NotGone = "limit" | "late" | "long" | "ended" | "off" | "asks" | "doubt" | "other" | "refused" | "unwritten" | "lost" | "pays" | "allowed";

/** To whom a message goes: src-tauri/src/messages.rs reads it, all but the payer. No name and no key is in it. */
export interface Belongs {
  /** Nothing as long as nobody has written in it. */
  conversation: string | null;
  account: string;
  provider: unknown;
  payment: string;
  /** Who is paid for each use by what runs there: a program goes on as it was started, whatever the account says
   * now. Nothing for a subscription, and in a file of before. */
  payer?: "service" | "windows" | null;
}
export const same = (one: Belongs, other: Belongs) =>
  one.conversation === other.conversation && one.account === other.account && one.payment === other.payment && (one.payer ?? null) === (other.payer ?? null) && JSON.stringify(one.provider) === JSON.stringify(other.provider);

export type WayNow = Way | { how: "no"; why: "occupied" };
export interface Hour {
  /** How long ago its hour was. */
  lateBy: number;
  /** It waits for the end of a turn since then. */
  turn: boolean;
  slept: boolean;
  /** Another conversation, account or way of paying than when it was set. */
  other: boolean;
  /** Its program goes on being paid by the login of Windows, and the tick is gone. */
  paysOn: boolean;
  /** Everything is allowed there and nobody is asked, so only his own press sends. */
  allowed: boolean;
  endedBadly: boolean;
}

/** Asked when its hour has come. Nothing: it goes now. „turn“: it waits for the end of the turn that goes on. */
export function whyNot(way: WayNow, { lateBy, turn, slept, other, paysOn, allowed, endedBadly }: Hour): NotGone | "turn" | null {
  if (slept || (!turn && lateBy > LATEST)) return "late";
  if (other) return "other";
  if (paysOn) return "pays";
  if (allowed) return "allowed";
  if (turn && lateBy > LONGEST_TURN) return "long";
  if (way.how === "queue" || way.how === "hold" || ("why" in way && (way.why === "occupied" || way.why === "turn"))) return "turn";
  // In the middle of its turn it may ask him something, and goes on after his answer.
  if ("why" in way && way.why === "asks") return turn ? "turn" : "asks";
  if (way.how === "no") return way.why === "touched" ? "doubt" : (way.why as "off");
  if (turn && endedBadly) return "ended";
  return way.how === "put" ? "doubt" : null;
}

/** What is told of a limit; the whole of it is in limits.ts. */
export interface Told {
  minutes: number | null;
  used: number | null;
  near: "far" | "little" | "reached" | null;
  /** In seconds since 1970. */
  resetsAt: number | null;
  at: number;
}
/** After the moment in which a limit begins anew. */
const AFTER_LIMIT = 60_000;
export const afterLimit = (one: Told) => one.resetsAt! * 1000 + AFTER_LIMIT;
/** Those whose beginning is told and still ahead, the nearest first. */
export const ahead = <T extends Told>(all: readonly T[], now: number): T[] =>
  all.filter((one) => one.resetsAt !== null && one.resetsAt * 1000 > now).sort((a, b) => a.resetsAt! - b.resetsAt!);
/** A newer word says that this limit is reached, for a time that is not over. */
export const stillReached = (all: readonly Told[], minutes: number | null, now: number) =>
  ahead(all, now).some((one) => one.minutes === minutes && (one.near === "reached" || (one.used ?? 0) >= 100));
