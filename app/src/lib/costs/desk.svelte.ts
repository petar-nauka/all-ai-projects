// What the page „Колко струва“ has read, and what is open on it. It stays while he looks at another page.
import { bridge, type Costs, type Period, sumsOf } from "./costs";
import { C } from "./words";

class CostsDesk {
  costs = $state.raw<Costs | null>(null);
  failed = $state("");
  period = $state<Period>(7);
  /** The projects whose accounts and models are seen. */
  open = $state.raw<ReadonlySet<number>>(new Set());
  said = $state("");
  seen = $derived(this.costs && sumsOf(this.costs, this.period));

  async read() {
    try {
      this.costs = await bridge.read();
      this.failed = "";
    } catch (why) {
      this.failed = C.notRead(String(why));
    }
  }

  async change(how: () => Promise<Costs>, done: string) {
    try {
      this.costs = await how();
      this.said = done;
    } catch (why) {
      this.said = C.notDone(String(why));
    }
  }

  press(project: number) {
    const rest = [...this.open].filter((one) => one !== project);
    this.open = new Set(this.open.has(project) ? rest : [...rest, project]);
  }
}
export const costsDesk = new CostsDesk();
