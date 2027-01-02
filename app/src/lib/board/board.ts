// „Табло“ without a page: what crates/desk-board reads from `tablo.json`, in which order the tasks come, and the
// words of a message that goes to a session. Nothing of the file is a permission.
import { visible } from "../../../../panels/talk/src/visible.ts";
import { LONGEST_TEXT } from "../messages/rules.ts";
import { T } from "./words.ts";

export type NoCopy = { kind: "far" | "keys" | "gone" | "tooLarge" | "notText" | "noHeading" | "other" } | { kind: "noBlock"; has: number };
export interface Copy {
  text: string;
  from: { file: string; heading: string; block: number } | null;
  /** The whole path, when it is taken from outside the project. */
  outside: string | null;
  fault: NoCopy | null;
}
export interface Choice {
  label: string;
  means: string;
  copy: Copy;
  best: boolean;
}
export interface Task {
  id: string;
  topic: string;
  when: string;
  kind: string;
  title: string;
  effort: string;
  why: string;
  if_not: string;
  steps: string[];
  where: { label: string; session: string } | null;
  copy: Copy;
  choices: Choice[];
  because: string;
  after: string;
  ask: string[];
  more: string[];
  source: string;
  numbers: { n: string; t: string }[];
  due: string;
  stale: string;
}
export interface Board {
  project: string;
  updated: string;
  headline: string;
  lead: string;
  health: { state: string; text: string; proof: string };
  stale_days: number;
  topics: { id: string; name: string }[];
  tasks: Task[];
  paths: { name: string; task: string; stations: { t: string; who: string; s: string; when: string }[] }[];
  auto: { what: string; when: string; state: string }[];
  done: { when: string; what: string; effect: string; seen: string; source: string; live: boolean }[];
  next: { what: string; needs: string; when: string }[];
  words: { w: string; m: string }[];
  links: { t: string; href: string }[];
}
export interface Gap {
  at: string;
  field: string;
  of: string;
  needed: boolean;
}
export interface Found {
  board: Board;
  gaps: Gap[];
  mark: string;
  written: number | null;
  page: number | null;
}
export type Fault = { kind: "broken"; line: number } | { kind: "notBoard" | "notText" | "tooLarge" | "own" | "gone" | "busy" };
export interface Told {
  found: Found | null;
  fault: Fault | null;
  ours: boolean;
}

/** A task and its name on the page. Two of one id are two tasks. One without an id goes by its title: a place in the
 * list would be that of another when one is put before it. */
export interface Placed {
  key: string;
  task: Task;
}
const WHEN = ["now", "week", "later"];
/** In the order of their days, and inside a day as they stand in the file. */
export function placed(board: Board): Placed[] {
  const times = new Map<string, number>();
  const all = board.tasks.map((task) => {
    const name = task.id || `#${task.title}`;
    const time = times.get(name) ?? 0;
    times.set(name, time + 1);
    return { key: time ? `${name} ${time}` : name, task };
  });
  const day = ({ task }: Placed) => (WHEN.includes(task.when) ? WHEN.indexOf(task.when) : 2);
  return all.sort((a, b) => day(a) - day(b));
}
export const isNow = ({ task }: Placed) => task.when === "now";

/** All that is drawn of it: another text is another task, whatever its id says. */
export const signOf = (task: Task) => JSON.stringify(task);

/** What he has answered: by the name of the task, the text that it had then. */
export type Said = ReadonlyMap<string, { sign: string; what: "done" | "answer"; at: number }>;
export const isSaid = (said: Said, one: Placed) => said.get(one.key)?.sign === signOf(one.task);

/** The one that stands large: the one that he has brought up, or the first for today that he has neither answered nor
 * passed over. Those come again when there is no other. `held`: the one that stands there already. Another order in the
 * file does not take it from under his hand. */
