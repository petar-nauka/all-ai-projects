// Which models stand in the list of a session, and in which order: ModelChoice.svelte.
import { byFit, canWork, type Chosen, found, type List, type Model, type Place } from "./modelPlaces.ts";

/** So many of a place before he asks for all. */
export const AT_FIRST = 5;
/** Of one place at once: more than this nobody reads, and the search is above. */
export const MOST = 200;

export interface Group {
  place: Place;
  /** What is shown of it now. */
  models: Model[];
  /** So many it has in all, of those that were looked for. */
  of: number;
}

/** `first`: the names that are shown first, for a place whose models we know. `above`: the one that he used last
 *  and that stands over the groups; among the few of its place it is not shown again. */
export function groups(places: Place[], lists: ReadonlyMap<string, List>, words: string, open: ReadonlySet<string>, first: (place: string) => string[], above: Chosen | null = null): Group[] {
  const looks = !!words.trim();
  return places.flatMap((place) => {
    const all = lists.get(place.id)?.models ?? [];
    const named = first(place.id);
    const at = (model: Model) => (named.includes(model.name) ? named.indexOf(model.name) : named.length);
    const sorted = byFit(looks ? found(all, words) : all).sort((a, b) => Number(canWork(b)) - Number(canWork(a)) || at(a) - at(b));
    if (looks && !sorted.length) return [];
    if (looks || open.has(place.id)) return [{ place, models: sorted.slice(0, MOST), of: sorted.length }];
    const few = sorted.filter((one) => above?.place !== place.id || above.model !== one.name).slice(0, AT_FIRST);
    return [{ place, models: few, of: sorted.length }];
  });
}

/** The model of a choice, when its list has it. */
export const modelOf = (lists: ReadonlyMap<string, List>, chosen: Chosen | null): Model | null =>
  (chosen && lists.get(chosen.place)?.models.find((one) => one.name === chosen.model)) || null;
