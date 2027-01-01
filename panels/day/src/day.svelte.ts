// What the page of the day knows: the record and its sums, what Git says of each project, and the
// text that is made of them. The hours come counted from Rust; nothing is guessed here.
import { SvelteMap } from "svelte/reactivity";
import { dateWords, hour, longWords, W } from "./words.ts";

/** Times in milliseconds. */
export type Session = {
  session: number;
  project: number;
  works: number;
  waits: number;
  open: number;
  heard: boolean;
  turns: number;
  failed: number;
  stopped: number;
  broken: number;
  underWay: boolean;
};
export type Gap = { from: number; to: number; why: "closed" | "off" | "unseen" };
export type Counted = { from: number | null; to: number | null; gaps: Gap[]; sessions: Session[]; projects: Record<string, number>; damaged: boolean };
export type Accepted = { number: number; project: number; session: number; name: string };
export type Day = { date: string; today: string; days: string[]; on: boolean; trouble: string | null; counted: Counted; accepted: Accepted[] };
export type OfDay = { files: number; more: boolean; commits: number };
/** `stopped` is no answer. */
export type Unseen = { state: "noGit" | "noRepository" | "refused" | "stopped" };
export type Git = "asking" | OfDay | Exclude<Unseen["state"], "stopped">;

export interface Bridge {
  /** Without a date, today. */
  day(date: string | null): Promise<Day>;
  git(project: number, date: string): Promise<OfDay>;
  leave(): Promise<void>;
  record(on: boolean): Promise<void>;
  erase(): Promise<void>;
}

/** What the window calls them. `null`: it is no longer in the list. */
export interface Names {
  project(id: number): string | null;
  /** `about`: its program and its account. */
  session(id: number): { name: string; about: string; closed: boolean } | null;
}

export type Project = { id: number; works: number; sessions: Session[]; accepted: Accepted[] };

/** How many days back the record reaches, with today. */
const DAYS = 14;
/** The numbers of today move on while the page is there. */
export const MOVES = 60_000;

/** The date so many days away. At noon no change of the hour reaches another day. */
export const away = (date: string, days: number) => {
  const [year, month, day] = date.split("-").map(Number);
  const at = new Date(Date.UTC(year!, month! - 1, day! + days, 12));
  return at.toISOString().slice(0, 10);
};

export class DayDesk {
  day = $state.raw<Day | null>(null);
  /** Nothing could be read. */
  unread = $state(false);
  /** By project. */
  readonly git = new SvelteMap<number, Git>();
  /** `null` is today, also when midnight has passed. */
  #date: string | null = null;
  #bridge: Bridge;
  /** Another one after each change of the day and at the end: an older answer is not heard. */
  #turn = 0;
  #here = false;

  constructor(bridge: Bridge) {
    this.#bridge = bridge;
  }

  isToday = $derived(this.day !== null && this.day.date === this.day.today);
  /** Whether there is a day before and after this one to go to. */
  earlier = $derived(this.day !== null && this.day.date > away(this.day.today, 1 - DAYS));
  later = $derived(this.day !== null && this.day.date < this.day.today);

  /** The projects in which something happened, by their number. */
  projects = $derived.by(() => {
    const all = new Map<number, Project>();
    const of = (id: number) => {
      const one = all.get(id) ?? { id, works: this.day?.counted.projects[id] ?? 0, sessions: [], accepted: [] };
      all.set(id, one);
      return one;
    };
    for (const session of this.day?.counted.sessions.filter(tells) ?? []) of(session.project).sessions.push(session);
    for (const task of this.day?.accepted ?? []) of(task.project).accepted.push(task);
    return [...all.values()].sort((a, b) => a.id - b.id);
  });

  /** The page is there. */
  begin() {
    this.#here = true;
    this.#date = null;
    return this.load();
  }

  /** The page is gone: no question goes on. */
  end() {
    this.#here = false;
    this.#leave();
  }

