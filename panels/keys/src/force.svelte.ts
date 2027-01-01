// The keys that are in force in this window now: the one place that everybody asks, the window and
// the panels. Until the window has given what the user changed, and in the trial windows of the panels,
// these are the first keys.
import { COMMANDS } from "./commands";
import { type Keys, keysOf } from "./keys";

class InForce {
  keys = $state.raw<Keys>(keysOf(COMMANDS, {}));

  /** `kept`: the value that the window keeps. From here on every key and every hint is by it. */
  use(kept: unknown) {
    this.keys = keysOf(COMMANDS, kept);
  }

  /** The command that this press means. `panel`: the one that asks, for the commands of its own. A
   * terminal is known by the class that it has. */
  find(e: KeyboardEvent, panel?: string) {
    const terminal = e.target instanceof Element && !!e.target.closest(".terminal");
    return this.keys.find(e, { terminal, panel });
  }
}

export const inForce = new InForce();
