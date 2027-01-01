// What the marks say of a session, for the row of tabs. By the name that the bundler gives the
// panel, which stands behind a link: by its real path it would be a second picture, and empty.
import type { Mark } from "desk-overview-panel";
import { begin, picture } from "../../node_modules/desk-overview-panel/src/picture.svelte";

/** Whether the session waits for the user. */
export function waitsForUser(session: number): boolean {
  begin();
  return picture.marks.get(session)?.class === "waits";
}

/** Since when it waits for the user, if it does. */
export function waitingSince(session: number): { session: number; since: number | null } | undefined {
  begin();
  const mark = picture.marks.get(session);
  return mark?.class === "waits" && !mark.kept ? { session, since: mark.since } : undefined;
}

/** What the session does, and nothing of what was so before the closing. */
export function doesNow(session: number) {
  begin();
  const mark = picture.marks.get(session);
  return mark && !mark.kept ? mark.class : undefined;
}

/** Whether a session of the project does. */
export function waitsInProject(project: number): boolean {
  begin();
  return !!picture.projects.get(project)?.waits;
}

const DRAWN = ["works", "waits", "failed", "over"] as const;
/** What a look draws on the tab of the session and over it. Nothing for a session at rest, and for
 * what is remembered from before the closing. */
export function stateOf(session: number): (typeof DRAWN)[number] | undefined {
  begin();
  const mark = picture.marks.get(session);
  return mark && !mark.kept ? DRAWN.find((one) => one === mark.look) : undefined;
}

/** Names the last end of a turn of the session, also of one that failed. Another name is another
 * end. Nothing while it works or waits, and nothing of what was so before the closing. */
export function endOf(session: number): string {
  begin();
  const mark = picture.marks.get(session);
  return mark && !mark.kept && ["over", "failed", "closed"].includes(mark.class) ? `${mark.class} ${mark.since}` : "";
}

/** The last turn did not end by itself. */
export const looksStopped = (session: number): boolean => picture.marks.get(session)?.look === "stopped";

/** Whether the session is in the middle of something, or it is not known. */
export const mayWork = (session: number): boolean =>
  !["open", "over", "failed", "closed"].includes(picture.marks.get(session)?.class ?? "");

export const markWords = (session: number): string => picture.marks.get(session)?.words ?? "";

/** What the program of a session says itself, whatever stands over it, and whether it is sure to do nothing.
 * Nothing of what was so before the closing. */
export function ownWord(session: number): Pick<Mark, "own" | "rests"> {
  begin();
  const { own, rests } = picture.marks.get(session) ?? { own: null, rests: false };
  return { own, rests };
}
