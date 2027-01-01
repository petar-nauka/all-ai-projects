// The limits of all accounts, for the page of theirs and for the choice of an account: what is old, and
// what stands in each cell. The numbers are those of limits.ts, kept by src-tauri/src/limits.rs.
import { invoke } from "@tauri-apps/api/core";
import { A } from "./all-limits-words.ts";
import { ago, isOver, type Limits, type Mark, nameOf, type One, shortOf, usedOf, whenOf } from "./limits.ts";

/** What one account has told. Of a conversation it says whether one of this account runs. */
export type OfAccount = Limits & { account: string };

/** Of every account on the list. Nobody is asked anything for it. */
export const limitsOfAll = () => invoke<OfAccount[]>("limits_of_all");
/** Asks for the limits of an account: Codex by a short server, Claude Code in a conversation that runs. */
export const readLimitsOf = (account: string) => invoke<"asked" | "works" | "off" | "another" | "no-answer">("read_limits_of", { account });
export const letLimitsLineOf = (account: string, on: boolean) => invoke<void>("let_limits_line_of", { account, on });

/** From then on a number is drawn as an old one: the account can be at work elsewhere too. */
const OLD = 15 * 60_000;
const [FIVE, WEEK] = [300, 10_080];

export interface Cell {
  name: string;
  thick: string;
  rest: string;
  mark: Mark;
  /** When it was told, in words. */
  age: string;
}

export function cellOf(one: One, now: number): Cell {
  const when = one.resetsAt === null ? "" : whenOf(one.resetsAt, now);
  const cell = (thick: string, mark: Mark = "", rest = when && A.resets(when)): Cell => ({ name: nameOf(one), thick, rest, mark, age: ago(one.at, now) });
  if (isOver(one, now)) return cell(A.wasReset(when), "", A.noNew);
  if (one.near === "reached" || (one.used !== null && one.used >= 100)) return cell(A.reached, "reached");
  if (one.used !== null) return cell(A.left(100 - usedOf(one.used)), one.near === "little" || one.used >= 90 ? "little" : "");
  if (one.near === "little") return cell(A.little, "little");
  return one.near === "far" ? cell(A.noNumber, "", [A.notReached, when && A.resets(when)].filter(Boolean).join(", ")) : cell(A.noNumber);
}

export interface Line {
  five: Cell | null;
  week: Cell | null;
  /** By model, and each window of another length. */
  others: Cell[];
  /** The one age of all of them, or nothing when they differ. */
  age: string;
  old: boolean;
}

export function lineOf(all: readonly One[], now: number): Line {
  const cell = (minutes: number) => {
    const one = all.find((one) => one.minutes === minutes && one.model === null);
    return one ? cellOf(one, now) : null;
  };
  const others = all.filter((one) => one.model !== null || (one.minutes !== FIVE && one.minutes !== WEEK));
  const ages = new Set(all.map((one) => ago(one.at, now)));
  return { five: cell(FIVE), week: cell(WEEK), others: others.map((one) => cellOf(one, now)), age: ages.size === 1 ? [...ages][0]! : "", old: isOld(all, now) };
}

/** Something that still counts was told long ago. A window that has begun anew says that by itself. */
const isOld = (all: readonly One[], now: number) => all.some((one) => !isOver(one, now) && now - one.at >= OLD);

/** One line beside an account that can be chosen, or nothing when nothing is known. */
export function shortOfAccount(all: readonly One[], now: number): string {
  const short = shortOf(all, now);
  if (!short || !isOld(all, now)) return short;
  // The oldest of what stands there: nothing seems newer than it is.
  return A.shortOld(short, ago(Math.min(...all.filter((one) => !isOver(one, now)).map((one) => one.at)), now));
}
