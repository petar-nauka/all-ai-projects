// A list that has just been drawn was read by nobody. A second press that was meant for the one before it, or for the
// button that stood there, would accept it: the button of a list can be pressed only after this moment.
const UNREAD = 1000;

export class Unread {
  is = $state(false);
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** With every list that is drawn anew. */
  drawn() {
    this.is = true;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => (this.is = false), UNREAD);
  }
}
