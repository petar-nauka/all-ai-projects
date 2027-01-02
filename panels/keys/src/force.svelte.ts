// The keys that are in force in this window now: the one place that everybody asks, the window and
// the panels. Until the window has given what the user changed, and in the trial windows of the panels,
// these are the first keys.
import { COMMANDS } from "./commands";
import { type Keys, keysOf } from "./keys";

class InForce {
  /** What was chosen by its name, while it goes the way of its key. */
  #chosen: string | undefined;
  keys = $state.raw<Keys>(keysOf(COMMANDS, {}));

  /** `kept`: the value that the window keeps. From here on every key and every hint is by it. */
  use(kept: unknown) {
    this.keys = keysOf(COMMANDS, kept);
  }

  /** The command that this press means. `panel`: the one that asks, for the commands of its own. A
   * terminal is known by the class that it has. */
  find(e: KeyboardEvent, panel?: string) {
    if (this.#chosen) return this.#chosen;
    const terminal = e.target instanceof Element && !!e.target.closest(".terminal");
    return this.keys.find(e, { terminal, panel });
  }

  /** A command as if its key was pressed where the keyboard is, also when it has none: whoever hears the
   * key does it, and with the same doubts. Only for one that works everywhere or outside a terminal. */
  press(id: string) {
    this.#chosen = id;
    try {
      (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, cancelable: true }));
    } finally {
      this.#chosen = undefined;
    }
  }
}

export const inForce = new InForce();
