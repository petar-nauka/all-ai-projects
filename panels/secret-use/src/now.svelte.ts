// What waits, runs and was refused at this moment. One for the whole page: the corner and the page of
// the uses read the same.
import { watch, type Now } from "./bridge";

class Told {
  now = $state.raw<Now>({ questions: [], running: [], ended: [], notes: [], helpers: { questions: [], waiting: [], running: [], ended: [] } });
  #begun = false;

  begin() {
    if (this.#begun) return;
    this.#begun = true;
    watch((now) => (this.now = now)).catch(() => (this.#begun = false));
  }
}
export const told = new Told();
