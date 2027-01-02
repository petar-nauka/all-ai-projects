// The keys of the program: how a key is told, which command has it, what is refused, and the small
// value with what the user changed. No page and no file: `keysOf` is made again after each change.
//
// A key is written as `Ctrl+Shift+KeyN`: what is held, in this order, and the place on the keyboard
// (`KeyboardEvent.code`). Never the letter: with a Bulgarian layout the same key writes another one.
import { R, under } from "./words.ts";

/** Everywhere, also over a terminal; not while a terminal is in front; or only while the keyboard is
 * in one panel, told by its name. `words` says to the user where that is: „в дървото“. */
export type Where = "everywhere" | "outside-terminal" | { panel: string; words: string };

export interface Command {
  /** Never changes: what the user changed is kept under it. */
  id: string;
  words: string;
  group: string;
  /** The key from the start, or none. */
  first: string | null;
  where: Where;
}

/** Only what differs from the start: the key of a command, or `null` for none. */
export type Changes = Record<string, string | null>;
/** Where the keyboard is. `panel`: the one that asks, for the commands that are only its own. */
export type Place = { terminal: boolean; panel?: string };
export type Press = Pick<KeyboardEvent, "code" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey" | "repeat" | "getModifierState">;

// ---------------------------------------------------------------- a key and its words

const HELD = ["Ctrl", "Shift", "Alt", "Win"];
/** The keys with signs, by what they write in the English layout without Shift. */
const SIGNS: Record<string, string> = {
  Backquote: "`", Minus: "-", Equal: "=", BracketLeft: "[", BracketRight: "]", Backslash: "\\", Semicolon: ";",
  Quote: "'", Comma: ",", Period: ".", Slash: "/", IntlBackslash: "\\",
};
/** Every key that a command may have. Letters, digits and F1 to F24 are added below. */
const NAMES: Record<string, string> = {
  ...SIGNS,
  ArrowLeft: "←", ArrowUp: "↑", ArrowRight: "→", ArrowDown: "↓",
  PageUp: "PgUp", PageDown: "PgDn", Home: "Home", End: "End", Insert: "Insert", Delete: "Delete",
  Tab: "Tab", Enter: "Enter", Space: "Space", Backspace: "Backspace", Escape: "Esc",
  ContextMenu: "", PrintScreen: "PrtScn", Pause: "Pause",
  NumpadAdd: "Num +", NumpadSubtract: "Num -", NumpadMultiply: "Num *", NumpadDivide: "Num /",
  NumpadDecimal: "Num .", NumpadEnter: "Num Enter",
};
for (const letter of "ABCDEFGHIJKLMNOPQRSTUVWXYZ") NAMES[`Key${letter}`] = letter;
for (const digit of "0123456789") {
  NAMES[`Digit${digit}`] = digit;
  NAMES[`Numpad${digit}`] = `Num ${digit}`;
}
for (let i = 1; i <= 24; i++) NAMES[`F${i}`] = `F${i}`;

/** Two are told in words, which follow the language. */
const IN_WORDS: Record<string, () => string> = { IntlBackslash: () => R.leftOfShift, ContextMenu: () => R.menuKey };

/** The name of a place. By its own names only: „constructor“ is none. */
const nameOf = (code: string) => (Object.hasOwn(IN_WORDS, code) ? IN_WORDS[code]!() : Object.hasOwn(NAMES, code) ? NAMES[code] : undefined);
/** A key that is only held, or a lock: more is to come. */
export const isHeld = (code: string) => /^(Control|Shift|Alt|Meta)(Left|Right)$|Lock$/.test(code);
/** The right Alt of a layout that writes signs with it. Windows tells of it as Ctrl and Alt too. */
export const writesSign = (e: Press) => e.getModifierState("AltGraph");

/** What is held now, for the words while the user still presses: „Ctrl+Shift+“. */
export const heldWords = (e: Press) => HELD.filter((_, i) => [e.ctrlKey, e.shiftKey, e.altKey, e.metaKey][i]).map((h) => `${h}+`).join("");

/** The key that was pressed; nothing for one that is only held, that writes a sign with the right
 * Alt, or that has no name here. */
export function keyOf(e: Press): string | undefined {
  if (nameOf(e.code) === undefined || writesSign(e)) return;
  return heldWords(e) + e.code;
}

/** The place and what is held, or nothing when this is no key as they are written here. */
function parts(key: unknown) {
  if (typeof key !== "string") return;
  const held = key.split("+");
  const code = held.pop()!;
  if (nameOf(code) === undefined || held.join() !== HELD.filter((h) => held.includes(h)).join()) return;
  return { code, ctrl: held.includes("Ctrl"), shift: held.includes("Shift"), alt: held.includes("Alt"), win: held.includes("Win") };
}

/** A key as the user reads it: „Ctrl+Shift+N“. */
export function words(key: string) {
  const held = key.split("+");
  const code = held.pop()!;
  return [...held, nameOf(code) ?? code].join("+");
}

