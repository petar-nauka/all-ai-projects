// The tasks of the lead sessions, from the panel in project-desk/panels/tasks. By its files and
// not by its name, because the window also needs its words and what it knows of the tasks, and a
// second copy of it would know nothing.
import { SvelteMap } from "svelte/reactivity";
import { tasks } from "../../../panels/tasks/src/tasks.svelte";
import { form } from "../../../panels/tasks/src/words";
import { W } from "./words";

export { form };
export { FORMS } from "../../../panels/tasks/src/words";

export { default as TasksPanel } from "../../../panels/tasks/src/TasksPanel.svelte";
export type { HandOver, Where } from "../../../panels/tasks/src/tasks.svelte";
export { begin, placeOf, showAnswer, showProposal, showTask, tasks } from "../../../panels/tasks/src/tasks.svelte";
export { notRunning, shortState, troubleWords } from "../../../panels/tasks/src/words";
/** What was proposed in a project and is not approved yet: it stays after a closing. */
export { saved, unapproved } from "../../../panels/tasks/src/bridge";
export type { State, Trouble } from "../../../panels/tasks/src/bridge";

/** The task that a session has in its hands now. */
export const taskOf = (session: number) =>
  [...tasks.rows.values()].find((row) => row.session === session && ["handed", "works", "waits"].includes(row.group));

/** The text that asks the lead session for a proposal, by project, while the user writes it. */
export const requests = new SvelteMap<number, string>();

/** It has to come back in the form that the panel reads. A client that breaks a long line in
 * the terminal would break the form, so the lines are short. */
export function requestNow(): string {
  const R = W.request;
  // The words of the form are those that stand in it, in the language of all the rest.
  const [, task, goal, , result, file, depends, accept] = form().split("\n").map((line) => line.split(":")[0]!);
  const rules = [R.begins(task!), R.needed(goal!, result!, accept!), R.file(file!), R.depends(depends!), R.command(accept!), R.long, R.wait];
  return `${R.work}\n\n\n\n${R.form}\n\n${form()}\n\n${rules.map((rule) => `- ${rule}`).join("\n")}`;
}

/** Where the user writes what has to be done. */
export const gapOf = (request: string) => request.indexOf("\n\n") + 2;
