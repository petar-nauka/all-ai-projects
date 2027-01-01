// The projects and the sessions of the trial window with their names, as its Rust side made
// them up. The real window has them from its database.
import { invoke } from "@tauri-apps/api/core";

type Given = { projects: [number, string][]; sessions: [number, number, string | null][] };

class Names {
  #given = $state.raw<Given>({ projects: [], sessions: [] });
  readonly #projects = $derived(new Map(this.#given.projects));
  readonly #sessions = $derived(new Map(this.#given.sessions.map(([n, project, name]) => [n, { project, name }])));

  async ask() {
    this.#given = await invoke<Given>("names");
  }

  get projects() {
    return [...this.#projects.keys()];
  }

  project = (n: number) => this.#projects.get(n) ?? "проект без име";
  session = (n: number) => this.#sessions.get(n)?.name ?? "сесия без име";
  sessionsOf = (project: number) => this.#given.sessions.filter(([, of]) => of === project).map(([n]) => n);
}

export const names = new Names();
