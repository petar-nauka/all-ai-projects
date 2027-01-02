// What each project costs: what src-tauri/src/costs.rs answers, and the sums of it for a number of days. What is
// not known is null or marked, and is never 0. The form of the file: crates/desk-costs/src/form.rs.
import { invoke } from "@tauri-apps/api/core";

/** Times are in milliseconds, money in billionths of a dollar. A part that is missing is not known. */
export interface Sum {
  sent?: number;
  /** In the place of `sent`, with what was read again from the memory: nobody says how much that was. */
  whole?: number;
  answered?: number;
  cached?: number;
  cost?: number;
  /** So many questions without a count, and the most that they can have cost. */
  unknown?: number;
  most?: number;
}
export interface Worked {
  s: number;
  p: number;
  a?: string;
  g?: string;
  works: number;
  waits: number;
  turns: number;
  heard: boolean;
}
export interface Spent extends Sum {
  s: number;
  p: number;
  a?: string;
  g: string;
  on?: string;
  m: string;
  least?: boolean;
}
export interface Day {
  projects: Record<string, number>;
  accounts: Record<string, Record<string, number>>;
  sessions: Worked[];
  spent: Spent[];
}
export type Trouble = { what: "newer" | "damaged" } | { what: "notRead" | "notWritten"; why: string };
export interface Costs {
  today: string;
  since: { hours?: string; tokens: string };
  counts: boolean;
  records: boolean;
  days: Record<string, Day>;
  undated: Spent[];
  trouble: Trouble | null;
}

export const bridge = {
  read: () => invoke<Costs>("project_costs"),
  erase: () => invoke<Costs>("erase_costs"),
  count: (on: boolean) => invoke<Costs>("count_costs", { on }),
};

export const PERIODS = [7, 30] as const;
export type Period = (typeof PERIODS)[number];

/** The first day of so many, with today. */
export function firstOf(today: string, days: number): string {
  const at = new Date(`${today}T00:00:00Z`);
  at.setUTCDate(at.getUTCDate() - days + 1);
  return at.toISOString().slice(0, 10);
}

/** What was said of a number: it is known, it is the least that it can be, or nothing is known. */
export interface Known {
  /** Null: not known. */
  n: number | null;
  least: boolean;
}

/** One model of one account. */
export interface OfModel {
  on: string | null;
  model: string;
  /** Of Claude Code and Codex with an official login: it is never added up with the others. */
  own: boolean;
  sum: Sum;
  least: boolean;
}

export interface Line {
  time: Known;
  sessions: number;
  /** The hours of the sessions added up, also of those that worked side by side. */
  together: Known;
  turns: number;
  /** Sent and answered, of the subscriptions. Null when none of them worked here. */
  tokens: Known | null;
  cached: Known | null;
  /** Of other models, with what is sent again at each step. Null when there were none. */
  others: Known | null;
  /** What is paid for other models. Null when there were none. `free`: all of them are on this computer. */
  money: (Known & { most: number; free: boolean }) | null;
}

export interface Part extends Line {
  /** Null: gone before it was written down. */
  account: string | null;
  program: string | null;
  models: OfModel[];
}

export interface OfProject extends Line {
  project: number;
  parts: Part[];
  /** Spent before the counting began: it has no day, so it is in no sum. */
  before: OfModel[];
}

const OWN = new Set(["claude", "codex", "windows"]);
const TELLS = new Set(["claude", "codex"]);
export const HERE = "ollama-here";
const FIELDS = ["sent", "whole", "answered", "cached", "cost", "unknown", "most"] as const;

const isOwn = (one: Spent) => TELLS.has(one.g) && !!one.on && OWN.has(one.on);

function add(to: Sum, more: Sum) {
  for (const field of FIELDS) if (more[field] !== undefined) to[field] = (to[field] ?? 0) + more[field];
}

function models(all: Spent[]): OfModel[] {
  const found = new Map<string, OfModel>();
  for (const one of all) {
    // What had no price stands by itself, so that the money beside a number is of that number.
    const key = JSON.stringify([one.on ?? null, one.m, one.cost !== undefined]);
    let to = found.get(key);
    if (!to) found.set(key, (to = { on: one.on ?? null, model: one.m, own: isOwn(one), sum: {}, least: false }));
    add(to.sum, one);
    to.least ||= !!one.least;
  }
  return [...found.values()].sort((a, b) => size(b.sum) - size(a.sum));
}
export const size = (sum: Sum) => (sum.sent ?? 0) + (sum.whole ?? 0) + (sum.answered ?? 0);

