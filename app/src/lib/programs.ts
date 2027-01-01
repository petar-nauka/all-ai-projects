// The programs that the row of sessions can begin. One more line here is one more sign there.
import type { SignName } from "../../../theme/signs/Sign.svelte";
import type { Client } from "./desk";
import { W } from "./words";

/** A client with an account, or the plain terminal, which has none. */
export type Program = Client | "terminal";

/** What a new session can be begun with. „Друг модел“ works inside Claude Code, with an account of its own.
 * OpenCode works only with a model that is paid with a key. */
export type Kind = Client | "other-model";
/** In which program the model of another maker answers; null when he logs in with an account. */
export const paidIn = (kind: Kind): Client | null => (kind === "other-model" ? "claude-code" : kind === "opencode" ? kind : null);

/** `stored` is the name under which the database keeps what was used last. */
export const PROGRAMS: { id: Program; sign: SignName; name: string; stored: string }[] = [
  { id: "claude-code", sign: "claude-code", name: "Claude Code", stored: "Claude Code" },
  { id: "codex", sign: "codex", name: "Codex", stored: "Codex" },
  { id: "opencode", sign: "opencode", name: "OpenCode", stored: "OpenCode" },
  { id: "terminal", sign: "terminal", get name() { return W.terminal; }, stored: "PowerShell" },
];

/** A choice is drawn when it is carried out: after one that is refused the earlier one stands. */
export function notYet(e: Event, now: string) {
  for (const field of (e.target as HTMLElement).closest("fieldset")!.querySelectorAll("input")) field.checked = field.value === now;
}

export const signOfProgram = (stored: string): SignName =>
  PROGRAMS.find((p) => p.stored === stored)?.sign ?? "terminal";
