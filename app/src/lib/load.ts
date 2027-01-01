// What „Процеси“ says of the memory and the processor, without a window. Which process is whose is
// known in Rust: see src-tauri/src/load.rs. The names are of the page.
import { number } from "../../../words/both.ts";
import type { Load, LoadRow } from "./desk";
import { NAMES, programsOf } from "./stops.ts";
import { W } from "./words.ts";

const MB = 1024 * 1024;

/** One line of the list. `name` and `of` are what the user calls it and whose it is. */
export interface Line {
  key: string;
  kind: "place" | "second" | "rest" | "sum";
  name: string;
  of: string;
  memory: string;
  /** What more there is to say of the memory, where it is pointed at. */
  asked: string;
  part: string;
  now: string;
  started: string;
  /** Why it is not to be stopped here, or empty: it can be. Null: nothing is said of it. */
  stays: string | null;
}

export interface Named {
  name: string;
  of: string;
  now: string;
  /** Asked with its row, and with the name of the second program in its group. */
  stays?: (row: LoadRow, second: string | null) => string | null;
}

/** Whole megabytes, as in the Task Manager of Windows. Something that runs never takes nothing. */
export const megabytes = (bytes: number) => `${number(bytes > 0 ? Math.max(1, Math.round(bytes / MB)) : 0)} MB`;

/** A share of the whole computer. The first question has none yet. */
export function share(part: number | null): string {
  if (part === null) return W.processes.measuring;
  const hundredths = part * 100;
  return hundredths > 0 && hundredths < 0.5 ? W.processes.little : `${Math.round(hundredths)}%`;
}

export const computer = ({ memory, whole, part }: Load["computer"]) =>
  W.processes.computer(number(Math.round((memory / MB / 1024) * 10) / 10), number(Math.round(whole / MB / 1024)), share(part));

function started({ started }: LoadRow): string {
  const all = started.reduce((sum, p) => sum + p.count, 0);
  if (!all) return "";
  return W.processes.started(all, programsOf(started));
}

const numbers = (row: LoadRow) => ({
  memory: megabytes(row.memory),
  asked: W.processes.asked(megabytes(row.asked)),
  part: share(row.part),
});

/** The places in the order of the page, then what belongs to all, then the sum. `nameOf` gives nothing for a
 * place that the page has just closed: it stands under its number until the next question. */
export function lines(load: Load, order: string[], nameOf: (place: string) => Named | undefined): Line[] {
  const at = (row: LoadRow) => (order.includes(row.place) ? order.indexOf(row.place) : order.length);
  const inOrder = (rows: LoadRow[]) => rows.toSorted((a, b) => at(a) - at(b));
  const named = (row: LoadRow): Named => nameOf(row.place) ?? { name: row.place, of: "", now: "" };
  const secondIn = (place: string) => {
    const one = load.seconds.find((row) => row.place === place);
    return one ? (one.client ? NAMES[one.client] : W.processes.stays.program) : null;
  };
  const places = inOrder(load.places).map((row): Line => {
    const { name, of, now, stays } = named(row);
    return { key: row.place, kind: "place", name, of, now, ...numbers(row), started: started(row), stays: stays?.(row, secondIn(row.place)) ?? null };
  });
  const seconds = inOrder(load.seconds).map((row): Line => ({
    key: `second ${row.place}`,
    kind: "second",
    name: W.processes.second(row.client ? NAMES[row.client] : W.processes.stays.program),
    of: W.processes.startedFrom(named(row).name),
    ...numbers(row),
    now: W.processes.secondNow,
    started: "",
    stays: null,
  }));
  const { rest } = load;
  const all = [...load.places, ...load.seconds, rest];
  // One share that is not known makes the sum not known.
  const part = all.reduce((sum: number | null, row) => (sum === null || row.part === null ? null : sum + row.part), 0);
  const sum = (what: "memory" | "asked") => all.reduce((n, row) => n + row[what], 0);
  return [
    ...places,
    ...seconds,
    { key: "rest", kind: "rest", name: W.processes.rest, of: W.processes.restOf, ...numbers(rest), now: W.processes.restNow, started: "", stays: null },
    { key: "sum", kind: "sum", name: W.processes.sum, of: "", ...numbers({ ...rest, memory: sum("memory"), asked: sum("asked"), part }), now: "", started: "", stays: null },
  ];
}
