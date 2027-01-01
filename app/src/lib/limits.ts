// How much is left of the limits of an account: src-tauri/src/limits.rs. The programs give what is
// used; what is left is reckoned here, and the number of the program is said beside it.
import { invoke } from "@tauri-apps/api/core";
import { language } from "desk-words";
import type { Session } from "./desk";
import { W } from "./limits-words.ts";

/** One limit, as it was told last. */
export interface One {
  /** How long its window is. Null when that was not told. */
  minutes: number | null;
  /** The name of the model whose limit this is, or null for that of the whole account. */
  model: string | null;
  /** In percent. Null when no number was told. */
  used: number | null;
  near: "far" | "little" | "reached" | null;
  /** In seconds since 1970. */
  resetsAt: number | null;
  /** When it was told, in milliseconds since 1970. */
  at: number;
  from: "claude-terminal" | "claude-talk" | "codex";
}

export interface Limits {
  all: One[];
  /** The program answered, and this login has no such limits. */
  none: boolean;
  /** Why the last reading gave nothing. */
  why: string | null;
  /** The status line of Claude Code in a terminal: whether it can be ours, whether the user lets it,
   * and whether the last start of this session has it. */
  line: { can: boolean; on: boolean; heard: boolean };
  /** The question for the numbers in a conversation with Claude Code: it does not run there, may be asked,
   * is asked now, or gave no number the last time. */
  talk: "off" | "free" | "asks" | "nothing";
}

/** The limits, or null when the program did not answer the question. */
export const limitsOf = (id: number) => invoke<Limits>("limits_of", { id }).catch(() => null);
export const letLimitsLine = (id: number, on: boolean) => invoke<Limits>("let_limits_line", { id, on });
/** Asks Claude Code in the conversation of this session. `works`: not now, something goes on there. */
export const askLimits = (id: number) => invoke<"asked" | "works" | "off">("ask_limits", { id });

const MINUTE = 60_000;
const WEEK = 10_080;
const two = (n: number) => `${n}`.padStart(2, "0");

/** 31.12. in Bulgarian, 31 Dec in English. */
const dayOf = (then: Date) =>
  language() === "bg" ? `${two(then.getDate())}.${two(then.getMonth() + 1)}.` : then.toLocaleDateString("en-GB", { day: "numeric", month: "short" });

/** The day only when it is another one. */
export function whenOf(seconds: number, now: number) {
  const then = new Date(seconds * 1000);
  const hour = `${two(then.getHours())}:${two(then.getMinutes())}`;
  return then.toDateString() === new Date(now).toDateString() ? W.at(hour) : W.onDay(dayOf(then), hour);
}

export function nameOf({ minutes, model }: Pick<One, "minutes" | "model">): string {
  if (model !== null) return W.weekOf(model);
  if (minutes === null) return W.limit;
  if (minutes === WEEK) return W.week;
  if (minutes % 1440 === 0) return W.days(minutes / 1440);
  return minutes % 60 === 0 ? W.hours(minutes / 60) : W.minutes(minutes);
}

/** How old a number is, in words. */
export function ago(at: number, now: number): string {
  const minutes = Math.floor((now - at) / MINUTE);
  if (minutes < 1) return W.justNow;
  if (minutes < 60) return W.minutesAgo(minutes);
  const hours = Math.floor(minutes / 60);
  return hours < 24 ? W.hoursAgo(hours) : W.daysAgo(Math.floor(hours / 24));
}

/** Its window has begun anew since it was told, so its number is of another time. */
export const isOver = (one: One, now: number) => one.resetsAt !== null && one.resetsAt * 1000 <= now;
/** Rounded up, so that a limit that is almost reached is not said to be free. */
export const usedOf = (used: number) => Math.min(100, Math.ceil(used));

export type Mark = "" | "little" | "reached";
export interface Row {
  name: string;
  /** The sentence: what stands before the thick words, they, and what stands after them. */
  before: string;
  thick: string;
  after: string;
  mark: Mark;
  /** Empty for a row that nobody has told. */
  age: string;
  /** The same as the end of this row, when the rows are not of one age. */
  told: string;
}

