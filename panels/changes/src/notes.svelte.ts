// The notes of all projects, as the window keeps them. Each change is on the disk before it is seen. What is
// being written and is not saved lives here too, so that it is there when he comes back to the page.
import { SvelteMap } from "svelte/reactivity";
import { LONGEST, type Note, type Place } from "./notes.ts";
import { W } from "./words.ts";

/** One that is being written: new, or `number` changed. */
export interface Draft extends Place {
  number: number | null;
  text: string;
}

export class ChangeNotes {
  all = $state.raw<Note[]>([]);
  /** Why what was kept does not open, in words. Nothing is written over it. */
  broken = $state("");
  readonly drafts = new SvelteMap<number, Draft>();
  readonly #write: (all: Note[]) => Promise<unknown>;
  #taken = () => {};
  /** One after the other, each from what the one before it left. The first waits for what was kept: without it
   * it would be written over. */
  #writes: Promise<unknown> = new Promise<void>((yes) => (this.#taken = yes));
  /** The last saving of a project: a second one of the same note must know that it has a number by then. */
  readonly #saves = new Map<number, Promise<void>>();

  constructor(write: (all: Note[]) => Promise<unknown>) {
    this.#write = write;
  }

  take(all: Note[], broken: string) {
    this.all = all;
    this.broken = broken;
    this.#taken();
  }

  of = (project: number) => this.all.filter((one) => one.project === project);

  #change(make: (all: Note[]) => Note[]): Promise<void> {
    const done = this.#writes.then(async () => {
      if (this.broken) throw new Error(this.broken);
      const next = make(this.all);
      await this.#write(next);
      this.all = next;
    });
    this.#writes = done.catch(() => {});
    return done;
  }

  /** One that was begun elsewhere and has words is saved first: nothing that he wrote goes. */
  async begin(project: number, draft: Draft) {
    if (this.drafts.get(project)?.text.trim()) await this.save(project);
    this.drafts.set(project, draft);
  }

  type(project: number, text: string) {
    const draft = this.drafts.get(project);
    if (draft) this.drafts.set(project, { ...draft, text });
  }

  leave = (project: number) => void this.drafts.delete(project);

  save(project: number): Promise<void> {
    const before = this.#saves.get(project) ?? Promise.resolve();
    const one = before.catch(() => {}).then(() => this.#save(project));
    this.#saves.set(project, one);
    return one;
  }

  async #save(project: number) {
    const draft = this.drafts.get(project);
    if (!draft) return;
    const { text, path, side, from, lines, before, after, removed } = draft;
    let { number } = draft;
    if (!text.trim()) throw new Error(W.notes.empty);
    if (text.length > LONGEST) throw new Error(W.notes.tooLong(LONGEST));
    await this.#change((all) => {
      // One that was taken away meanwhile, with the others that were sent, is put in anew.
      if (all.some((one) => one.number === number)) return all.map((one) => (one.number !== number ? one : { ...one, text, sent: one.text === text ? one.sent : null }));
      number = Math.max(0, ...all.map((one) => one.number)) + 1;
      return [...all, { number, project, path, side, from, lines, before, after, removed, text, sent: null }];
    });
    const now = this.drafts.get(project);
    if (now === draft) this.leave(project);
    // Typed on while the disk was answering: it is the same note.
    else if (now && now.number === draft.number && now.from === from && now.side === side && now.path === path) this.drafts.set(project, { ...now, number });
  }

  remove(number: number) {
    for (const [project, draft] of this.drafts) if (draft.number === number) this.leave(project);
    return this.#change((all) => all.filter((one) => one.number !== number));
  }

  removeSent = (project: number) => this.#change((all) => all.filter((one) => one.project !== project || !one.sent));

  /** One that was changed while the text was going has not gone. */
  went = (notes: Note[], to: string, at: number) =>
    this.#change((all) => all.map((one) => (notes.some((other) => other.number === one.number && other.text === one.text) ? { ...one, sent: { to, at } } : one)));

  /** The project is no longer in the program. */
  forget(project: number) {
    this.leave(project);
    return this.of(project).length ? this.#change((all) => all.filter((one) => one.project !== project)) : Promise.resolve();
  }
}
