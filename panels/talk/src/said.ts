// The search in what was said, over the conversations that are kept on the disk: its types, as the
// Rust side gives them (`core/src/search.rs`), and which letters of a text on the page are marked.
import type { Entry, Kind } from "./view";

/** One message in which all the words are. */
export type SaidPlace = {
  /** The place whose conversation it is. */
  place: string;
  /** The number of the conversation, in the words of the program. */
  id: string;
  /** When the conversation was kept, in milliseconds since 1970. A message has no time of its own. */
  at: number;
  /** The first words of the person in it. Can be empty. */
  words: string;
  /** Where the message stands in `SaidCopy.entries`. */
  entry: number;
  /** The person wrote it, and not the program. */
  person: boolean;
  /** The passage in pieces; those with `true` are the words that were found. */
  parts: [string, boolean][];
  before: boolean;
  after: boolean;
};
export type SaidPart = {
  places: SaidPlace[];
  /** The places whose files cannot be read. */
  unread: string[];
  /** So many conversations were looked in until now. */
  searched: number;
  /** `full`: there are more places than are given. null: more comes. */
  end: "all" | "full" | null;
};
/** A kept conversation, to be read. */
export type SaidCopy<Own extends Kind = never> = { id: string; at: number; cut: boolean; entries: (Entry | Own)[] };

/** What the page asks of the bridge. A refusal is words for the person. */
export type Finder<Own extends Kind = never> = {
  /** Begins a search and gives its number. It calls off the one before it. */
  findSaid(place: string, words: string): Promise<number>;
  /** Waits for the next part; null when the search was called off. */
  moreSaid(place: string, number: number): Promise<SaidPart | null>;
  saidOver(place: string): Promise<void>;
  /** The conversation that is kept for the place `of`. Nothing starts by it. */
  readSaid(place: string, of: string): Promise<SaidCopy<Own>>;
};

/** From where to where, in units of UTF-16. */
export type Span = [from: number, to: number];

/** Of each word so many places are marked, as many as the Rust side looks at. */
const TRIES = 2_000;

export const wordsOf = (typed: string) => [...new Set(typed.split(/\s+/).filter(Boolean).map((one) => one.toLowerCase()))];

/** Every place of these words, in the order of the text. Those that touch are one. */
export function foundIn(text: string, words: string[]): Span[] {
  let low = text.toLowerCase();
  /** Where each small letter comes from, when one of them became two. */
  let from: number[] | null = null;
  if (low.length !== text.length) {
    from = [];
    low = "";
    let at = 0;
    for (const letter of text) {
      const small = letter.toLowerCase();
      for (let n = 0; n < small.length; n++) from.push(at);
      low += small;
      at += letter.length;
    }
    from.push(at);
  }
  const all: Span[] = [];
  for (const word of words)
    for (let at = low.indexOf(word), n = 0; at >= 0 && n < TRIES; at = low.indexOf(word, at + word.length), n++) all.push([at, at + word.length]);
  all.sort((a, b) => a[0] - b[0]);
  const joined: Span[] = [];
  for (let [a, b] of all) {
    if (from) {
      const last = from[b - 1]!;
      while (from[b] === last) b++;
      [a, b] = [from[a]!, from[b]!];
    }
    const before = joined.at(-1);
    if (before && a <= before[1]) before[1] = Math.max(before[1], b);
    else joined.push([a, b]);
  }
  return joined;
}

/** Only what one reads aloud: the signs of Markdown are in a passage, and not on the page. */
const read = (text: string) => text.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "");
function alike(a: string, b: string) {
  let n = 0;
  while (n < a.length && n < b.length && a[n] === b[n]) n++;
  return n;
}
const turned = (text: string) => [...text].reverse().join("");

/** Which of the places found in this text are those of the passage: from the first to the one after
 * the last. The same word can stand in it many times, so what is round it decides. */
export function here(text: string, spans: Span[], parts: SaidPlace["parts"]): Span | null {
  const first = parts.findIndex(([, marked]) => marked);
  if (first < 0 || !spans.length) return null;
  const before = turned(read(parts.slice(0, first).map(([text]) => text).join("")));
  const passage = parts.slice(first).map(([text]) => text).join("");
  const after = read(passage);
  let [best, most] = [0, -1];
  for (const [n, [from]] of spans.entries()) {
    const round = alike(after, read(text.slice(from, from + 2 * passage.length))) + alike(before, turned(read(text.slice(Math.max(0, from - 200), from))));
    if (round > most) [best, most] = [n, round];
  }
  const end = spans[best]![0] + passage.length;
  const many = parts.filter(([, marked]) => marked).length;
  const last = spans.findIndex(([from], n) => n > best && (n >= best + many || from >= end));
  return [best, last < 0 ? spans.length : last];
}

/** So many letters are drawn on each side of a place. */
const AROUND = 20_000;
const sizeOf = (one: unknown) => JSON.stringify(one).length;
/** So much of a conversation before this end, or after it. */
export function upTo(entries: unknown[], end: number) {
  for (let letters = 0; end > 0 && letters < AROUND; ) letters += sizeOf(entries[--end]);
  return end;
}
export function onFrom(entries: unknown[], from: number) {
  for (let letters = 0; from < entries.length && letters < AROUND; ) letters += sizeOf(entries[from++]);
  return from;
}
/** What is drawn round this entry at first. */
export const reach = (entries: unknown[], at: number): Span => [upTo(entries, at), onFrom(entries, Math.min(at + 1, entries.length))];
