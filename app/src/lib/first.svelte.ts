// A question that may be asked once more when no answer comes, and has one answer all the same.

/** After this it is said that no answer has come, with a button that asks again. Nothing is asked again by itself. */
export const LATE_AFTER = 15000;

/** The first answer counts, of whichever asking; what comes after it is heard by nobody. So who waits for
 * `answer` goes on once, and a start that stands after it is one start. What is asked must itself start
 * nothing: it may run twice at the same time. */
export class First<T> {
  late = $state(false);
  over = false;
  readonly answer: Promise<T>;
  #ask: (again: boolean, over: () => boolean) => Promise<T>;
  #give!: (answer: T) => void;
  #fail!: (why: unknown) => void;
  #timer: ReturnType<typeof setTimeout> | undefined;

  constructor(ask: (again: boolean, over: () => boolean) => Promise<T>) {
    this.#ask = ask;
    this.answer = new Promise((give, fail) => ([this.#give, this.#fail] = [give, fail]));
    this.#go(false);
  }

  again() {
    if (!this.over) this.#go(true);
  }

  #go(again: boolean) {
    clearTimeout(this.#timer);
    this.late = false;
    this.#timer = setTimeout(() => (this.late = true), LATE_AFTER);
    void this.#ask(again, () => this.over).then(
      (answer) => this.#end() && this.#give(answer),
      (why) => this.#end() && this.#fail(why),
    );
  }

  #end(): boolean {
    if (this.over) return false;
    this.over = true;
    clearTimeout(this.#timer);
    this.late = false;
    return true;
  }
}
