// What becomes of a ready message: whether it is sent, waits for the end of a turn, or is only put in the
// field. One rule holds all of it: Enter is pressed only where nothing is being asked, since a question on the
// screen would take it for an answer. Needs no page: scripts/messages.test.mjs.
import type { Mark } from "desk-overview-panel";
import type { Touched } from "desk-terminal-panel";

/** One text of the user. */
export interface Ready {
  name: string;
  text: string;
  /** Without it the text is only put in the field, and he presses Enter. */
  sends: boolean;
}

export const MOST = 50;
export const LONGEST_NAME = 80;
export const LONGEST_TEXT = 10_000;

/** What was read from the disk, if it is a list of texts; nothing of it is guessed. */
export function readyOf(given: unknown): Ready[] | null {
  const is = (one: Partial<Ready> | null) => typeof one?.name === "string" && typeof one.text === "string" && typeof one.sends === "boolean";
  return Array.isArray(given) && given.every(is) ? given.map(({ name, text, sends }: Ready) => ({ name, text, sends })) : null;
}

/** Those that have all the typed words in the name or in the text. One found by its name comes first. */
export function found(all: readonly Ready[], typed: string): Ready[] {
  const plain = (text: string) => text.toLocaleLowerCase("bg");
  const words = plain(typed).split(/\s+/).filter(Boolean);
  const has = (text: string) => words.every((word) => plain(text).includes(word));
  const named = all.filter((one) => has(one.name));
  return [...named, ...all.filter((one) => !named.includes(one) && has(`${one.name} ${one.text}`))];
}

/** What a session is now, as far as it is known. */
export interface Stand {
  way: "terminal" | "conversation";
  claude: boolean;
  /** It takes nothing in the middle of a turn, and has no queue. */
  deaf?: boolean;
  /** Its program runs. */
  runs: boolean;
  /** The program works on a turn. */
  works: boolean;
  /** It waits for him: for a permission or an answer. */
  waits: boolean;
  /** Of a terminal: the program has said that it does nothing, and he has touched nothing there since. */
  quiet: boolean;
}

export type Why = "off" | "asks" | "touched";
export type Way = { how: "send" } | { how: "queue" } | { how: "hold" } | { how: "put"; why?: Why | "yours" | "codex" | "command" | "turn" } | { how: "no"; why: Why };

export function wayOf(stand: Stand, text: string, sends: boolean): Way {
  const { way, claude, deaf, runs, works, waits, quiet } = stand;
  if (!runs) return { how: "no", why: "off" };
  if (way === "conversation") {
    // Its field is apart from the question.
    if (waits) return { how: "put", why: "asks" };
    if (!sends) return { how: "put", why: "yours" };
    if (works && deaf) return { how: "put", why: "turn" };
    return { how: works ? "queue" : "send" };
  }
  // What it does in a terminal is not heard: also not whether it asks.
  if (!claude) return { how: "put", why: "codex" };
  if (waits) return { how: "no", why: "asks" };
  if (!sends) return { how: "put", why: "yours" };
  // Claude Code runs it as a command of Windows.
  if (text.trimStart().startsWith("!")) return { how: "put", why: "command" };
  if (works) return { how: "hold" };
  return quiet ? { how: "send" } : { how: "put", why: "touched" };
}

type Own = Mark["own"];
/** What he has typed in one terminal and is still there for all that is known: half a line, a list that is
 * open. It follows the program by its marks. */
export class Untouched {
  /** The start of a program that this is about: after another one nothing of it is known. */
  #start: Touched["start"] | undefined;
  #own: Own = null;
  /** A turn was seen to begin and to end since that start, so the program has shown its empty field. Before that
   * it may show a list, or a question about the folder. */
  #ended = false;
  /** What was typed until here has become a turn, or was the answer to a question. */
  #clean = 0;
  /** Half a line stood there when a question came over it. */
  #under = false;
  /** Counts the turns that have begun. */
  turns = 0;

  hears(own: Own, touched: Touched) {
    if (touched.start !== this.#start) [this.#start, this.#own, this.#ended, this.#clean, this.#under] = [touched.start, null, false, 0, false];
    const was = this.#own;
    if (own === was) return;
    this.#own = own;
    if (own === "over" && (was === "works" || was === "waits")) this.#ended = true;
    if (own === "waits") this.#under = !this.#nothing(touched);
    else if (was === "waits" && own === "works") {
      if (!this.#under) this.#clean = touched.all;
    } else if (own === "works" || own === "open") {
      if (own === "works") this.turns++;
      this.#under = false;
      this.#clean = Math.max(this.#clean, touched.enter);
    }
  }

  /** No half line of his, as far as it is known. */
  #nothing = (touched: Touched) => !this.#under && touched.all <= this.#clean;
  is = (touched: Touched) => touched.start === this.#start && this.#ended && this.#nothing(touched);
}
