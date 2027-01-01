// What a person has done at the keyboard of a terminal, counted. The window asks this before it presses Enter
// for him: half a line of his, or a list that he has opened, would get that Enter. No text is kept.

/** What the terminal answers by itself: who it is, where its cursor is, that it has the keyboard, its colours;
 * and the mouse that is only moved or whose wheel is turned. */
const BY_ITSELF = [
  /^\x1b\[[?>=]?[\d;:]*\$?[cRnuyt]$/,
  /^\x1b\[[IO]$/,
  /^\x1b[P\]_][^]*(\x07|\x1b\\)$/,
  /^\x1b\[<(3[2-9]|[4-9]\d|1\d\d);\d+;\d+[Mm]$/,
];

export type Touched = { /** One for each start of a program. */ start: object; /** Everything, Enter among it. */ all: number; /** How many there were with the last Enter. */ enter: number };

/** From one start of a program to the next. */
export class Touch {
  #all = 0;
  #enter = 0;

  hears(typed: string) {
    if (!typed || BY_ITSELF.some((one) => one.test(typed))) return;
    this.#all++;
    if (typed === "\r") this.#enter = this.#all;
  }

  now = (): Touched => ({ start: this, all: this.#all, enter: this.#enter });
}