function row(one: One, sentence: string, mark: Mark, age: string): Row {
  // A name can come from a server: only the last pair is ours.
  const [from, to] = [sentence.lastIndexOf("<b>"), sentence.lastIndexOf("</b>")];
  const [before, thick, after] = from < 0 ? [sentence, "", ""] : [sentence.slice(0, from), sentence.slice(from + 3, to), sentence.slice(to + 4)];
  const told = !age ? "" : sentence.endsWith(".") ? ` ${W.told(age)}` : W.toldToo(age);
  return { name: nameOf(one), before, thick, after, mark, age, told };
}

/** The sentence of a limit without a number. */
function near(one: One, name: string, when: string): string {
  if (one.near === "far") return when ? W.farUntil(name, when) : W.far(name);
  if (one.near === "little") return when ? W.littleUntil(name, when) : W.little(name);
  if (one.near === "reached") return when ? W.reachedUntil(name, when) : W.reached(name);
  return when ? W.noNumberUntil(name, when) : W.noNumber(name);
}

export function rowOf(one: One, now: number): Row {
  const name = nameOf(one);
  const age = ago(one.at, now);
  const when = one.resetsAt === null ? "" : whenOf(one.resetsAt, now);
  if (isOver(one, now)) return row(one, W.begunAnew(name, when), "", age);
  const reached = one.near === "reached" || (one.used !== null && one.used >= 100);
  const mark = reached ? "reached" : one.near === "little" || (one.used !== null && one.used >= 90) ? "little" : "";
  if (one.used === null) return row(one, near(one, name, when), mark, age);
  const used = usedOf(one.used);
  if (one.near === "reached") return row(one, when ? W.usedUpUntil(name, used, when) : W.usedUp(name, used), mark, age);
  return row(one, when ? W.leftUntil(name, 100 - used, used, when) : W.left(name, 100 - used, used), mark, age);
}

type Kind = Pick<Session, "program" | "way">;
const isTalkWithClaude = (session: Kind) => session.program !== "Codex" && session.program !== "OpenCode" && session.way !== "terminal";
const hasPercent = (all: readonly One[], now: number) => all.some((one) => one.used !== null && !isOver(one, now));

/** What stands in the field. In a conversation in which Claude Code told only the five hours, and those
 * without a number, the week is named too: otherwise it seems forgotten. */
export function rowsOf(limits: Limits, session: Kind, now: number): Row[] {
  const rows = limits.all.map((one) => rowOf(one, now));
  if (!isTalkWithClaude(session) || !rows.length || hasPercent(limits.all, now) || limits.all.some((one) => one.minutes === WEEK && one.model === null)) return rows;
  const week: One = { minutes: WEEK, model: null, used: null, near: null, resetsAt: null, at: now, from: "claude-talk" };
  return [...rows, row(week, W.notSaid(W.week), "", "")];
}

/** In a conversation with Claude Code without a percent: the one step that may bring it. `pressed`: the
 * person has just asked, so a refusal is said also when an older number stands there. */
export function stepOf(limits: Limits, session: Kind, now: number, pressed: boolean): string {
  if (!isTalkWithClaude(session)) return "";
  const has = hasPercent(limits.all, now);
  // It is said already, in the place of the rows.
  if (limits.none && !limits.all.length) return "";
  if (limits.talk === "nothing" && (!has || pressed)) return W.gaveNone;
  if (has) return "";
  return limits.talk === "off" ? W.notStarted : limits.talk === "free" ? W.press : "";
}

/** For the row that stays when the field is folded: only what is of now, and of one model only when it is
 * near its end. */
export function shortOf(all: readonly One[], now: number): string {
  const said = all
    .filter((one) => !isOver(one, now) && (one.model === null || rowOf(one, now).mark))
    .map((one) => {
      const name = nameOf(one);
      if (one.near === "reached") return W.shortReached(name);
      if (one.used !== null) return W.shortLeft(name, 100 - usedOf(one.used));
      return one.near === "little" ? W.shortLittle(name) : W.shortNone(name);
    });
  return said.join(" · ");
}

/** Why there is no number, in a few words. */
export function nothingYet(limits: Limits, session: Kind): string {
  if (session.program === "Codex") return limits.none ? W.codexHasNone : (limits.why ?? W.notReadYet);
  if (session.way !== "terminal") return limits.none ? W.claudeHasNone : W.nothingSaid;
  const { can, on, heard } = limits.line;
  if (!can) return W.noProgram;
  if (!on) return W.terminalSilent;
  return heard ? W.afterFirstAnswer : W.afterNextStart;
}
