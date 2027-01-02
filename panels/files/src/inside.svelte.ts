import * as bridge from "./bridge";
import type { Inside } from "./bridge";
import { W } from "./words";

/** The search inside the files of one root. It outlives the component that shows it. */
export class InsideSearch {
  /** The most lines on the screen. */
  static readonly MOST = 1000;

  /** The panel shows the search in place of the tree. */
  open = $state(false);
  text = $state("");
  found = $state.raw<Inside[]>([]);
  running = $state(false);
  says = $state("");
  #now: ReturnType<typeof bridge.searchInside> | null = null;
  #lines = 0;

  constructor(readonly root: number) {}

  async start() {
    this.#end();
    this.found = [];
    this.#lines = 0;
    this.says = "";
    if (!this.text.trim()) return;
    const mine = bridge.searchInside(this.root, this.text, (part) => {
      if (this.#now === mine) this.#take(part);
    });
    this.#now = mine;
    this.running = true;
    this.says = W.inside.searching;
    try {
      const end = await mine.ended;
      if (this.#now !== mine) return;
      this.says = end.cancelled ? this.#stopped() : this.#told(end);
    } catch (e) {
      if (this.#now !== mine) return;
      this.says = bridge.explain(e);
    }
    this.#now = null;
    this.running = false;
  }

  stop() {
    if (!this.#now) return;
    this.#end();
    this.says = this.#stopped();
  }

  #end() {
    this.#now?.cancel();
    this.#now = null;
    this.running = false;
  }

  #take(part: Inside[]) {
    const { MOST } = InsideSearch;
    for (const file of part) {
      const lines = file.lines.slice(0, MOST - this.#lines);
      if (lines.length) this.found = [...this.found, { ...file, lines }];
      this.#lines += lines.length;
    }
    this.says = W.inside.soFar(this.#lines);
    if (this.#lines < MOST) return;
    this.#end();
    this.says = W.inside.first(MOST);
  }

  #stopped() {
    return W.inside.stopped(this.#lines);
  }

  #told(end: bridge.EndedInside & { whole: boolean }) {
    const words = W.inside;
    const found = this.#lines ? words.found(words.lines(this.#lines), words.files(this.found.length)) : end.whole ? words.none : "";
    const skipped = [
      end.tooLarge && words.large(end.tooLarge),
      end.notText && words.notText(end.notText),
      end.unreadable && words.unreadable(end.unreadable),
    ].filter(Boolean);
    return [
      found,
      !end.whole && W.notWhole,
      words.looked(words.files(end.files)),
      skipped.length && words.skipped(skipped.join(", ")),
    ].filter(Boolean).join(" ");
  }
}
