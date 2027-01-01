// Where an item lands, worked out from the order and the places of the items. No page here.

/** An item with its two ends along the row, in points. */
export interface Spot {
  id: string;
  from: number;
  to: number;
}
type Stays = (id: string) => boolean;
const NONE: Stays = () => false;

/** The order after the item has gone to this place, the first being 0. For the caller. */
export function moved<T>(order: readonly T[], item: T, to: number): T[] {
  if (!order.includes(item)) return [...order];
  const rest = order.filter((one) => one !== item);
  return rest.toSpliced(Math.max(0, to), 0, item);
}

/** The places to which this item may go: up to the nearest ones that stay, on both sides. */
function room(order: readonly string[], id: string, stays: Stays): { at: number; first: number; last: number } | null {
  const at = order.indexOf(id);
  if (at < 0 || stays(id)) return null;
  const first = order.findLastIndex((one, i) => i < at && stays(one)) + 1;
  const wall = order.findIndex((one, i) => i > at && stays(one));
  return { at, first, last: (wall < 0 ? order.length : wall) - 1 };
}

/** One place back or forward, or `null` when the item cannot go there. */
export function stepTo(order: readonly string[], id: string, by: -1 | 1, stays: Stays = NONE): number | null {
  const free = room(order, id, stays);
  const to = free && free.at + by;
  return to === null || to < free!.first || to > free!.last ? null : to;
}

/** Where the item goes when it is let go at this point of the row, and where the mark for that
 * stands. It passes another one at its middle. `null` when nothing would change. */
export function landing(row: readonly Spot[], id: string, point: number, stays: Stays = NONE): { to: number; mark: number } | null {
  const free = room(row.map((one) => one.id), id, stays);
  if (!free) return null;
  const passed = row.filter((one) => one.id !== id && (one.from + one.to) / 2 < point).length;
  const to = Math.min(free.last, Math.max(free.first, passed));
  if (to === free.at) return null;
  // The two that it would stand between; past the last one and before the first there is one.
  const [before, after] = to > free.at ? [row[to], row[to + 1]] : [row[to - 1], row[to]];
  return { to, mark: before && after ? (before.to + after.from) / 2 : (before?.to ?? after!.from) };
}

/** How near to an end the row begins to go on, in points. */
const NEAR = 48;

/** How hard the row goes on by itself: from -1 to 1, and 0 when the point is not near an end. */
export function pull(point: number, from: number, to: number): number {
  const near = Math.min(NEAR, (to - from) / 3);
  const back = (from + near - point) / near;
  const on = (point - (to - near)) / near;
  return on > 0 ? Math.min(1, on) : back > 0 ? -Math.min(1, back) : 0;
}
