// Writes the last of what it is told, a moment after it was told, so that a letter is no writing.

type Write = (what: string) => Promise<void>;

export class Keeper {
  #pause: number;
  /** What is on the disk; nothing when that is not known. */
  #there: string | null;
  #next: { what: string; write: Write; said: (why: string) => void } | null = null;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** One writing after another: the last one stays. */
  #writing: Promise<void> = Promise.resolve();
  #why = "";

  /** `there`: what is on the disk now. */
  constructor(pause: number, there: string) {
    this.#pause = pause;
    this.#there = there;
  }

  /** `said` hears why it could not be written, and an empty text when it was. */
  told(what: string, write: Write, said: (why: string) => void = () => {}) {
    clearTimeout(this.#timer);
    this.#next = what === this.#there ? null : { what, write, said };
    if (this.#next) this.#timer = setTimeout(() => this.#go(), this.#pause);
  }

  #go() {
    const next = this.#next;
    this.#next = null;
    if (!next) return;
    this.#there = next.what;
    this.#writing = this.#writing.then(() => next.write(next.what)).then(
      () => next.said((this.#why = "")),
      (why) => {
        next.said((this.#why = why instanceof Error ? why.message : String(why)));
        // Not on the disk: it is tried again with what comes next, or at the closing.
        this.#there = null;
        this.#next ??= next;
      },
    );
  }

  /** Writes at once what waits, for a window that is about to close. Gives why it could not. */
  async settled(): Promise<string> {
    clearTimeout(this.#timer);
    await this.#writing;
    this.#go();
    await this.#writing;
    return this.#why;
  }
}
