// The picture as the page has it. One for the whole page: every part looks here, and the
// bridge tells what became different. Nothing is asked on a timer.
import { SvelteMap } from "svelte/reactivity";
import { type Colour, type Group, type Mark, type Project, type Row, type Switch, type Where, watch } from "./bridge";

import { W } from "./words";

export { colourOf, signOf, sinceWhen } from "./drawn";

class Picture {
  groups = $state.raw<Group[]>([]);
  readonly marks = new SvelteMap<number, Mark>();
  readonly projects = new SvelteMap<number, Project>();
  readonly rows = new SvelteMap<string, Row>();
  /** The keys of the rows, in the order of the overview. */
  order = $state.raw<string[]>([]);
  notices = $state.raw<Switch>({ on: true, trouble: null });
  diagnostic = $state("");
  /** Grows with every piece that came. */
  turn = $state(0);
  problem = $state("");
}

export const picture = new Picture();

const takers = new Set<(where: Where) => void>();
let begun = false;

/** Every part calls it; only the first call does something. */
export function begin() {
  if (begun) return;
  begun = true;
  watch((word) => {
    if ("go" in word) return takers.forEach((take) => take(word.go));
    const now = word.picture;
    if (now.whole) {
      picture.groups = now.groups;
      picture.marks.clear();
      picture.projects.clear();
      picture.rows.clear();
    }
    for (const session of now.marksGone) picture.marks.delete(session);
    for (const mark of now.marks) picture.marks.set(mark.session, mark);
    for (const project of now.projectsGone) picture.projects.delete(project);
    for (const project of now.projects) picture.projects.set(project.project, project);
    for (const row of now.rows) picture.rows.set(row.key, row);
    if (now.order) {
      const here = new Set(now.order);
      for (const key of [...picture.rows.keys()]) if (!here.has(key)) picture.rows.delete(key);
      picture.order = now.order;
    }
    if (now.notices) picture.notices = now.notices;
    if (now.diagnostic !== null) picture.diagnostic = now.diagnostic;
    picture.turn++;
  }).catch((e) => {
    begun = false;
    picture.problem = String(e);
  });
}

/** `take` hears where a pressed notice of Windows leads. Returns what ends it. */
export function whenNoticePressed(take: (where: Where) => void): () => void {
  begin();
  takers.add(take);
  return () => void takers.delete(take);
}

/** What the tab of a project says by its colour, or nothing. For the colour itself: `colourOf`. */
export const projectColour = (project: number): Colour | null => picture.projects.get(project)?.colour ?? null;

/** What these projects have together. One that is named twice counts once, and one that is not in
 * the picture has nothing. The library has the words of each project; only a sum gets them here. */
export function numbersOf(projects: readonly number[]): Pick<Project, "works" | "waits" | "words"> {
  const all = [...new Set(projects)].flatMap((project) => picture.projects.get(project) ?? []);
  if (all.length === 1) return all[0]!;
  const works = all.reduce((sum, p) => sum + p.works, 0);
  const waits = all.reduce((sum, p) => sum + p.waits, 0);
  return { works, waits, words: [works && W.inWork(works), waits && W.waiting(waits)].filter(Boolean).join(" · ") };
}

/** How many wait for the person in all projects. */
export const waitingInAll = () => [...picture.projects.values()].reduce((sum, p) => sum + p.waits, 0);
