// „Край на деня“ without a page: what is known of each session (src-tauri/src/records.rs) and what is said of
// it. „Found“ is said only of a file that was seen; that it is good nobody here can know.
import { isOver, type Step } from "../messages/follow.ts";
import { momentWords } from "../missed.ts";
import { E } from "./words.ts";

export type RecordFile = { path: string; inside: boolean };
/** Hours in milliseconds. */
export type Rec = {
  session: number;
  /** The last turn: when it began, and when the last one that ended did. */
  began: number | null;
  worked: number | null;
  /** The last asking, its name in a conversation, and when and how its turn was over. */
  asked: number | null;
  mark: string | null;
  over: number | null;
  became: Became | null;
  /** The last record that was seen. */
  found: number | null;
  files: RecordFile[];
};
export type Became = "done" | "stopped" | "failed" | "ended";

export type Now = {
  runs: boolean;
  /** He has closed it. */
  shut?: boolean;
  works: boolean;
  /** Its program says when a turn begins and ends. */
  hears: boolean;
  /** How far the message of this window has come. */
  step?: Step;
  /** Since when this window hears. */
  since: number;
};

/** `asked`: the step says it. `later`: it worked after its record. `none`: it worked and has none. */
export type Kind = "asked" | "off" | "shut" | "deaf" | "closed" | "found" | "unseen" | "stopped" | "failed" | "ended" | "later" | "none" | "idle";

export const lastOf = (one?: Rec) => Math.max(one?.began ?? 0, one?.worked ?? 0, one?.over ?? 0);

export function kindOf(one: Rec | undefined, now: Now): Kind {
  // What came of it is looked up on the disk after its turn.
  if (now.step && !(isOver(now.step) && one?.over)) return "asked";
  if (!now.runs) return now.shut ? "shut" : "off";
  if (!now.hears) return "deaf";
  const began = one?.began ?? 0;
  if (one?.asked && !one.over && began < now.since) return "closed";
  if (one?.asked && one.over && began <= one.over) {
    if (one.became !== "done") return one.became ?? "ended";
    return one.found === one.over ? "found" : "unseen";
  }
  if (one?.found) return began > one.found || now.works ? "later" : "found";
  return now.works || lastOf(one) ? "none" : "idle";
}

/** It does not run: it can only be looked at. */
export const rests = (kind: Kind) => kind === "off" || kind === "shut";
/** Whether it wrote its record in its last turn. One that does not run any more may have done it before. */
export const hasRecord = (kind: Kind, one?: Rec) =>
  kind === "found" || (rests(kind) && !!one?.found && one.found === one.over && (one.began ?? 0) <= one.found);

/** A tick by itself: only where there is something new to write down. */
export const wants = (kind: Kind) => kind === "none" || kind === "later";

const namesOf = (one: Rec) => one.files.map(({ path }) => path).join(", ");

export function kindWords(kind: Exclude<Kind, "asked">, one: Rec | undefined, works: boolean, now = new Date()): string {
  const at = (moment: number) => momentWords(moment, now);
  const record = one?.found ? { files: namesOf(one), at: at(one.found) } : null;
  if (record && kind === "found") return E.found(record.files, record.at);
  if (record && kind === "later") return E.later(record.files, record.at);
  if (kind === "none") return works ? E.works : E.none(at(lastOf(one)));
  const words = E[kind === "found" || kind === "later" ? "unseen" : kind];
  return record ? `${words} ${E.before(record.files, record.at)}` : words;
}

const dayOf = (at: number) => new Date(at).setHours(0, 0, 0, 0);
/** Whether its last record is of today. */
export const ofToday = (one?: Rec, now = Date.now()) => !!one?.found && dayOf(one.found) === dayOf(now);

/** Whether it worked today. */
export const workedToday = (one?: Rec, now = Date.now()) => lastOf(one) >= dayOf(now);

/** Whether this hour is of today, or of the last day before it on which any of them worked. */
export function recent(all: readonly Rec[], now: number): (one?: Rec) => boolean {
  const today = dayOf(now);
  const before = Math.max(0, ...all.map(lastOf).filter((at) => at && at < today).map(dayOf));
  return (one) => {
    const at = lastOf(one);
    return at >= today || (!!at && dayOf(at) === before);
  };
}