/** The same key to whoever presses it, until a command has it for itself: those of the number pad, and
 * „+“, which is written with Shift. With Num Lock off the 0 there is Insert, and Ctrl with it copies. */
function sameAs(key: string, e: Press) {
  if (key === "Ctrl+Shift+Equal") return "Ctrl+Equal";
  if (key.endsWith("Numpad0") && !e.getModifierState("NumLock")) return key;
  return key.replace("NumpadEnter", "Enter").replace("NumpadAdd", "Equal").replace("NumpadSubtract", "Minus").replace("Numpad0", "Digit0");
}

// ---------------------------------------------------------------- what is refused

const isLetter = (code: string) => code.startsWith("Key");
const isDigit = (code: string) => code.startsWith("Digit");
const writes = (code: string) => isLetter(code) || isDigit(code) || Object.hasOwn(SIGNS, code);
const isF = (code: string) => /^F\d+$/.test(code);

const MOVES = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "Backspace", "Delete"];
/** Ctrl with these gives a program in a terminal one of the control characters. */
const CONTROL_SIGNS = ["BracketLeft", "BracketRight", "Backslash", "Space"];

/** Why this key cannot be given to a command that works there, or nothing. The whole list, with
 * where each reason was read, is in the README. */
export function refusal(key: string, where: Where): string | undefined {
  const k = parts(key);
  const shown = words(key);
  if (!k) return R.unknown;
  const { code } = k;

  if (k.win) return R.win(shown);
  if (code === "PrintScreen") return R.printScreen(shown);
  const kept = under(R.kept, key);
  if (kept) return R.does(shown, kept);
  if (!k.ctrl && !k.alt && !isF(code)) return R.alone(shown);
  // Used in every field for writing.
  const writing = under(R.inFields, key);
  if (writing) return R.writing(shown, writing);
  if (k.ctrl && !k.alt && MOVES.includes(code)) return R.moves(shown);
  if (k.alt && !k.ctrl && /^Numpad\d$/.test(code)) return R.altNumber(shown);

  const why = where === "everywhere" && inTerminal(key, k);
  if (why) return why(shown);
  // The editor of files has no button for these. The rest of its keys are for the user to give.
  const editor = typeof where === "string" && under(R.inEditor, key);
  if (editor) return R.editor(shown, editor);
}

function inTerminal(key: string, { code, ctrl, shift, alt }: NonNullable<ReturnType<typeof parts>>): ((shown: string) => string) | undefined {
  if (key === "Ctrl+Shift+KeyC") return R.terminal.copies;
  if (key === "Ctrl+Shift+KeyV") return R.terminal.pastes;
  if (ctrl && alt && writes(code)) return R.terminal.signs;
  if (alt && !ctrl) return R.terminal.alt;
  if (ctrl && !shift && !alt && (isLetter(code) || CONTROL_SIGNS.includes(code))) return R.terminal.control;
}

// ---------------------------------------------------------------- the page that waits for a key

let waits = false;
let down = "";
/** While the page waits for the new key of a command, a press is that key and no command. */
export const listen = (on: boolean) => void (waits = on);
/** The key that the page has just taken may still be down: its repeats are no command either. */
export const hush = (code: string) => void (down = code);

// ---------------------------------------------------------------- the list with its keys

/** Whether two commands can be reached at once. The keyboard is in one place at a time: two that
 * work each only in its own panel never meet when the panels are not the same. */
const meet = (a: Where, b: Where) => typeof a === "string" || typeof b === "string" || a.panel === b.panel;

/** Why a command has not the key that it should have: another has it, or it is refused by now. */
export type Missing = { key: string; has?: string[]; why?: string };

export class Keys {
  readonly #changes: Changes;
  readonly #now = new Map<string, string | null>();
  readonly #missing = new Map<string, Missing>();
  readonly #byKey = new Map<string, Command[]>();
  readonly commands: readonly Command[];

  constructor(commands: readonly Command[], kept: unknown) {
    this.commands = commands;
    // What is not a key any more is as if it was never kept. A command that is gone stays in it.
    const given = kept && typeof kept === "object" && !Array.isArray(kept) ? Object.entries(kept) : [];
    this.#changes = Object.fromEntries(given.filter(([, key]) => key === null || parts(key)));

    // First what the user chose, then the keys from the start that are still free.
    const rest: Command[] = [];
    for (const c of commands) {
      const key = Object.hasOwn(this.#changes, c.id) ? this.#changes[c.id] : undefined;
      const why = key && key !== c.first ? refusal(key, c.where) : undefined;
      // Asked anew by whoever shows it: it follows the language.
      if (why) this.#missing.set(c.id, { key: key!, get why() { return refusal(key!, c.where); } });
      if (key === undefined || why) rest.push(c);
      else this.#set(c, key);
    }
    for (const c of rest) this.#set(c, c.first);
  }

  #set(c: Command, key: string | null) {
    const has = key ? this.#holders(key, c) : [];
    if (key && has.length) this.#missing.set(c.id, { key, has });
    this.#now.set(c.id, has.length ? null : key);
    if (key && !has.length) this.#byKey.set(key, [...(this.#byKey.get(key) ?? []), c]);
  }

