// What src-tauri/src/harness.rs answers, and what the page makes of it. Without a window, for the tests.
import { H } from "./harnessWords.ts";

export type Level = 1 | 2 | 3;
export const LEVELS = [1, 2, 3] as const;
export const levelName = (level: Level) => H.levels[(["small", "middle", "large"] as const)[level - 1]!].name;

export type Why = { is: "link" | "no-folder" | "gone" | "denied" | "locked" | "full" | "read-only" | "changed" | "no-bin" | "guards" | "too-long" | "unsure" } | { is: "other"; said: string };
export interface Row {
  path: string;
  there: { is: "new" } | { is: "kept" } | { is: "blocked"; why: Why };
  /** That only the user can fill in. */
  places: number;
  /** A session of Claude Code runs a command by it. */
  runs: boolean;
  lacksEnv: boolean;
  /** A new `.gitignore` where there are files already. */
  filters: boolean;
}
/** What the check would start that is not of the harness: a file, or a line in the settings of Git. */
export type Foreign = { is: "file"; path: string } | { is: "git"; file: string; line: string | null };
export type Stands = { is: "free" } | { is: "instructions"; files: string[] } | { is: "foreign"; by: Foreign } | { is: "set-up"; level: Level | null; grows: boolean };
export interface Seen {
  stands: Stands;
  rows: Row[];
  all: number[];
  python: boolean;
  /** What the way back would do with the files of the last press. */
  made: Still;
  /** Other instructions, that stop nothing. */
  also: string[];
  version: string;
}
export interface Still {
  goes: string[];
  stays: { path: string; why: Why }[];
}
export interface Written {
  what: "written";
  count: number;
  level: Level;
  places: number;
  grown: boolean;
  lacksEnv: boolean;
}
export interface Back {
  gone: number;
  stayed: { path: string; why: Why }[];
}
export type Fault =
  | { kind: "owner" | "day" | "damaged" | "newer" }
  | { kind: "changed"; left: string[] }
  | { kind: "folder"; why: Why }
  | { kind: "file"; path: string; why: Why; left: string[] }
  | { kind: "disk"; said: string }
  | { kind: "copy"; path: string };

export function whyWords(why: Why): string {
  if (why.is === "other") return why.said;
  const name = why.is.replace(/-(.)/g, (_, letter: string) => letter.toUpperCase());
  return H.why[name as keyof typeof H.why];
}

/** What Rust says, or what else was thrown. */
export function faultWords(e: unknown): string {
  const fault = (e ?? {}) as Partial<Fault>;
  const stayed = (fault as { left?: string[] }).left ?? [];
  const left = stayed.length ? [H.faults.left(stayed.join(", "))] : [];
  switch (fault.kind) {
    case "changed":
      return left.length ? [H.faults.changedMeanwhile, ...left].join(" ") : H.faults.changed;
    case "folder":
      return H.faults.folder(whyWords(fault.why!));
    case "file":
      return [H.faults.file(fault.path!, whyWords(fault.why!)), ...left].join(" ");
    case "disk":
      return H.faults.disk(fault.said!);
    case "copy":
      return H.faults.copy(fault.path!);
    case undefined:
      return e instanceof Error ? e.message : String(e);
    default:
      return H.faults[fault.kind];
  }
}

/** The levels that can be written here: all in a new folder, the larger ones in one that is set up. */
export function levelsFor(stands: Stands): Level[] {
  if (stands.is === "free") return [...LEVELS];
  if (stands.is === "set-up" && stands.grows && stands.level) return LEVELS.filter((one) => one > stands.level!);
  return [];
}

/** What is said of a file by itself, and the rest in one row: they are only texts, and new. */
export function sorted(rows: Row[]): { alone: Row[]; rest: Row[] } {
  const speaks = (row: Row) => row.places > 0 && row.path === "AGENTS.md";
  const alone = (row: Row) => row.there.is !== "new" || row.runs || row.filters || speaks(row);
  return { alone: rows.filter(alone), rest: rows.filter((row) => !alone(row)) };
}

/** The files of a press that did not come to its end look like instructions of his own, or like a project that is
 * set up. */
export function unfinished({ stands, made }: Seen, asked: boolean): boolean {
  // One of them that cannot be read now may be of the press.
  const ofIt = [...made.goes, ...made.stays.filter((one) => one.why.is !== "changed").map((one) => one.path)];
  if (stands.is === "instructions") return stands.files.every((path) => ofIt.includes(path));
  // After a whole press it is not asked about any more.
  return stands.is === "set-up" && asked && made.goes.length > 0;
}

/** How many files would be written; none when one of them cannot be. */
export function toWrite(rows: Row[], runs: boolean): number {
  if (rows.some((row) => row.there.is === "blocked")) return 0;
  return rows.filter((row) => row.there.is === "new" && (runs || !row.runs)).length;
}

/** What a session is asked for after a press. Of the check only where all of it is new: a project that grows may have
 * other programs beside it, and its own files speak of it. */
export function textFor({ level, grown, lacksEnv }: Pick<Written, "level" | "grown" | "lacksEnv">, folder: string): string {
  const M = H.message;
  return [...(grown ? [M.grow(level, folder)] : [M.fill(level), M.check]), ...(lacksEnv ? [M.env] : [])].join(" ");
}

/** The name was given by whoever made the file, and this is read by a model: only a plain one goes in. */
const plain = (path: string) => (/^[\w.\/-]{1,60}$/.test(path) ? path : H.message.someFile);

/** What a session is asked for where the program writes nothing. */
export function planFor(stands: Stands, folder: string): string {
  const M = H.message;
  if (stands.is !== "foreign") return M.plan(folder);
  return [M.planNew(folder), stands.by.is === "git" ? M.noGit : M.noCheck(plain(stands.by.path))].join(" ");
}

/** Why the program writes nothing. */
export function ownWords(stands: Stands, project: string): string {
  if (stands.is === "instructions") return H.has(project, stands.files.join(", "));
  if (stands.is !== "foreign") return "";
  const { by } = stands;
  return [by.is === "file" ? H.foreign(by.path) : by.line ? H.foreignGit(by.line, by.file) : H.unreadGit(by.file), H.foreignWhy].join(" ");
}

/** The day here, `2027-01-02`. */
export function dayOf(now: Date): string {
  const two = (n: number) => `${n}`.padStart(2, "0");
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}
