// What somebody types after the press on „Пусни“ and before the program can hear it. It belongs to one
// session and goes to no other, also when another tab is chosen meanwhile.

/** The text goes to the program when nothing was typed for this long: an Enter that belongs to it must
 * not come a moment after it and answer a question that the program has just asked. */
export const PAUSE = 300;
/** Until then nobody sees the text: an ordinary start is over by then. */
export const SEEN_AFTER = 700;
/** After this it is said that the program does not take it yet. */
export const PATIENCE = 4000;

class Early {
  #text = $state("");
  /** When its first and its last letter came, by the clock of the page. */
  first = 0;
  last = 0;

  get text() {
    return this.#text;
  }
  /** Typed, pasted or taken away. The times come first: who hears of the text asks for them at once. */
  is(text: string, now = performance.now()) {
    this.first = text ? this.first || now : 0;
    this.last = text ? now : 0;
    this.#text = text;
  }
}

const all = new Map<string, Early>();

/** That of this place, by the name of its terminal. */
export function earlyAt(place: string): Early {
  let one = all.get(place);
  if (!one) all.set(place, (one = new Early()));
  return one;
}

/** What the program gets of it: the Enter of the press itself may stand before it, and one that was
 * meant to send it after it. Neither goes in. The spaces are his. */
export const given = (text: string) => text.replace(/^\n+|\n+$/g, "");

/** What is left when `sent` has gone and he has written on meanwhile, or has taken letters away: those
 * are in the program already. */
export const rest = (now: string, sent: string) => (now.startsWith(sent) ? now.slice(sent.length) : sent.startsWith(now) ? "" : now);
