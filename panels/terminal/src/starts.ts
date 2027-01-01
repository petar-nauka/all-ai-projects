// When the text of a new start takes the place of the one that is kept. The kept text can be the
// only copy of what a session said, so a start that fails must not cost it.

import { W } from "./words.ts";

/** How a program ends that was ended from here: `ENDED_BY_DESK` in crates/desk-pty. */
export const ENDED_BY_DESK = 0xde5c;
/** How Windows ends a program with Ctrl+C. */
export const INTERRUPTED = 0xc000013a;

/** A start that has lasted this long has worked: until then the text from before is not given up.
 * No shorter than `KEEP_EVERY`, for a text was never written before that while a program runs. */
export const PROVEN_AFTER = 20_000;

/** The largest text of one terminal, in bytes; the same as `LARGEST` in bridge/src/kept.rs. */
export const LARGEST = 4 * 1024 * 1024;

export type Shown = { text: string; cut: boolean };
/** The text from before: when it was kept, in words, and before what. */
export type Held = Shown & { at: number; when: string; before: "closing" | "start" };

/** `failed`: it ended by itself, with a code other than 0, in less than `PROVEN_AFTER`, and nothing
 * was typed into it; or it did not begin at all. `stopped`: the same, but a person ended it. */
export type Fate = "worked" | "failed" | "stopped";

/** Letters, or a paste. An answer of the terminal, an arrow and the mouse begin with ESC. */
const TYPED = /^(?:\x1b\[200~|(?!\x1b)[^]*[^\0-\x20\x7f-\xa0])/;

const letters = new TextEncoder();

/** The line between the text from before and what came after it. */
export const divided = ({ before, when }: Held) => (before === "closing" ? W.before.upToClosing(when) : W.before.upToStart(when));

/** Stands under a text that came from another computer, with the file of the project. The library of
 * the file writes it: `WENT` in crates/desk-parcel/src/texts.rs. */
export const WENT = "──── Тук текстът мина на друг компютър ────";

/** The part of a text down to the last such line. The program of this computer does not know it and
 * will not draw it again, so it stays above a new start. */
export function brought(text: string): string | null {
  const at = text.lastIndexOf(WENT);
  return at < 0 ? null : text.slice(0, at + WENT.length);
}

/** Both texts, one under the other. When it is too much, the oldest lines go. */
export function joined(earlier: Held, shown: Shown, most = LARGEST): Shown {
  const text = `${earlier.text}\n${divided(earlier)}\n${shown.text}`;
  const bytes = letters.encode(text);
  if (bytes.length <= most) return { text, cut: earlier.cut || shown.cut };
  const from = bytes.indexOf(10, bytes.length - most - 1) + 1 || bytes.length;
  return { text: new TextDecoder().decode(bytes.subarray(from)), cut: true };
}

/** One start of a program, over the text that was kept before it. */
export class Attempt {
  /** Nothing, when there was none, or when this start has taken its place. */
  earlier: Held | null;
  readonly #since: number;
  #typed = false;
  #over = false;
  #proven = false;

  constructor(earlier: Held | null, now: number) {
    [this.earlier, this.#since] = [earlier, now];
  }

  /** What goes to the program from the terminal. */
  hears(text: string) {
    this.#typed ||= TYPED.test(text);
  }

  /** The program runs. Whether it has worked by now. */
  lasts(now: number) {
    if (!this.#over && now - this.#since >= PROVEN_AFTER) this.#works();
    return this.#proven;
  }

  /** The program has ended with this code, or with none when it did not begin. */
  ends(code: number | null, now: number): Fate {
    if (code === 0) this.#works();
    const worked = this.lasts(now) || this.#typed;
    this.#over = true;
    if (worked) return "worked";
    return code === ENDED_BY_DESK || code === INTERRUPTED ? "stopped" : "failed";
  }

  #works() {
    [this.#proven, this.earlier] = [true, null];
  }

  /** Nothing is written now: the file holds the text from before, and the start has not worked yet. */
  get rests() {
    return !!this.earlier && !this.#typed;
  }

  /** What is written: what the terminal shows, and the text from before while it is not given up.
   * `above` says that the terminal shows that one too. */
  whole(shown: Shown, above: boolean): Shown {
    return this.earlier && !above ? joined(this.earlier, shown) : shown;
  }
}
