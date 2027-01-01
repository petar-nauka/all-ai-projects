// When the user is in a project, and what they missed there. Nothing is asked on a timer: only when they
// come, touch something or go. So an hour in which the computer slept, or stood alone with the project in
// front, counts as an hour away.
import { invoke } from "@tauri-apps/api/core";
import { SvelteMap } from "svelte/reactivity";
import { type Files, joined, type Missed, type Told, type Work } from "./missed";

/** While they work, it is written this often. */
const OFTEN = 60_000;

class Misses {
  /** By project, until the user takes the line off. As long as the window lives. */
  readonly lines = new SvelteMap<number, Missed>();
  /** Where they did something last, by project. */
  readonly last = new SvelteMap<number, Work>();
  readonly #said = new Map<number, number>();

  /** The project is in front of them now. */
  come(project: number) {
    this.#said.set(project, Date.now());
    invoke<Told | null>("visit_project", { project }).then(
      (told) => told && this.#take(project, joined(this.lines.get(project), told)),
      // Without the database the window says so itself, in another place.
      () => {},
    );
  }

  /** A press, a key or the wheel in it. */
  touched(project: number) {
    if (Date.now() - (this.#said.get(project) ?? 0) >= OFTEN) this.come(project);
  }

  /** They go to another project or to another window. Who touched nothing for longer was away already. */
  leave(project: number) {
    if (Date.now() - (this.#said.get(project) ?? 0) < OFTEN) this.come(project);
  }

  /** They wrote to a session, or saved a file. */
  did(project: number, work: Work) {
    if (JSON.stringify(this.last.get(project)) === JSON.stringify(work)) return;
    this.last.set(project, work);
    void invoke("keep_last_work", { project, work }).catch(() => {});
  }

  drop = (project: number) => void this.lines.delete(project);

  #take(project: number, told: Told) {
    this.lines.set(project, told);
    if (!this.last.has(project))
      invoke<Work | null>("last_work", { project }).then(
        (work) => work && !this.last.has(project) && this.last.set(project, work),
        () => {},
      );
    invoke<Files>("files_missed", { project, since: told.since, to: told.to }).then(
      (files) => this.lines.get(project)?.to === told.to && this.lines.set(project, { ...told, files }),
      // No Git, or no answer: then nothing is said of files.
      () => {},
    );
  }
}

export const missed = new Misses();
