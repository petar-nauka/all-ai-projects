// The commands of the Rust side (bridge/src/lib.rs), with its forms (bridge/src/desk.rs, past.rs) and
// those of the library (crates/desk-secret-use: question.rs, record.rs).
import { Channel, invoke } from "@tauri-apps/api/core";
import type { HelperNote, HelpersNow } from "./helperBridge";

/** `mixed`: a word with letters of two alphabets. */
export type Piece = { text: string; mixed: boolean };
export type Wanted = { number: number; name: string; variable: string };
export type Question = {
  number: number;
  session: string;
  title: string;
  secrets: Wanted[];
  project: string;
  folder: string;
  /** The program with its full path, and each argument by itself. */
  command: Piece[][];
  signs: number;
  files: string[];
  warnings: string[];
  code: boolean;
  until_the_end: boolean;
  /** It is for the key of the MCP server with this name. */
  server: string | null;
  /** When nobody has answered by then it is refused. */
  until: number;
};
export type Run = { number: number; session: string; title: string; secrets: Wanted[]; command: Piece[][]; since: number; not_asked: boolean };
export type How = { exit: number } | "stopped_by_user" | "session_over" | "asker_gone" | "window_closed" | "server_changed";
export type Ended = Run & { how: How; at: number };
/** `closed`: the session may not ask any more. `server`: it is of the key of an MCP server. */
/** Of a helper it is `helper`, and `words` is empty. */
export type Note = { session: string; words: string; helper: HelperNote | null; closed: boolean; read: boolean; server: boolean; /** It got the names in a `.env`. Such a one stands beside any other of its session. */ names: boolean };
export type Now = { questions: Question[]; running: Run[]; ended: Ended[]; notes: Note[]; helpers: HelpersNow };
export type Said = "once" | "untilTheEnd" | "no";

export type End = "runs" | "saidNo" | "nobodyAnswered" | "unknown" | { notStarted: string } | { ended: { how: How; seconds: number } };
export type Past = {
  number: number;
  at: number;
  session: string;
  project: string;
  secrets: string[];
  command: string[];
  allowed: "once" | "until_the_end" | "earlier" | "server" | null;
  end: End;
};
export type Permission = { session: string; sessionName: string; secret: number; name: string };
/** `why`: why no session can ask, if none can. */
export type Kept = { past: Past[]; more: boolean; allowed: Permission[]; why: string | null };

const ask = <T>(name: string, what: Record<string, unknown> = {}) => invoke<T>(`plugin:desk-secret-use|${name}`, what);

/** `take` hears what is now, and again after each change. */
export function watch(take: (now: Now) => void) {
  const page = new Channel<Now>();
  page.onmessage = take;
  return ask<void>("watch", { page });
}
/** `gone`: the question does not wait any more, and nothing was given. `locked`: the same press is wanted
 * again, with the password of „Тайни“, and the question waits on. `lockedWithHello`: or with Windows Hello. */
export type Heard = "given" | "gone" | "locked" | "lockedWithHello";
/** With what he opens them: a password, or Windows Hello. */
export type By = { password: string } | "hello";
export const answer = (number: number, said: Said, by?: By) =>
  ask<Heard>("answer", { number, said, password: by && by !== "hello" ? by.password : null, hello: by === "hello" });
export const stop = (number: number) => ask<boolean>("stop", { number });
export const takeBack = (session: string, secrets: number[]) => ask<boolean>("take_back", { session, secrets });
export const letAskAgain = (session: string) => ask<void>("let_ask_again", { session });
export const dismiss = (session: string) => ask<void>("dismiss", { session });
export const uses = (count: number) => ask<Kept>("uses", { count });
