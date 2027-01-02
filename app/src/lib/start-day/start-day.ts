// „Започни деня“ without a page: which day was the last one with work, who of it can go on, and what is kept of
// the last choice. Nothing here starts anything.
import type { Rec } from "../ending/ending.ts";
import { lastOf } from "../ending/ending.ts";

export const dayOf = (at: number) => new Date(at).setHours(0, 0, 0, 0);

/** The last day before today on which anybody worked, or null. */
export function lastDay(all: readonly Rec[], now: number): number | null {
  const today = dayOf(now);
  const days = all.map(lastOf).filter((at) => at && at < today).map(dayOf);
  return days.length ? Math.max(...days) : null;
}

/** Of today, or of that day. It is found once a day: once its sessions work again, their last hour is of today, and
 * without this the day before it would come in their place. */
export const isOf = (one: Rec | undefined, last: number | null, now: number) => {
  const at = lastOf(one);
  return !!at && (at >= dayOf(now) || dayOf(at) === last);
};

export type Cannot = "none" | "there" | "account" | "folder";
/** Why a session cannot go on in its own conversation. It is not begun anew in its place. */
export function cannot(one: { conversation: "none" | "known" | "in-the-program"; allowed: boolean; folder: boolean }): Cannot | null {
  if (!one.folder) return "folder";
  if (!one.allowed) return "account";
  return one.conversation === "none" ? "none" : one.conversation === "in-the-program" ? "there" : null;
}

/** What stands on this computer between two days. */
export interface Kept {
  /** The day on which the list was last found, and the day with work before it. */
  day: number;
  last: number | null;
  /** By `tickOf`, as he left them. */
  ticks: Record<string, boolean>;
  /** His own text in the place of the first one. */
  text?: string;
}

/** A session has one tick for when it is paid by a subscription and one for when it is paid with a key. */
export const tickOf = (session: number, paid: boolean) => `${session}${paid ? "-paid" : ""}`;

const KEY = "start-day";
type Store = Pick<Storage, "getItem" | "setItem">;

export function readKept(store: Store): Kept {
  const nothing: Kept = { day: 0, last: null, ticks: {} };
  try {
    const { day, last, ticks, text } = JSON.parse(store.getItem(KEY) ?? "{}") as Partial<Kept>;
    return {
      day: typeof day === "number" ? day : 0,
      last: typeof last === "number" ? last : null,
      ticks: Object.fromEntries(Object.entries(ticks ?? {}).filter(([, on]) => typeof on === "boolean")),
      ...(typeof text === "string" && text.trim() ? { text } : {}),
    };
  } catch {
    return nothing;
  }
}

/** Only of the sessions that are still there. What cannot be written is chosen anew next time. */
export function keep(store: Store, kept: Kept, here: ReadonlySet<number>) {
  const ticks = Object.fromEntries(Object.entries(kept.ticks).filter(([id]) => here.has(Number(id.replace(/-paid$/, "")))));
  try {
    store.setItem(KEY, JSON.stringify({ ...kept, ticks }));
  } catch {
    // Nothing of his is lost by it.
  }
}
