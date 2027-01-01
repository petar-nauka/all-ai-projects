// Where the person is in the overview. It is kept while the overview is not on the page, so
// that coming back finds the list as it was left.

import type { GroupId } from "./bridge";

/** A row, how far below the top of the list it stands, and the one above it. */
export type Spot = { key: string; y: number; previous: Spot | null };

class Place {
  /** The row that the keys move from. */
  current = $state<string | null>(null);
  /** The decisions that wait were asked for. */
  waiting = $state(false);
  spot: Spot | null = null;
  /** The rows as they were drawn last, to know which one went and which only came nearer. */
  drawn: { order: string[]; groups: Map<string, GroupId> } = { order: [], groups: new Map() };
  /** The keyboard was in the list. */
  focused = false;
}

export const place = new Place();

/** Goes to the first decision that waits, now or as soon as the overview is on the page. For
 * the key of the window, `Ctrl+Shift+J`: the window shows the overview and calls this. */
export function showWaiting() {
  place.waiting = true;
}
