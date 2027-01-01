// „Питай помощник“: what the user writes himself, what it may cost and what came back. By project, and
// kept while the window is open: an answer can take minutes, and he may go elsewhere meanwhile. Nothing of
// it is written to the disk.
import { askHelper, lookAtTask, type Look, type OfProject, type OwnAnswer } from "./helperBridge";

type Of = OfProject & { name: string };
/** The name of the task that he writes here. */
export const nameOf = (project: number) => `own-${project}`;

export class Own {
  task = $state("");
  model = $state("");
  /** What was last looked at: it is shown only for the text and the model that it is of. */
  #looked = $state.raw<{ task: string; model: string; look: Look }>();
  /** Why there is no look, and why there was no answer, as it came. */
  #cannot = $state.raw<unknown>();
  #refused = $state.raw<unknown>();
  works = $state(false);
  answer = $state.raw<OwnAnswer & { model: string; task: string }>();
  #last = 0;

  /** A text was brought here: the keyboard goes to it when the page is drawn. */
  brought = $state(false);

  // No `$derived` here: one is made while the page is drawn, and it is dead when that page has gone.
  get why(): unknown {
    return this.#refused ?? this.#cannot;
  }
  get look(): Look | undefined {
    return this.#looked?.task === this.task && this.#looked.model === this.model ? this.#looked.look : undefined;
  }
  /** Only what he has seen the size and the most of goes out. */
  get maySend(): boolean {
    return !this.works && !!this.look && this.look.worst <= this.look.left;
  }

  /** A text that he brings: in the place of one that has its answer, and otherwise after what he wrote. */
  take(text: string) {
    this.brought = true;
    if (!text.trim()) return;
    this.task = !this.task.trim() || this.task === this.answer?.task ? text : `${this.task.trimEnd()}\n\n${text}`;
  }

  async lookAt(project: Of) {
    const [mine, task, model] = [++this.#last, this.task, this.model];
    if (!task.trim() || !model) return void ([this.#looked, this.#cannot] = [undefined, undefined]);
    const said = await lookAtTask({ project: { number: project.number, folder: project.folder }, projectName: project.name, model, task }).then(
      (look) => ({ look }),
      (why: unknown) => ({ why }),
    );
    if (mine !== this.#last) return;
    if ("look" in said) [this.#looked, this.#cannot] = [{ task, model, look: said.look }, undefined];
    else [this.#looked, this.#cannot] = [undefined, said.why];
  }

  /** He has changed something: what was said of the one before is old. */
  changed = () => void (this.#refused = undefined);

  async send(project: Of) {
    if (!this.maySend) return;
    const [task, model] = [this.task, this.model];
    [this.works, this.#refused, this.answer] = [true, undefined, undefined];
    try {
      const came = await askHelper({ project: { number: project.number, folder: project.folder }, projectName: project.name, model, task, name: nameOf(project.number) });
      this.answer = { ...came, model, task };
    } catch (why) {
      this.#refused = why;
    } finally {
      this.works = false;
    }
  }
}

const all = new Map<number, Own>();
export function ownOf(project: number): Own {
  const own = all.get(project) ?? new Own();
  all.set(project, own);
  return own;
}
