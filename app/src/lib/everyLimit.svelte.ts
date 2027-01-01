// The limits of all accounts for whoever shows them now. They are asked for when somebody begins to
// look and when the program says that one has changed; no program is asked anything by that.
import { limitsOfAll, type OfAccount } from "./all-limits";

class AllLimits {
  /** By account; null until the first answer. */
  all = $state.raw<ReadonlyMap<string, OfAccount> | null>(null);
  /** The last question failed. What was told before it stays. */
  failed = $state(false);
  /** For how old a number is, and for a window that begins anew while the page is open. */
  now = $state(Date.now());
  #turn = 0;

  ask = async () => {
    const mine = ++this.#turn;
    const all = await limitsOfAll().catch(() => null);
    if (mine !== this.#turn) return;
    this.now = Date.now();
    this.failed = !all;
    if (all) this.all = new Map(all.map((one) => [one.account, one]));
  };

  /** Until the answer is called. */
  watch(): () => void {
    void this.ask();
    // Sent by src-tauri/src/limits.rs.
    window.addEventListener("desk-limits", this.ask);
    const timer = setInterval(() => (this.now = Date.now()), 30_000);
    return () => {
      clearInterval(timer);
      window.removeEventListener("desk-limits", this.ask);
    };
  }
}

export const allLimits = new AllLimits();
