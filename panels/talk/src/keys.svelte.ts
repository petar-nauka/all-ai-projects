// The keys of a conversation. A window in which they can be changed gives its own; a conversation
// that stands alone has the first ones.
export interface TalkKeys {
  /** The command that this press means while the keyboard is in a conversation: one of its own, or
   * another one of the window. */
  find: (e: KeyboardEvent) => string | undefined;
  /** „Ctrl+Enter“, or nothing at all for a command without a key. */
  shown: (id: string) => string;
  /** The same for `aria-keyshortcuts`. */
  aria: (id: string) => string | undefined;
}

/** By the place on the keyboard: the letters can be Bulgarian. */
const FIRST: Record<string, string> = {
  "talk.queue": "Ctrl+Enter",
  "talk.quote": "Ctrl+Shift+KeyQ",
};
const keyOf = (e: KeyboardEvent) =>
  (e.ctrlKey ? "Ctrl+" : "") + (e.shiftKey ? "Shift+" : "") + (e.altKey ? "Alt+" : "") + (e.metaKey ? "Win+" : "") + e.code.replace("NumpadEnter", "Enter");
const shown = (id: string) => (FIRST[id] ?? "").replace("Key", "");
const alone: TalkKeys = {
  find: (e) => Object.keys(FIRST).find((id) => FIRST[id] === keyOf(e)),
  shown,
  aria: (id) => shown(id).replace("Ctrl", "Control") || undefined,
};

class Now {
  #keys = $state.raw(alone);
  use = (keys: TalkKeys) => void (this.#keys = keys);
  /** The first keys of what only one program has: its panel names them, once, before it is drawn. */
  also = (keys: Record<string, string>) => void Object.assign(FIRST, keys);
  find = (e: KeyboardEvent) => this.#keys.find(e);
  aria = (id: string) => this.#keys.aria(id);
  /** For the end of what a button says of itself: „ (Ctrl+Enter)“, or nothing. */
  told = (id: string) => (this.#keys.shown(id) ? ` (${this.#keys.shown(id)})` : "");
}

export const talkKeys = new Now();
