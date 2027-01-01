/** A session that can get an excerpt. The window gives the list; the panel only shows it. */
export interface Recipient {
  /** Stays the same while the session is the same. */
  id: string;
  name: string;
  /** "Claude Code" or "Codex", written so: it is shown, and by it the preview marks what that
   * program may take as its own. Of another name only is said that it is not known what it
   * does; empty when it is not known who gets the text. */
  program: string;
  account: string;
}

/** A session that a file of the tree can be given to. The window gives only those whose project is
 * the folder of this tree, and no plain terminal: in one every line is a command. */
export interface Session extends Recipient {
  /** A conversation that the window draws itself, as the one with Codex, or a program in a
   * terminal. */
  kind: "conversation" | "terminal";
}

/** The one that is offered: who got something last, or else the first. */
export const offered = (all: Recipient[], last: string | null) => (all.find((r) => r.id === last) ?? all[0])?.id;