  #leave() {
    this.#turn++;
    this.git.clear();
    void this.#bridge.leave().catch(() => {});
  }

  /** By so many days, not past today and not before the first one that is kept. */
  async go(days: number) {
    if (!this.day || !(days < 0 ? this.earlier : this.later)) return;
    const date = away(this.day.date, days);
    this.#date = date >= this.day.today ? null : date;
    this.#leave();
    await this.load();
  }

  /** From the beginning: the record, then Git, one project after the other. */
  async load() {
    this.#leave();
    if (!(await this.look())) return;
    await this.ask();
  }

  /** Only the record. */
  async look() {
    const turn = this.#turn;
    try {
      const day = await this.#bridge.day(this.#date);
      if (turn !== this.#turn) return false;
      if (this.day && this.day.date !== day.date) this.git.clear();
      [this.day, this.unread] = [day, false];
    } catch {
      if (turn !== this.#turn) return false;
      [this.day, this.unread] = [null, true];
      return false;
    }
    return true;
  }

  /** Git, about each project that is shown and was not asked about. Only while the page is before the
   * eyes: who calls this knows. */
  async ask() {
    const [turn, date] = [this.#turn, this.day?.date];
    if (!date || !this.#here) return;
    for (const { id } of this.projects) {
      if (this.git.has(id)) continue;
      this.git.set(id, "asking");
      const answer = await this.#bridge.git(id, date).then(
        (seen): Git | null => seen,
        (e: Partial<Unseen>) => (e.state === "stopped" ? null : (e.state ?? "refused")),
      );
      if (turn !== this.#turn) return;
      if (answer) this.git.set(id, answer);
      else this.git.delete(id);
    }
  }

  /** The window is no longer before the eyes: what is asked is given up, and is asked anew later. */
  rest() {
    if (![...this.git.values()].includes("asking")) return;
    this.#turn++;
    for (const [id, answer] of this.git) if (answer === "asking") this.git.delete(id);
    void this.#bridge.leave().catch(() => {});
  }

  /** Both throw nothing; they answer whether it is done. */
  record = (on: boolean) => this.#change(() => this.#bridge.record(on));
  erase = () => this.#change(() => this.#bridge.erase());

  async #change(what: () => Promise<void>) {
    const done = await what().then(
      () => true,
      () => false,
    );
    await this.look();
    return done;
  }
}

/** „2 ч 14 мин, 9 хода, 1 с грешка, чака те 25 мин“. */
export function sessionWords(one: Session, today: boolean): string {
  const said = [];
  if (one.heard) {
    if (one.works || one.turns) said.push(longWords(one.works));
    if (one.turns) said.push(W.turns(one.turns));
    if (one.failed) said.push(W.failed(one.failed));
    if (one.stopped) said.push(W.stopped(one.stopped));
    if (one.broken) said.push(W.broken(one.broken));
    if (one.underWay) said.push(today ? W.underWay : W.notOver);
  }
  if (one.waits) said.push(W.waited(longWords(one.waits)));
  if (!one.heard && one.open > one.waits) said.push(W.open(longWords(one.open - one.waits)));
  return said.join(", ");
}
/** Whether there is anything to say of it: one that only stood open did nothing. */
export const tells = (one: Session) => !!(one.works || one.turns || one.underWay || one.waits || (!one.heard && one.open));

/** „Записвано от 09:02 до 18:40.“ and each gap in it. */
export function recordWords({ from, to, gaps, damaged }: Counted): string[] {
  if (from === null || to === null) return damaged ? [W.damaged] : [];
  return [W.recorded(hour(from), hour(to)), ...gaps.map((gap) => W[gap.why](hour(gap.from), hour(gap.to))), ...(damaged ? [W.damaged] : [])];
}

/** What Git says, without the button. */
export function gitWords(git: Git, today: boolean): string {
  if (git === "asking") return W.asking;
  if (git === "noGit") return W.noGit;
  if (git === "noRepository") return W.noRepository;
  if (git === "refused") return W.gitSilent;
  // Of an earlier day it is not known which of its files were touched again since.
  if (!today) return `Git: ${W.commitsThen(git.commits)}.`;
  return `Git: ${W.files(git.files, git.more)}; ${W.commits(git.commits)}. ${git.files || git.commits ? W.whoseChanges : ""}`.trim();
}

export const sessionName = (names: Names, id: number) => {
  const known = names.session(id);
  return known ? [known.name, known.about].filter(Boolean).join(" · ") : W.noSession;
};

/** The page as plain text. `only`: of these projects. */
export function dayText(desk: DayDesk, names: Names, waiting: number | null, only: number | null = null): string {
  const { day } = desk;
  if (!day) return "";
  const today = desk.isToday;
  const lines = [`${W.page}, ${dateWords(day.date, true)}`, ...recordWords(day.counted)];
  if (today && waiting !== null && only === null) lines.push(W.waiting(waiting));
  const projects = desk.projects.filter((p) => only === null || p.id === only);
  for (const { id, works, sessions, accepted } of projects) {
    lines.push("", `${names.project(id) ?? W.noProject}${works ? `: ${W.atLeastOne(longWords(works))}` : ""}`);
    for (const one of sessions) lines.push(`- ${sessionName(names, one.session)}: ${sessionWords(one, today)}`);
    if (accepted.length) lines.push(`- ${W.accepted}: ${accepted.map((t) => W.task(t.number, t.name)).join(", ")}`);
    const git = desk.git.get(id);
    if (git && git !== "asking") lines.push(`- ${gitWords(git, today)}`);
  }
  if (!projects.length) lines.push("", W.empty);
  return [...lines, "", W.whose].join("\n");
}

/** What is put in the field of a session. */
export const storyText = (...of: Parameters<typeof dayText>) => `${W.ask}\n\n${dayText(...of)}`;
