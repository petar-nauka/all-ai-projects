// One search in what was said, and the conversation that was opened from it. The bridge reads while
// it is asked for the next part; here is what came, and what calls it off.
import type { Finder, SaidCopy, SaidPlace } from "./said";
import type { Kind } from "./view";

/** A shorter word stands in almost everything. */
export const SHORTEST = 2;

export class Said<Own extends Kind = never> {
  places = $state.raw<SaidPlace[]>([]);
  /** The places whose files cannot be read. */
  unread = $state.raw<string[]>([]);
  searched = $state(0);
  /** `off`: it was called off. null: nothing was looked for yet, or it goes on. */
  end = $state<"all" | "full" | "off" | null>(null);
  busy = $state(false);
  why = $state("");
  /** The words by which `places` were found. */
  words = $state("");
  /** What is looked for now, or was last. */
  asks = "";
  /** The place whose conversation is read now. */
  reads = $state.raw<{ place: SaidPlace; words: string; copy: SaidCopy<Own> } | null>(null);
  opens = $state.raw<SaidPlace | null>(null);
  refused = $state("");

  readonly #finder: Finder<Own>;
  readonly #place: string;
  /** Counts the searches: what still comes from an earlier one is no news. */
  #turn = 0;
  /** What the bridge was asked last. The next waits for it: two at once can overtake each other. */
  #asked: Promise<unknown> = Promise.resolve();

  constructor(finder: Finder<Own>, place: string) {
    this.#finder = finder;
    this.#place = place;
  }

  #ask<T>(what: () => Promise<T>): Promise<T> {
    const asked = this.#asked.then(what);
    this.#asked = asked.catch(() => {});
    return asked;
  }

  /** Looks for these words. What goes on is called off, also when there is nothing to look for. */
  async look(typed: string) {
    const words = typed.trim();
    // Enter has begun it already, before the pause was over.
    if (this.busy && this.asks === words) return;
    this.stop();
    this.asks = words;
    const turn = ++this.#turn;
    this.refused = this.why = "";
    if (words.length < SHORTEST) {
      this.#clear("");
      this.end = null;
      return;
    }
    this.busy = true;
    this.end = null;
    let first = true;
    try {
      const number = await this.#ask(async () => (turn === this.#turn ? this.#finder.findSaid(this.#place, words) : -1));
      while (turn === this.#turn) {
        const part = await this.#finder.moreSaid(this.#place, number);
        if (turn !== this.#turn) return;
        // What was found before stands until something comes in its place.
        if (first) this.#clear(words);
        first = false;
        if (!part) {
          this.end = "off";
          break;
        }
        this.places = [...this.places, ...part.places];
        this.unread = [...this.unread, ...part.unread];
        this.searched = part.searched;
        this.end = part.end;
        if (part.end) break;
      }
    } catch (e) {
      if (turn !== this.#turn) return;
      this.#clear(words);
      this.why = String(e);
    }
    if (turn === this.#turn) this.busy = false;
  }

  #clear(words: string) {
    this.words = words;
    this.places = [];
    this.unread = [];
    this.searched = 0;
  }

  /** Calls off what goes on. `false`: nothing did. */
  stop(): boolean {
    if (!this.busy) return false;
    this.#turn++;
    this.busy = false;
    this.end = "off";
    void this.#ask(() => this.#finder.saidOver(this.#place)).catch(() => {});
    return true;
  }

  /** Reads the conversation of this place. What stands in the panel stays. */
  async read(place: SaidPlace) {
    if (this.opens) return;
    this.opens = place;
    this.refused = "";
    const words = this.words;
    try {
      const copy = await this.#finder.readSaid(this.#place, place.place);
      this.reads = { place, words, copy };
    } catch (e) {
      this.refused = String(e);
    } finally {
      this.opens = null;
    }
  }
}
