// The names of files in the line for writing. Each is one piece: it is chosen from the list and
// is deleted whole. Here are only texts and places; the line itself is in Write.svelte.

/** `at` is where `@` stands; after it comes `name`. */
export type Name = { at: number; name: string; path: string; whole: string };

export const endOf = (one: Name) => one.at + 1 + one.name.length;

const common = (a: string, b: string, most: number) => {
  let n = 0;
  while (n < most && a[n] === b[n]) n++;
  return n;
};

/** The text was changed from `old` to `now`, and the caret stands at `caret`. `from` is where the
 * change begins, if that is known. Gives the names that are still whole, and the parts of the
 * others that were left in `now` and go too, the last one first. */
export function after(old: string, now: string, caret: number, names: Name[], from = Infinity) {
  const shorter = Math.min(old.length, now.length);
  // What stands behind the caret was not changed; after an undo the caret can be elsewhere.
  let same = now.length - caret;
  if (same > shorter || !old.endsWith(now.slice(caret))) {
    same = 0;
    while (same < shorter && old[old.length - 1 - same] === now[now.length - 1 - same]) same++;
  }
  const begin = Math.min(common(old, now, shorter - same), from);
  const end = old.length - same;
  const more = now.length - old.length;
  const kept: Name[] = [];
  const rests: [number, number][] = [];
  for (const one of names) {
    if (endOf(one) <= begin) kept.push(one);
    else if (one.at >= end) kept.push({ ...one, at: one.at + more });
    // Something was written inside it, so it is a text like any other.
    else if (begin === end) continue;
    else {
      if (endOf(one) > end) rests.unshift([end + more, endOf(one) + more]);
      if (one.at < begin) rests.push([one.at, begin]);
    }
  }
  return { names: kept, rests: rests.sort((a, b) => b[0] - a[0]) };
}

const LETTER = /[\p{L}\p{N}_]/u;

/** Finds names that were chosen before in a text that came back by an undo. */
export function again(text: string, names: Name[], known: Name[]) {
  const all = [...names];
  const longest = [...known].sort((a, b) => b.name.length - a.name.length);
  for (let at = text.indexOf("@"); at >= 0; at = text.indexOf("@", at + 1)) {
    if (all.some((one) => one.at <= at && at < endOf(one)) || LETTER.test(text[at - 1] ?? "")) continue;
    const found = longest.find((one) => text.startsWith(one.name, at + 1));
    if (found) all.push({ ...found, at });
  }
  return all.sort((a, b) => a.at - b.at);
}

/** The text with this file named in it at `at`, as a choice from the list names it, and where the
 * caret stands then. Nothing that was typed goes. */
export function withName(text: string, names: Name[], at: number, file: Omit<Name, "at">) {
  const before = !at || /[\s([{„“"'«]/.test(text[at - 1]!) ? "" : " ";
  const after = /^\s/.test(text.slice(at)) ? "" : " ";
  // Two files of one name are told apart by their folders.
  const twice = names.some((one) => one.name === file.name && one.whole !== file.whole);
  const one: Name = { ...file, name: twice ? file.path : file.name, at: at + before.length };
  const put = `${before}@${one.name}${after}`;
  const moved = names.map((n) => (n.at < at ? n : { ...n, at: n.at + put.length }));
  return {
    text: text.slice(0, at) + put + text.slice(at),
    names: [...moved, one].sort((a, b) => a.at - b.at),
    caret: at + put.length,
    one,
  };
}

/** Where the caret goes when it would stand inside a name. `was` is where it stood before. */
export function outside(at: number, was: number, names: Name[]) {
  const one = names.find((n) => n.at < at && at < endOf(n));
  if (!one) return at;
  if (was <= one.at) return endOf(one);
  if (was >= endOf(one)) return one.at;
  return at - one.at < endOf(one) - at ? one.at : endOf(one);
}

/** The files that a text names with `@`, each once: those that were chosen, and what was only typed so. The
 * programs take a typed one for a file too. */
export function named(text: string, chosen: Name[]): string[] {
  const all = chosen.map((one) => one.path);
  for (const found of text.matchAll(/(?<![\p{L}\p{N}_])@(?:"([^"\n]+)"|([^\s@"]+))/gu)) {
    if (chosen.some((one) => one.at <= found.index && found.index < endOf(one))) continue;
    // The end of a sentence is not of the name.
    const path = found[1] ?? found[2]!.replace(/[.,;:!?)\]}”“»']+$/, "");
    if (path) all.push(path);
  }
  return [...new Set(all)];
}

/** The letters after a `/`, while nothing else stands in the line. */
export const slashed = (text: string) => /^\/(\S*)$/.exec(text)?.[1] ?? null;

/** The letters after `@` before the caret, while a file is being looked for. */
export function sought(text: string, caret: number, names: Name[]): { at: number; letters: string } | null {
  const found = /(?:^|[^\p{L}\p{N}_])@([^\s@]*)$/u.exec(text.slice(0, caret));
  if (!found) return null;
  const at = caret - found[1]!.length - 1;
  return names.some((one) => one.at <= at && at < endOf(one)) ? null : { at, letters: found[1]! };
}
