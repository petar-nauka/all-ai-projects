// What in a text of a terminal is an address of the web or can be the path of a file. Only the text
// is read here: whether a path is a file is asked on the Rust side (bridge/src/files.rs).

/** An address that may be opened, after a question. */
export type Page = {
  /** The whole address, as a browser reads it: what is shown is what is opened. */
  href: string;
  /** As the program wrote it, when that is not the same. */
  written: string | null;
  /** The computer that it leads to, as it is written. */
  host: string;
  /** The same in the form that the network uses, when that is another. */
  network: string | null;
};

/** A part of a text: from the one sign up to the other. */
type Part = { from: number; to: number };
export type Address = Part & { page: Page };
export type MaybePath = Part & { path: string; line: number | null; column: number | null };

/** A longer one is not marked: it could not be read in a question. */
export const LONGEST = 2048;
/** The most paths that are asked about for one place. */
const MOST = 32;

/** An address that may be opened: only `http` and `https`, with no name and no password in it, and
 * with no sign that is not seen. */
export function pageOf(written: string): Page | null {
  if (written.length > LONGEST || !/^https?:\/\/[^/?#\\]/i.test(written) || /[\s\p{C}]/u.test(written)) return null;
  let url;
  try {
    url = new URL(written);
  } catch {
    return null;
  }
  // "https://bank.example@other.example" leads to the second one.
  const host = /^https?:\/\/([^/?#\\]*)/i.exec(written)![1]!;
  if (host.includes("@") || !url.host || url.href.length > 3 * LONGEST) return null;
  const same = (a: string) => a === url.href || `${a}/` === url.href;
  const network = host.toLowerCase().replace(url.protocol === "https:" ? /:443$/ : /:80$/, "");
  return { href: url.href, written: same(written) ? null : written, host, network: network === url.host ? null : url.host };
}

/** What cannot be in an address: spaces, quotes, the signs that RFC 3986 leaves out, the lines of
 * a table, the brackets and stops of East Asian texts. */
const ADDRESS = /https?:\/\/[^\s<>"„“”«»`\\|{}^\u2500-\u259f\u3001-\u3011\uff08\uff09]+/gi;

/** Every address in a text that may be opened. */
export function addresses(text: string): Address[] {
  const found: Address[] = [];
  for (const { 0: all, index: from } of text.matchAll(ADDRESS)) {
    const before = text.slice(Math.max(0, from - 40), from);
    // Inside a word, or behind the name of another kind: "git+https:", "view-source:https:".
    if (/[\p{L}\p{N}_+]$|[a-z][a-z0-9+.-]*:$/iu.test(before)) continue;
    let end = all.length;
    // In quotes of one stroke it ends with them; a bracket that was not opened in it ends it.
    if (before.endsWith("'") && all.includes("'")) end = all.indexOf("'");
    const open = { ")": 0, "]": 0 };
    for (let i = 0; i < end; i++) {
      if (all[i] === "(") open[")"]++;
      else if (all[i] === "[") open["]"]++;
      else if ((all[i] === ")" || all[i] === "]") && --open[all[i] as ")" | "]"] < 0) end = i;
    }
    // The program itself has cut it: the rest is not known.
    if (all.slice(0, end).endsWith("…")) continue;
    const address = all.slice(0, end).replace(/[.,;:!?'*]+$/, "");
    const page = pageOf(address);
    if (page) found.push({ from, to: from + address.length, page });
  }
  return found;
}

/** What no path on Windows holds, and the lines of a table. */
const NEVER = /[\0-\x1f<>"|?*\u2500-\u259f]/;
const PAIRS = ['""', "''", "``", "„“", "“”", "«»", "()", "[]"].map((pair) => [...pair]);

/** The path in a piece of a text, with the line and the column after it. Up to three ways to read
 * the same piece: a name can hold brackets and "#" itself. */
function read(text: string, from: number, to: number, after = ""): MaybePath[] {
  while (from < to && /[\s([{'`]/.test(text[from]!)) from++;
  while (to > from && /[\s.,;:!?…'`]/.test(text[to - 1]!)) to--;
  const piece = text.slice(from, to);
  // After the letter of the disk a colon is never a part of a path.
  const [, path = "", line, column] = /^((?:[a-z]:(?=[\\/]))?[^:]*)(?::(\d+)(?::(\d+))?)?/i.exec(piece)!;
  const found: MaybePath[] = [];
  const add = (path: string, end: number, line?: string, column?: string) => {
    if (path && !NEVER.test(path) && !/^[\\/]{2}/.test(path))
      found.push({ from, to: end, path, line: line ? +line : null, column: column ? +column : null });
  };
  if (line) add(path, from + path.length + 1 + line.length + (column ? column.length + 1 : 0), line, column);
  else {
    // Python and others say it after the quotes.
    const said = /^(?::(\d+)(?::(\d+))?|, (?:line|ред) (\d+))/.exec(after);
    add(path, from + path.length, said?.[1] ?? said?.[3], said?.[2]);
    const other = /^(.+?)(?:\((\d+)(?:,(\d+))?\)|#L(\d+)(?:C(\d+))?(?:-L?\d+(?:C\d+)?)?)$/.exec(path);
    if (other) add(other[1]!, from + path.length, other[2] ?? other[4], other[3] ?? other[5]);
  }
  return found;
}

/** What at this place of a text can be a path, the longest first. */
export function pathsAt(text: string, at: number): MaybePath[] {
  const found: MaybePath[] = [];
  // In quotes or in brackets a path can hold spaces.
  for (const [open, close] of PAIRS as [string, string][]) {
    const from = text.lastIndexOf(open, open === close ? at - 1 : at);
    const to = text.indexOf(close, at);
    if (from >= 0 && to > from && at > from && at < to) found.push(...read(text, from + 1, to, text.slice(to + 1, to + 40)));
  }
  // The words around: each word can be a part of a name with spaces.
  const words = [...text.matchAll(/[^\s"„“”«»`<>|*?\u2500-\u259f]+/g)].map((w) => ({ from: w.index, to: w.index + w[0].length }));
  const mine = words.findIndex((w) => at < w.to);
  const here = words[mine];
  const beside = (i: number) => {
    const [one, next] = [words[i], words[i + 1]];
    return !!one && !!next && text.slice(one.to, next.from) === " ";
  };
  if (here) {
    let [first, last] = [mine, mine];
    while (mine - first < 3 && beside(first - 1)) first--;
    while (last - mine < 3 && beside(last)) last++;
    const ends = words.slice(mine, last + 1);
    for (const start of words.slice(first, mine + 1)) for (const end of ends) found.push(...read(text, start.from, end.to));
    // From the root of a disk it begins there, however many words are before.
    const root = [...text.slice(0, here.to).matchAll(/(?<![\p{L}\p{N}\\/:.])[a-z]:[\\/]/giu)].at(-1);
    if (root) for (const end of ends) found.push(...read(text, root.index, end.to));
    // A part of a word: "--file=src/a.ts", "Read(src/a.ts)".
    const cuts = /[()[\]{}=,;]/;
    let { from, to } = here;
    for (let i = at; i >= from; i--) if (cuts.test(text[i]!)) from = i + 1;
    for (let i = at; i < to; i++) if (cuts.test(text[i]!)) to = i;
    if (from <= at && at < to) found.push(...read(text, from, to));
  }
  const seen = new Set<string>();
  return found
    .filter(({ from, to, path }) => {
      const key = `${from} ${to} ${path}`;
      // An address of any kind is no path, and no path is taken out of one.
      const whole = text.slice(text.slice(0, from).search(/\S*$/), to);
      return at >= from && at < to && !seen.has(key) && seen.add(key) && !whole.includes("://") && !/\p{Cf}/u.test(path);
    })
    .sort((a, b) => b.to - b.from - (a.to - a.from))
    .slice(0, MOST);
}
