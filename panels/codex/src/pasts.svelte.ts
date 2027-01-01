// The list of the earlier conversations while it is open: `PastList.svelte` draws it. Codex is
// asked from its opening to its closing and at no other time, and nothing of it stays after that.
import * as bridge from "./bridge";
import { visible } from "desk-talk/visible";
import { clockOf, dateOf, momentOf, W } from "./words";

/** While a word is looked for, all the older ones are asked for too, up to so many. */
const MOST = 2_000;
/** The closing of the last list of a place. A new one waits for it: it would end its server. */
const closing = new Map<string, Promise<void>>();


/** The day and the hour, by the clock of this computer. */
export function pastAt(seconds: number, now = new Date()) {
  const at = new Date(seconds * 1000);
  const day = (back: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() - back).toDateString();
  if (at.toDateString() === day(0)) return W.pasts.today(clockOf(at));
  if (at.toDateString() === day(1)) return W.pasts.yesterday(clockOf(at));
  return at.getFullYear() === now.getFullYear() ? momentOf(seconds) : dateOf(seconds);
}

export type Row = { id: string; words: string; about: string[]; at: number };
const rowOf = (one: bridge.PastOne): Row => ({
  id: one.id,
  words: visible(one.words) || W.pasts.noWords,
  about: [
    pastAt(one.at),
    one.model && visible(one.model),
    one.from && W.pasts[one.from],
    one.copy && W.pasts.copy,
    one.elsewhere && W.pasts.elsewhere,
  ].filter((part) => !!part) as string[],
  at: one.at,
});

export class Pasts {
  #all = $state.raw<bridge.PastOne[]>([]);
  rows = $derived(this.#all.map(rowOf));
  /** Codex has given the first part. */
  given = $state(false);
  /** It is being asked for a part. */
  asks = $state(false);
  /** There are older ones. */
  more = $state(false);
  /** Why a part did not come. */
  why = $state("");
  strays = $state(0);
  unread = $state(0);
  find = $state("");
  /** The one that is being opened. */
  opens = $state<string | null>(null);
  /** Why it was not opened. */
  refused = $state("");
  /** Something goes on in the present conversation, or a part of it is in no list of Codex, and the
   * person is asked. */
  question = $state.raw<{ row: Row; turn: boolean; waiting: number; brought: boolean } | null>(null);

  readonly #place: string;
  #next: string | null = null;
  #open = true;

  constructor(place: string) {
    this.#place = place;
  }

  /** The rows with every word that is typed, among all that a row shows. */
  found = $derived.by(() => {
    const words = this.find.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return this.rows;
    return this.rows.filter((row) => {
      const all = [row.words, ...row.about].join(" ").toLowerCase();
      return words.every((word) => all.includes(word));
    });
  });

  /** A part is on its way, the first one from the opening on. */
  get busy() {
    return this.asks || (!this.given && !this.why);
  }

  /** So many are here that a search asks for no more by itself. */
  get many() {
    return this.rows.length >= MOST;
  }

  /** One more part, or the first one. */
  async read() {
    if (this.asks || !this.#open || (this.given && !this.more)) return;
    this.asks = true;
    this.why = "";
    try {
      await closing.get(this.#place);
      if (!this.#open) return;
      const part = await bridge.past(this.#place, this.#next);
      if (!this.#open) return;
      // One that was written in meanwhile has moved and can come twice.
      const known = new Set(this.#all.map((one) => one.id));
      this.#all = [...this.#all, ...part.all.filter((one) => !known.has(one.id))];
      this.strays += part.strays;
      this.unread += part.unread;
      // The same place again would never end.
      this.more = part.next !== null && part.next !== this.#next;
      this.#next = part.next;
      this.given = true;
    } catch (e) {
      this.why = String(e);
    } finally {
      this.asks = false;
    }
  }

  /** Whether it stands in the place now. */
  async open(row: Row, sure = false): Promise<boolean> {
    if (this.opens) return false;
    this.opens = row.id;
    this.refused = "";
    this.question = null;
    try {
      const picked = await bridge.openPast(this.#place, row.id, sure);
      if (picked.is === "opened") return true;
      this.question = { row, turn: picked.turn, waiting: picked.waiting, brought: picked.brought };
    } catch (e) {
      this.refused = String(e);
    } finally {
      this.opens = null;
    }
    return false;
  }

  /** The list is closed for good. */
  close() {
    this.#open = false;
    const over = bridge.pastOver(this.#place).catch(() => {});
    closing.set(this.#place, over);
    void over.then(() => closing.get(this.#place) === over && closing.delete(this.#place));
  }
}
