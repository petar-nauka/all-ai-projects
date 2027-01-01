// The commands of the Rust side (bridge/src/lib.rs), with the forms of crates/desk-changes/src/lib.rs.
import { invoke } from "@tauri-apps/api/core";
import { W } from "./words";

export type Kind = "conflict" | "changed" | "renamed" | "added" | "deleted" | "new";
export type File = {
  /** From the folder of the project, with `/`. */
  path: string;
  was: string | null;
  kind: Kind;
  /** How much of the change is already taken for the next commit. */
  taken: "no" | "part" | "whole";
  /** `.env` and the like: its text is never read. */
  secret: boolean;
  /** Another repository inside this one. */
  folder: boolean;
  /** Git would pass it through a program, which was not started. */
  filtered: boolean;
};
export type Changes = {
  branch: string | null;
  commit: string | null;
  above: boolean;
  files: File[];
  counts: Partial<Record<Kind, number>>;
  more: number;
};

export type Ends = "none" | "lf" | "crLf" | "cr" | "mixed";
export type Side =
  | { is: "text"; text: string; bom: boolean; ends: Ends }
  | { is: "tooLarge"; size: number }
  | { is: "none" | "notText" | "encoding" | "link" | "folder" | "missing" | "outside" | "secret" | "closed" };
export type Texts = { old: Side; new: Side; same: "whole" | "bom" | "ends" | null };

/** What `look` and `readTexts` refuse, they refuse with this. */
export type Unseen = { state: "noGit" | "noRepository" | "stopped" } | { state: "refused"; why: string };

const ask = <T>(name: string, what: Record<string, unknown> = {}) => invoke<T>(`plugin:desk-changes|${name}`, what);

/** Asks Git. An earlier question of this page is given up. */
export const look = (project: number) => ask<Changes>("look", { project });
export const readTexts = (project: number, path: string) => ask<Texts>("texts", { project, path });
export const stop = () => ask<void>("stop");
/** The panel is no longer on the page. */
export const leave = () => ask<void>("leave");

/** Anything else that can come instead of an answer is a fault of the program. */
export const unseen = (e: unknown): Unseen =>
  typeof e === "object" && e && "state" in e ? (e as Unseen) : { state: "refused", why: W.failed };
