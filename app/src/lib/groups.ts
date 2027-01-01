// The row of the projects with its groups: what stands where, and where a tab goes when it is moved.
// Only counts; the row itself is Tabs.svelte. A group is the one of the list on the left: a project
// has its name, and the group is there while one has it. Which are folded here is kept apart from
// the list.

import { W } from "./words.ts";

export interface InRow {
  id: number;
  /** Empty: in no group. */
  group: string;
}

/** What stands next to each other in the row: a group with its projects, or one project alone. */
export interface Part<P extends InRow = InRow> {
  /** Empty for a project alone. */
  group: string;
  folded: boolean;
  projects: P[];
  /** Those with a tab now: all of them, or in a folded group only those that stay. */
  shown: P[];
}

/** The projects of a group stand together, where the first of them is. Those in `stay` keep their tab
 * when the group is folded: the one in front, and one that is being moved. */
export function partsOf<P extends InRow>(open: readonly P[], folded: readonly string[], stay: readonly (number | null | undefined)[]): Part<P>[] {
  const groups = new Map<string, P[]>();
  const parts: { group: string; projects: P[] }[] = [];
  for (const p of open) {
    const there = p.group && groups.get(p.group);
    if (there) {
      there.push(p);
      continue;
    }
    const projects = [p];
    if (p.group) groups.set(p.group, projects);
    parts.push({ group: p.group, projects });
  }
  return parts.map(({ group, projects }) => {
    const isFolded = !!group && folded.includes(group);
    return { group, folded: isFolded, projects, shown: isFolded ? projects.filter((p) => stay.includes(p.id)) : projects };
  });
}

/** The projects of a folded group that have no tab now. */
export const hiddenIn = (part: Part): number[] => part.projects.filter((p) => !part.shown.includes(p)).map((p) => p.id);

/** The order in which they stand, also those in folded groups. */
export const orderOf = (parts: readonly Part[]): number[] => parts.flatMap((part) => part.projects.map((p) => p.id));

/** A new order, and the group that the moved project is in after it. */
export interface Placed {
  tabs: number[];
  group: string;
}

/** Puts a project into the group, before the project `before` or last in it. With no group: before the
 * part `at`, counted without the project itself. */
type Place = { group: string; before: number | null } | { group: ""; at: number };

function put(parts: readonly Part[], id: number, place: Place): Placed {
  const rest = without(parts, id);
  const rows = rest.map((part) => part.projects.map((p) => p.id));
  if ("at" in place) rows.splice(place.at, 0, [id]);
  else {
    const row = rows[rest.findIndex((part) => part.group === place.group)];
    if (!row) return { tabs: orderOf(parts), group: groupOf(parts, id) };
    const at = place.before === null ? row.length : row.indexOf(place.before);
    row.splice(at < 0 ? row.length : at, 0, id);
  }
  return { tabs: rows.flat(), group: place.group };
}

const groupOf = (parts: readonly Part[], id: number) => parts.find((part) => part.projects.some((p) => p.id === id))?.group ?? "";

/** Without this project; a group that had no other is gone. */
const without = (parts: readonly Part[], id: number): Part[] =>
  parts
    .map((part) => ({ ...part, projects: part.projects.filter((p) => p.id !== id), shown: part.shown.filter((p) => p.id !== id) }))
    .filter((part) => part.projects.length);

/** One step with the keys. At the end of an open group it goes out of it, and beside one it goes in;
 * a folded one is passed whole. The same as it was when there is nowhere to go. */
export function step(parts: readonly Part[], id: number, by: 1 | -1): Placed {
  const at = parts.findIndex((part) => part.projects.some((p) => p.id === id));
  const own = parts[at];
  const stays = { tabs: orderOf(parts), group: own?.group ?? "" };
  if (!own) return stays;
  if (own.group && !own.folded) {
    const row = own.projects.map((p) => p.id);
    const to = row.indexOf(id) + by;
    if (to >= 0 && to < row.length) return put(parts, id, { group: own.group, before: by < 0 ? row[to]! : (row[to + 1] ?? null) });
  }
  if (own.group) {
    // Out of it, to this side of it. Alone in it, the group goes and the project stays where it is.
    return put(parts, id, { group: "", at: own.projects.length === 1 ? at : by < 0 ? at : at + 1 });
  }
  const next = parts[at + by];
  if (!next) return stays;
  if (next.group && !next.folded) return put(parts, id, { group: next.group, before: by < 0 ? null : next.projects[0]!.id });
  return put(parts, id, { group: "", at: at + by });
}

