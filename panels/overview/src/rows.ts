// Where a session stands in the part for the left edge: on top when it needs the person, below
// when it only works. Worked out without a page.
import type { Row } from "./bridge";

/** The numbers of the sessions, in the order in which they are drawn. */
export type Places = { top: number[]; works: number[] };

/** One row for each session. In the overview a session can have several: it works again, and an
 * earlier result of it still waits to be looked at. What needs the person is the one that counts. */
export function sessionsOf(rows: readonly Row[]): { top: Row[]; works: Row[] } {
  const top = new Map<number, Row>();
  const works = new Map<number, Row>();
  for (const row of rows) {
    const part = row.group === "works" ? works : top;
    const { session } = row.where;
    if (!part.has(session)) part.set(session, row);
  }
  for (const session of top.keys()) works.delete(session);
  return { top: [...top.values()], works: [...works.values()] };
}

/** `held`: the person has the mouse or the keyboard in the part. Then no row that is drawn leaves
 * its place, so that a press goes to the session that was seen there; what is new comes after the
 * others. `open`: those that work are drawn. */
export function settle(was: Places, now: Places, held: boolean, open: boolean): Places {
  if (!held) return now;
  const below = open ? was.works : [];
  const top = [...was.top, ...now.top.filter((one) => !was.top.includes(one) && !below.includes(one))];
  return { top, works: [...below, ...now.works.filter((one) => !top.includes(one) && !below.includes(one))] };
}
