// What is given to a session. A file of the tree: which can be, what will happen, and what the
// window writes in a terminal. An excerpt: the words that say that it waits for Enter. The window
// does it; nothing here reaches a session.
import signs from "../../talk/hidden-signs.json" with { type: "json" };
import { holdsKeys, inEnv } from "./holdsKeys.ts";
import type { Session } from "./recipient";
import { clock, W } from "./words.ts";

/** `path` is in the folder of the project, with `/`. */
export interface TreeFile {
  path: string;
  /** PNG, JPEG, GIF or WebP by its name: what Codex and Claude Code take as a picture. */
  picture: boolean;
}

export const fileOf = (path: string): TreeFile => ({ path, picture: /\.(png|jpe?g|gif|webp)$/i.test(path) });

/** The one list of a conversation, which leaves a file with such a name out of its own list. */
const HIDDEN = new RegExp(`[${signs.map(([from, to]) => `\\u{${from}}-\\u{${to}}`).join("")}]`, "u");

/** What a conversation leaves out of its list of files too: `.env` and its kin, what is of Git
 * itself, and a name with a sign that cannot be seen or that turns the others round. */
export function canBeGiven(path: string): boolean {
  const parts = path.toLowerCase().split("/");
  return !inEnv(path) && !parts.includes(".git") && !HIDDEN.test(path);
}

/** The words before the press. */
export function whatHappens({ name, kind }: Session, { picture }: TreeFile): string {
  if (kind === "terminal") return picture ? W.give.pictureInTerminal(name) : W.give.fileInTerminal(name);
  return picture ? W.give.pictureInTalk(name) : W.give.fileInTalk(name);
}

/** Said before the press: it is his to give. */
export const warnsOf = ({ path }: TreeFile) => (holdsKeys(path) ? W.give.keys : null);

/** The words above an excerpt, before the press. True of a terminal and of a conversation: in both
 * the window only puts the text where the reader writes. */
export const excerptWaits = () => W.excerpt.waits;

/** The words after it. */
export const excerptPut = (name: string, time: Date) => W.excerpt.put(name, clock(time));

/** What is pasted in the terminal of a session, without Enter. `folder` is the whole path of the
 * project, where the session was started. A picture goes by its whole path alone, since only so
 * Claude Code takes it as a picture whatever its size; a file goes by its path in the project, for
 * Claude Code with `@`, and with a space that keeps the next word apart. */
export function forTerminal(program: string, { path, picture }: TreeFile, folder: string): string {
  const whole = `${folder.replace(/[\\/]+$/, "")}\\${path.replaceAll("/", "\\")}`;
  const given = picture ? whole : path;
  // Claude Code ends a name without quotes at the last Latin letter or digit, and both programs
  // cut it at a space.
  const plain = /^[\p{L}\p{N}_:./\\-]*[a-z\d]$/iu.test(given);
  // What stands after # it reads as lines, also in quotes, and would look for a shorter name.
  const at = program === "Claude Code" && !picture && !path.includes("#");
  return `${at ? "@" : ""}${plain ? given : `"${given}"`}${picture ? "" : " "}`;
}