export function front(all: Placed[], said: Said, passed: ReadonlySet<string>, chosen: string | null, held: string | null = null): Placed | null {
  const his = all.find((one) => one.key === chosen);
  if (his) return his;
  const open = all.filter((one) => isNow(one) && !isSaid(said, one));
  const left = open.filter((one) => !passed.has(one.key));
  return left.find((one) => one.key === held) ?? left[0] ?? open.find((one) => one.key === held) ?? open[0] ?? null;
}

/** What goes, and what he sees before it goes: the same, with no sign hidden in it. */
export const shown = (text: string) => visible(text).trim();
/** A name or a title is one line: with more it could look like an answer of his in the message. */
export const inLine = (text: string) => shown(text).replace(/\s+/g, " ");
/** `own`: his own words, from the field. `file`: the text stands in another file, which the board only names. */
export type What = { kind: "answer"; text: string; own?: boolean; file?: boolean } | { kind: "done" } | { kind: "ask"; text: string };
export function message(title: string, what: What): string {
  const of = inLine(title);
  if (what.kind === "done") return `${T.from}\n\n${T.done(of)}\n${T.onlyMark}`;
  return `${T.from}\n\n${what.kind === "ask" ? T.asks(of, shown(what.text)) : T.answers(of, shown(what.text))}`;
}

export const fits = (title: string, what: What) => message(title, what).length <= LONGEST_TEXT;

/** `@` before a word can make the program of the session add a file to the message: nobody chose that one. */
const NAMES_A_FILE = /(?<![\p{L}\p{N}_])@\S/u;
/** Why this text needs „Изпрати“ wherever it goes, and whoever wrote the board. */
export function needs(title: string, what: What): "file" | "names" | null {
  if (what.kind === "answer" && what.file) return "file";
  const texts = [title, what.kind === "done" || (what.kind === "answer" && what.own) ? "" : what.text];
  return texts.some((text) => NAMES_A_FILE.test(shown(text))) ? "names" : null;
}

/** An address of the web. Anything else in `links` is a file. */
export const isWeb = (href: string) => /^https?:\/\//i.test(href.trim());
/** Neither: `mailto:` and its kind. A letter alone is a disk. */
export const isOther = (href: string) => !isWeb(href) && /^[a-z][a-z0-9+.-]+:/i.test(href.trim());

const DAY = /^(\d{4})-(\d\d)-(\d\d)(?:[ T](\d\d):(\d\d))?/;
/** Of a day as the file writes it, or null when it is written in words. */
export function timeOf(text: string): number | null {
  const found = DAY.exec(text.trim());
  if (!found) return null;
  const [, year, month, day, hour = 0, minute = 0] = found.map(Number);
  const time = new Date(year!, month! - 1, day, hour || 0, minute || 0);
  return time.getMonth() === month! - 1 && time.getDate() === day ? time.getTime() : null;
}
/** „5 януари“ for a day with numbers, and as it stands otherwise. */
export function dayWords(text: string): string {
  const time = timeOf(text);
  if (time === null) return text;
  const at = new Date(time);
  return T.day(at.getDate(), at.getMonth());
}
/** „14:32“, and with the day when that is not today. */
export function hourWords(time: number, now: number): string {
  const [at, today] = [new Date(time), new Date(now)];
  const hour = `${at.getHours()}:${`${at.getMinutes()}`.padStart(2, "0")}`;
  return at.toDateString() === today.toDateString() ? hour : `${T.day(at.getDate(), at.getMonth())}, ${hour}`;
}

const A_DAY = 86_400_000;
/** So many turns of the session after the board was written, and it may be old. */
export const TURNS = 3;
/** Whether it may be old: by the turns after it, or by the days that the file itself names. */
export function old(found: Found, turns: number, now: number): "turns" | "days" | null {
  const looked = timeOf(found.board.updated) ?? found.written;
  if (looked !== null && now - looked > Math.max(1, found.board.stale_days) * A_DAY) return "days";
  return turns >= TURNS ? "turns" : null;
}