/** `quiet`: sessions of a program that tells its tokens have worked, and some of them told none. */
function lineOf(time: number, worked: Worked[], spent: Spent[], quiet: boolean): Line {
  const of = models(spent);
  // Tokens without hours: the days were not recorded.
  const deaf = worked.some((one) => !one.heard) || (!worked.length && spent.length > 0);
  const together = worked.reduce((all, one) => all + one.works, 0);
  const hours = (n: number): Known => ({ n: deaf && !n ? null : n, least: deaf && n > 0 });
  const own = of.filter((one) => one.own);
  const others = of.filter((one) => !one.own);
  const least = quiet || own.some((one) => one.least);
  const sum = (all: OfModel[], ...fields: (keyof Sum)[]) => {
    const known = all.flatMap(({ sum }) => fields.map((field) => sum[field]).filter((n) => n !== undefined));
    return known.length ? known.reduce((a, b) => a + b, 0) : null;
  };
  const known = (n: number | null, least: boolean): Known => ({ n, least: least && n !== null });
  const missed = others.some((one) => one.least || (one.sum.unknown ?? 0) > 0);
  const paid = others.filter((one) => one.on !== HERE);
  const cost = sum(paid, "cost");
  return {
    time: hours(time),
    sessions: new Set([...worked, ...spent].map((one) => one.s)).size,
    together: hours(together),
    turns: worked.reduce((all, one) => all + one.turns, 0),
    tokens: own.length || quiet ? known(sum(own, "sent", "answered"), least) : null,
    cached: own.length ? known(sum(own, "cached"), least) : null,
    others: others.length ? known(sum(others, "whole", "sent", "answered"), missed) : null,
    money: others.length
      ? {
          n: paid.length ? cost : 0,
          least: cost !== null && paid.some((one) => one.least || (one.sum.unknown ?? 0) > 0 || one.sum.cost === undefined),
          most: sum(paid, "most") ?? 0,
          free: !paid.length,
        }
      : null,
  };
}

export interface Seen {
  from: string;
  /** Those that worked longest first. */
  projects: OfProject[];
  all: Line;
}

/** The sums of so many days, with today. */
export function sumsOf(costs: Costs, period: Period): Seen {
  const from = firstOf(costs.today, period);
  const days = Object.entries(costs.days).filter(([date]) => date >= from && date <= costs.today);
  const sessions = days.flatMap(([date, day]) => day.sessions.map((one) => ({ date, ...one })));
  const spent = days.flatMap(([, day]) => day.spent);
  // By day: a session that told its tokens yesterday can have worked in a terminal today.
  const told = new Set(days.flatMap(([date, day]) => day.spent.map((one) => `${date} ${one.s}`)));
  const isQuiet = (one: Worked & { date: string }) =>
    (!one.g || TELLS.has(one.g)) && (one.works > 0 || one.turns > 0 || !one.heard) && isCounted(costs, one.date) && !told.has(`${one.date} ${one.s}`);
  const ids = new Set([...sessions, ...spent, ...costs.undated].map((one) => one.p));

  const projects = [...ids].map((project): OfProject => {
    const worked = sessions.filter((one) => one.p === project);
    const own = spent.filter((one) => one.p === project);
    const time = (of: (day: Day) => number | undefined) => days.reduce((all, [, day]) => all + (of(day) ?? 0), 0);
    const keyOf = (one: { a?: string; g?: string }) => JSON.stringify([one.a ?? null, one.g ?? null]);
    const parts = [...new Set([...worked, ...own].map(keyOf))].map((key): Part => {
      const [account, program] = JSON.parse(key) as [string | null, string | null];
      const here = worked.filter((one) => keyOf(one) === key);
      const of = own.filter((one) => keyOf(one) === key);
      const spentTime = account === null ? here.reduce((all, one) => all + one.works, 0) : time((day) => day.accounts[project]?.[account]);
      return { account, program, models: models(of), ...lineOf(here.length ? spentTime : 0, here, of, here.some(isQuiet)) };
    });
    const inOrder = parts.sort((a, b) => (b.time.n ?? 0) - (a.time.n ?? 0));
    return {
      project,
      parts: inOrder,
      before: models(costs.undated.filter((one) => one.p === project)),
      ...lineOf(time((day) => day.projects[project]), worked, own, worked.some(isQuiet)),
    };
  });
  const time = projects.reduce((all, one) => all + (one.time.n ?? 0), 0);
  const all = lineOf(time, sessions, spent, sessions.some(isQuiet));
  // The hours of one of them are not known, so those of all are more.
  for (const what of ["time", "together"] as const) if (all[what].n && projects.some((one) => one[what].n === null || one[what].least)) all[what].least = true;
  return {
    from,
    projects: projects.sort((a, b) => (b.time.n ?? 0) - (a.time.n ?? 0) || a.project - b.project),
    all,
  };
}
/** On a day before the counting nothing is missing: the page says from when it counts. */
const isCounted = (costs: Costs, date: string) => costs.counts && date >= costs.since.tokens;