/** Out of its group by the menu: right after it. Alone in it, the project stays where it is. */
export function outOf(parts: readonly Part[], id: number): Placed {
  const at = parts.findIndex((part) => part.projects.some((p) => p.id === id));
  return put(parts, id, { group: "", at: parts[at]?.projects.length === 1 ? at : at + 1 });
}

/** Moves a whole group among the other parts. */
export function moveGroup(parts: readonly Part[], group: string, to: number): number[] {
  const own = parts.find((part) => part.group === group);
  if (!own) return orderOf(parts);
  const rest = parts.filter((part) => part !== own);
  rest.splice(Math.max(0, Math.min(to, rest.length)), 0, own);
  return orderOf(rest);
}

/** Where something of the row stands now, from left to right. */
export interface Box {
  /** The name of the group, or a project. */
  group?: string;
  id?: number;
  left: number;
  right: number;
}

const middle = (box: Box) => (box.left + box.right) / 2;

/** A press near the edge of a tab may shake out of it by so much. */
const AROUND = 16;
export const isOver = (box: Pick<Box, "left" | "right">, x: number) => x >= box.left - AROUND && x <= box.right + AROUND;

/** Where a dragged project goes with the mouse at `x`, or null: over its own tab nothing changes. Over
 * the right half of the name of a group, or among its projects, it goes into it; after the last one of
 * them, or after the name of a folded one, it stands alone. `was` is the group that it was taken from:
 * a folded group that it only passes does not keep it, although its tab stands beside that name. */
export function drop(parts: readonly Part[], boxes: readonly Box[], id: number, x: number, was = groupOf(parts, id)): Placed | null {
  const own = boxes.find((box) => box.id === id);
  const passes = parts.some((part) => part.folded && part.group !== was && part.projects.some((p) => p.id === id));
  if (own && !passes && isOver(own, x)) return null;
  const rest = without(parts, id);
  const others = boxes.filter((box) => box.id !== id && (box.id !== undefined || rest.some((part) => part.group === box.group)));
  const near = others.findLast((box) => middle(box) < x);
  if (!near) return put(parts, id, { group: "", at: 0 });
  const at = rest.findIndex((part) => (near.id === undefined ? part.group === near.group : part.projects.some((p) => p.id === near.id)));
  const part = rest[at];
  if (!part) return { tabs: orderOf(parts), group: groupOf(parts, id) };
  if (!part.group) return put(parts, id, { group: "", at: at + 1 });
  if (part.folded) return near.id === undefined && x <= near.right ? put(parts, id, { group: part.group, before: null }) : put(parts, id, { group: "", at: at + 1 });
  const row = part.projects.map((p) => p.id);
  const next = near.id === undefined ? 0 : row.indexOf(near.id) + 1;
  if (next < row.length) return put(parts, id, { group: part.group, before: row[next]! });
  return x <= near.right ? put(parts, id, { group: part.group, before: null }) : put(parts, id, { group: "", at: at + 1 });
}

/** The place of a dragged group among the other parts. `boxes` are those of the names and tabs. */
export function dropGroup(parts: readonly Part[], boxes: readonly Box[], group: string, x: number): number {
  return parts
    .filter((part) => part.group !== group)
    .filter((part) => {
      const own = boxes.filter((box) => (box.id === undefined ? !!part.group && box.group === part.group : part.projects.some((p) => p.id === box.id)));
      return own.length > 0 && (own[0]!.left + own.at(-1)!.right) / 2 < x;
    }).length;
}

export const projectsWords = (count: number) => W.projects(count);