  /** The other commands that have this key where `c` works. */
  #holders = (key: string, c: Command) => (this.#byKey.get(key) ?? []).filter((o) => o.id !== c.id && meet(o.where, c.where)).map((o) => o.id);

  /** The command with this name. A name that is not in the list is a fault of the caller. */
  command(id: string): Command {
    const found = this.commands.find((c) => c.id === id);
    if (!found) throw new Error(`no command „${id}“ in the list`);
    return found;
  }

  /** The command that a press means, there where the keyboard is. */
  find(e: Press, place: Place): string | undefined {
    if (!e.repeat) down = "";
    if (waits || (down && e.code === down)) return;
    const key = keyOf(e);
    const all = key && (this.#byKey.get(key) ?? this.#byKey.get(sameAs(key, e)));
    if (!all) return;
    return all.find(({ where }) => where === "everywhere" || (!place.terminal && (where === "outside-terminal" || where.panel === place.panel)))?.id;
  }

  key = (id: string): string | null => this.#now.get(this.command(id).id) ?? null;
  missing = (id: string): Missing | undefined => this.#missing.get(id);
  /** Whether its key is not the one from the start. */
  changed = (id: string) => this.key(id) !== this.command(id).first;
  /** How many keys „Върни всички първоначални“ would change. */
  get differs() {
    const first = new Keys(this.commands, {});
    return this.commands.filter((c) => this.key(c.id) !== first.key(c.id)).length;
  }

  /** What stands in the way of giving this key: words that refuse it, or the commands that have it. */
  try(id: string, key: string): { refused?: string; taken?: string[] } {
    const c = this.command(id);
    const refused = key === c.first ? undefined : refusal(key, c.where);
    if (refused) return { refused };
    const taken = this.#holders(key, c);
    return taken.length ? { taken } : {};
  }

  /** The value to keep after this command gets this key, or none; who had it is left without one. */
  give(id: string, key: string | null): Changes {
    const next = { ...this.#changes };
    const put = (c: Command, now: string | null) => {
      if (now === c.first) delete next[c.id];
      else next[c.id] = now;
    };
    // A kept key that was not used does not wake up when another change makes it free.
    for (const c of this.commands) if (Object.hasOwn(next, c.id)) put(c, this.key(c.id));
    const c = this.command(id);
    if (key) for (const other of this.#holders(key, c)) put(this.command(other), null);
    put(c, key);
    return next;
  }

  /** The key of a command as text, or nothing at all. */
  shown = (id: string) => {
    const key = this.key(id);
    return key ? words(key) : "";
  };
  /** For a title: „Нова сесия (Ctrl+Shift+N)“, and the words alone when it has no key. */
  title(id: string, said = this.command(id).words) {
    const key = this.shown(id);
    return key ? `${said} (${key})` : said;
  }
  /** For `aria-keyshortcuts`, which wants „Control“ and the names of the browser for the rest. */
  aria(id: string): string | undefined {
    const key = this.key(id);
    if (!key) return;
    const held = key.split("+");
    const code = held.pop()!;
    const last = writes(code) ? nameOf(code)! : code.replace(/^Numpad(?=\d)/, "");
    return [...held.map((h) => ({ Ctrl: "Control", Win: "Meta" })[h] ?? h), last].join("+");
  }

  /** The commands that all these words tell of, each by a part of its name, of its group or of its
   * key; and, when a key is given, only those that have it. */
  search(text: string, key?: string): Command[] {
    const asked = text.toLowerCase().split(/[\s+]+/).filter(Boolean);
    return this.commands.filter((c) => {
      const now = this.key(c.id);
      if (key && now !== key) return false;
      const said = `${c.words} ${c.group}`.toLowerCase();
      const keys = now ? words(now).toLowerCase().split(/[+ ]/) : [];
      return asked.every((a) => said.includes(a) || keys.some((k) => k.startsWith(a)));
    });
  }
}

/** `kept`: the value that the caller kept, as it was read. A broken one gives the first keys. */
export const keysOf = (commands: readonly Command[], kept: unknown) => new Keys(commands, kept);

/** What is wrong in a list of commands, for a test of whoever writes it. */
export function faultsOfList(commands: readonly Command[]): string[] {
  return commands.flatMap((c, i) => {
    const before = commands.slice(0, i);
    const faults: string[] = [];
    if (before.some((o) => o.id === c.id)) faults.push(`${c.id}: the name is there twice`);
    if (c.first !== null && !parts(c.first)) faults.push(`${c.id}: ${c.first} is not a key`);
    for (const o of before) if (c.first && o.first === c.first && meet(o.where, c.where)) faults.push(`${c.id}: has ${c.first}, and so has ${o.id}`);
    return faults;
  });
}
