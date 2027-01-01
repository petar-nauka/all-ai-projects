// „Какво изпуснах?“ without a page: what src-tauri/src/missed.rs tells, and the sums that the line shows.
import { language } from "../../../words/both.ts";

/** „14:05“, and on another day „30 декември, 14:05“. */
export function momentWords(at: number, now = new Date()): string {
  const then = new Date(at);
  const say = (form: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(language() === "bg" ? "bg" : "en-GB", form).format(then);
  const hour = say({ hour: "2-digit", minute: "2-digit", hourCycle: "h23" });
  return then.toDateString() === now.toDateString() ? hour : `${say({ day: "numeric", month: "long" })}, ${hour}`;
}

/** Times in milliseconds. */
export type Ended = { at: number; session: number; project: number; how: "done" | "failed" | "broken" | "unsaid" };
/** A check of a task that failed, and that nothing has mended until the user came. */
export type FailedCheck = { task: number; session: number; at: number };
export type Told = { since: number; to: number; turns: Ended[]; whole: boolean; done: number[]; failed: number[]; checks: FailedCheck[] };
/** What Git says; nothing while it is asked, and when it does not know. */
export type Files = { files: number; more: boolean; commits: number };
export type Missed = Told & { files?: Files };
/** Where the user wrote to a session, or saved a file: `Work` of desk-core. */
export type Work = { session: number } | { file: string };
/** The turns of one session: how many, and when the last of them ended. */
export type OfSession = { session: number; turns: number; last: number };
export type Kind = "turns" | "failedTurns" | "broken";

/** They went away again before they took the line off: it keeps its beginning. */
export const joined = (was: Told | undefined, now: Told): Told =>
  was
    ? {
        since: was.since,
        to: now.to,
        turns: [...was.turns, ...now.turns],
        whole: was.whole && now.whole,
        // One that failed first can be finished by now.
        done: [...new Set([...was.done, ...now.done])].filter((one) => !now.failed.includes(one)),
        failed: [...new Set([...was.failed, ...now.failed])].filter((one) => !now.done.includes(one)),
        checks: now.checks,
      }
    : now;

/** Those that failed while they were away. */
export const failedChecks = (line: Told) => line.checks.filter((one) => one.at >= line.since);

const KINDS: Record<Ended["how"], Kind> = { done: "turns", unsaid: "turns", failed: "failedTurns", broken: "broken" };

/** By session, the one that ended last first. */
export function bySession(line: Told, kind: Kind): OfSession[] {
  const all = new Map<number, OfSession>();
  for (const { at, session, how } of line.turns) {
    if (KINDS[how] !== kind) continue;
    const one = all.get(session) ?? { session, turns: 0, last: at };
    all.set(session, { session, turns: one.turns + 1, last: Math.max(one.last, at) });
  }
  return [...all.values()].sort((a, b) => b.last - a.last);
}

/** Whether there is something to tell. A question that waited already when they left is nothing new. */
export const tells = (line: Missed, waits: readonly (number | null)[]): boolean =>
  !!(line.turns.length || line.done.length || line.failed.length || failedChecks(line).length || line.files?.files || line.files?.commits) ||
  waits.some((since) => since !== null && since >= line.since);
