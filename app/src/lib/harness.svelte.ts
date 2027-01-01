// Project Harness in the window: which projects are asked about, and what stands over each now. It is here and not
// in the line, which is made anew whenever another project comes to the front.
import { invoke } from "@tauri-apps/api/core";
import { SvelteMap } from "svelte/reactivity";
import { type Back, dayOf, type Level, type Seen, type Written } from "./harness";

/** After a press, until it is closed. */
export type After = Written | { what: "back"; back: Back };

class Harness {
  asks = $state.raw<number[]>([]);
  /** The list is open, from the offer or from the menu. */
  readonly open = new SvelteMap<number, "offer" | "menu">();
  readonly after = new SvelteMap<number, After>();

  /** At the start, and after a project was added. That it does not open is said when he wants something of it. */
  ask = async () => {
    this.asks = await invoke<number[]>("harness_asks").catch(() => []);
  };

  look = (project: number, level: Level) => invoke<Seen>("harness_look", { project, level });
  text = (project: number, level: Level, owner: string, path: string) => invoke<string>("harness_text", { project, level, owner, day: dayOf(new Date()), path });
  copy = () => invoke<string>("harness_copy");

  async write(project: number, level: Level, owner: string, runs: boolean, seen: Seen) {
    const count = await invoke<number>("harness_write", { project, level, owner, day: dayOf(new Date()), runs });
    const entry = seen.rows.find((row) => row.path === "AGENTS.md");
    this.after.set(project, {
      what: "written",
      count,
      level,
      places: entry?.there.is === "new" ? entry.places : 0,
      grown: seen.stands.is === "set-up",
      lacksEnv: seen.rows.some((row) => row.lacksEnv),
    });
    this.open.delete(project);
    this.asks = this.asks.filter((one) => one !== project);
  }

  async back(project: number) {
    const back = await invoke<Back>("harness_back", { project });
    this.open.delete(project);
    this.after.set(project, { what: "back", back });
  }

  async answer(project: number, answer: "notNow" | "never" | "neverAny") {
    this.asks = await invoke<number[]>("harness_answer", { project, answer });
  }

  /** From the menu of the project, also after „Не питай“. */
  show(project: number) {
    this.after.delete(project);
    this.open.set(project, "menu");
  }

  close(project: number) {
    this.open.delete(project);
    this.after.delete(project);
  }
}

export const harness = new Harness();
