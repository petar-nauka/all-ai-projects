import type { Line, Take } from "./bridge";

/** What he can choose for a whole group. `gone`: what was removed on the other computer goes here too. */
export type All = "there" | "here" | "gone";

/** Something here would go, and nothing would come for it. */
const removes = (line: Line) => line.there === null;
export const isGone = (line: Line) => line.since === "goneThere" && line.ways.includes("there");

/** A press for a whole group. That something here goes is its own choice, and never comes with
 * „от файла“ for all. `own`: the places of the group in the list. */
export function forAll(lines: Line[], takes: (Take | null)[], own: number[], all: All): (Take | null)[] {
  const next = [...takes];
  for (const at of own) {
    const line = lines[at]!;
    if (all === "gone") {
      if (isGone(line)) next[at] = "there";
    } else if (line.ways.includes(all) && !(all === "there" && removes(line))) next[at] = all;
  }
  return next;
}

/** What became of the things of one kind: they are new here, stand in the place of what was here,
 * are gone here too, or came beside what is here. */
export type Did = { key: "fresh" | "replaced" | "gone" | "both"; own: Line[] };

/** What a bringing did by his choices, in this order and without what has nothing. `stayed`: the
 * names of what could not be done after all; that is told apart. */
export function didOf(lines: Line[], takes: (Take | null)[], stayed: string[]): Did[] {
  const key = ({ there, here }: Line, take: Take | null | undefined) =>
    take === "both" ? "both" : take !== "there" ? null : there === null ? "gone" : here === null ? "fresh" : "replaced";
  const done = lines.map((line, at) => ({ line, key: stayed.includes(line.name) ? null : key(line, takes[at]) }));
  const all = (["fresh", "replaced", "gone", "both"] as const).map((one) => ({ key: one, own: done.filter((d) => d.key === one).map((d) => d.line) }));
  return all.filter(({ own }) => own.length);
}
