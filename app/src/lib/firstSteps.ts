// What „Първи стъпки“ knows of this computer: desk-core/src/programs.rs. No program is started for it.
import { invoke } from "@tauri-apps/api/core";
import type { Client, Way } from "./desk";

/** OpenCode is not among the first steps: it wants a key and is paid from the first message. */
export type Tool = Exclude<Client, "opencode"> | "git";

/** Where a program is; `at` is null when it is not here. `problem`: it is, and cannot be started. */
export interface Here {
  what: Tool;
  at: string | null;
  /** It is not in the PATH with which this program was started. */
  later: boolean;
  problem: string | null;
}

export const programsHere = () => invoke<Here[]>("programs_here");

/** The official pages. Each is only opened, in the browser and by a press. */
export const TOOLS: { id: Tool; name: string; page: string }[] = [
  { id: "claude-code", name: "Claude Code", page: "https://code.claude.com/docs/en/setup" },
  { id: "codex", name: "Codex", page: "https://learn.chatgpt.com/docs/codex/cli" },
  { id: "git", name: "Git", page: "https://git-scm.com/install/windows" },
];

export const isHere = (here: Here[] | null, what: Tool) => !!here?.some((one) => one.what === what && one.at !== null && !one.problem);
/** Those with which a session can be made, in the order of the page. */
export const clientsHere = (here: Here[] | null) =>
  TOOLS.flatMap(({ id }) => (id !== "git" && isHere(here, id) ? [id] : []));

/** An older Codex is refused in a conversation: `CHECKED_VERSIONS` in crates/desk-codex/src/server.rs. Of a newer
 * one the conversation itself finds out whether its messages are known, and then asks. */
export const canTalk = (version: string | null) => {
  const [a = NaN, b = NaN] = (version ?? "").split(".").map(Number);
  return a > 0 || (a === 0 && b >= 180);
};

/** How a new session begins: as the last one that he chose for this program. Until he has chosen, Codex in the
 * way in which a request is read whole and marked on the tab, and Claude Code in a terminal. With a Codex that
 * is too old for a conversation, in a terminal. While its version is not known it is as with the checked
 * one: the conversation says by itself what is wrong. OpenCode has no terminal here. */
export function wayOfNew(client: Client, version: string | null, chosen?: Way): Way {
  if (client === "opencode") return "conversation";
  if (client === "codex" && version !== null && !canTalk(version)) return "terminal";
  return chosen ?? (client === "codex" ? "conversation" : "terminal");
}
