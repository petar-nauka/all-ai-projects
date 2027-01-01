// What the list shows, worked out from what the window gives. No page and no memory here.
import { inOrder } from "../../../words/both.ts";
import { W } from "./words.ts";

/** One project, as the window knows it. The panel changes none of this. */
export interface Project {
  /** What tells it from the others. */
  id: number;
  name: string;
  folder: string;
  /** The name of its group. */
  group: string | null;
  /** Its place among the favourites, the smallest first; `null` when it is none. */
  favourite: number | null;
  /** When it was last in front, in milliseconds; `null` when never. */
  lastFront: number | null;
  /** Whether it has a tab in the window. */
  open: boolean;
  /** Whether it is the one in front. At most one is. */
  front: boolean;
  /** Its colour, from 1 to 10, and the letter of its chip: only a look that has them shows them. */
  colour?: number;
  letter?: string;
  /** How many sessions it has. The same: only where the look shows it, and none is not said. */
  sessions?: number;
}

export interface Part {
  id: string;
  title: string;
  /** The name of the group that it is, and that folds. */
  group: string | null;
  folded: boolean;
  projects: Project[];
}

/** One row on the page: a project, or the name of a group. */
export interface Row {
  key: string;
  part: Part;
  project: Project | null;
}

/** How many stand in „Последни“. */
export const RECENT = 5;

const compare = (a: string, b: string) => inOrder().compare(a, b);
const byName = (a: Project, b: Project) => compare(a.name, b.name) || compare(a.folder, b.folder);
const part = (id: string, title: string, projects: Project[]): Part => ({ id, title, group: null, folded: false, projects });

/** The names of the groups, in the order in which they stand. */
export const groupsOf = (projects: readonly Project[]) =>
  [...new Set(projects.map((p) => p.group).filter((group) => group !== null))].sort(compare);

/** The group of this name that is there already, whatever its capitals and the spaces around it. */
export const sameGroup = (groups: readonly string[], name: string) =>
  groups.find((group) => group.trim().toLocaleLowerCase("bg") === name.trim().toLocaleLowerCase("bg"));

/** The parts from the top. While something is typed in the field there is one, and no project
 * stands twice in it. A part with nothing in it is left out. */
export function partsOf(projects: readonly Project[], folded: readonly string[], text = ""): Part[] {
  if (text.trim()) return [part("found", W.found, found(projects, text))].filter((p) => p.projects.length);
  const favourites = projects.filter((p) => p.favourite !== null).sort((a, b) => a.favourite! - b.favourite!);
  const recent = projects.filter((p) => p.favourite === null && p.lastFront !== null);
  recent.sort((a, b) => b.lastFront! - a.lastFront!);
  const groups = groupsOf(projects).map((group) => ({
    ...part(`group:${group}`, group, projects.filter((p) => p.group === group).sort(byName)),
    group,
    folded: folded.includes(group),
  }));
  const rest = projects.filter((p) => p.group === null).sort(byName);
  return [
    part("favourites", W.favourites, favourites),
    part("recent", W.recent, recent.slice(0, RECENT)),
    ...groups,
    part("rest", groups.length ? W.noGroup : W.pane, rest),
  ].filter((p) => p.projects.length);
}

export const rowsOf = (parts: readonly Part[]): Row[] =>
  parts.flatMap((one) => [
    ...(one.group === null ? [] : [{ key: one.id, part: one, project: null }]),
    ...(one.folded ? [] : one.projects.map((project) => ({ key: `${one.id}/${project.id}`, part: one, project }))),
  ]);

/** Where the keyboard goes when the row that had it is gone: to the name of its group if that was
 * folded, to the same project where it still stands, or to the row that took its place. */
export function landing(before: readonly Row[], now: readonly Row[], key: string): string | null {
  const at = before.findIndex((row) => row.key === key);
  const was = before[at];
  if (!was) return null;
  const its = now.find((row) => row.key === was.part.id && row.part.folded) ?? now.find((row) => row.project && row.project.id === was.project?.id);
  return (its ?? now[Math.min(at, now.length - 1)])?.key ?? null;
}

/** Small letters without marks; „й“ stays a letter of its own. */
const plain = (text: string) =>
  text.normalize("NFD").replace(/(?<!и)\u0306|[\u0300-\u0305\u0307-\u036f]/gi, "").normalize("NFC").toLocaleLowerCase("bg");

const LATIN: Record<string, string> = Object.fromEntries(
  "а a б b в v г g д d е e ж zh з z и i й y к k л l м m н n о o п p р r с s т t у u ф f х h ц ts ч ch ш sh щ sht ъ a ь y ю yu я ya".split(" ").flatMap((letter, i, all) => (i % 2 ? [] : [[letter, all[i + 1]!]])),
);
/** The same word in Latin letters, so that „magazin“ finds „Магазин“ and „мап“ finds „Map“. */
const latin = (text: string) => text.replace(/[а-я]/g, (letter) => LATIN[letter] ?? letter);

/** How well a name answers: at its beginning, at the beginning of a word, inside. */
const place = (name: string, word: string) => (name.startsWith(word) ? 0 : name.split(/[^\p{L}\p{N}]+/u).some((one) => one.startsWith(word)) ? 1 : name.includes(word) ? 2 : null);

/** The projects whose name has every word of the text, the best answer first. */
export function found(projects: readonly Project[], text: string): Project[] {
  const words = plain(text).split(/\s+/).filter(Boolean);
  const answers = projects.flatMap((project) => {
    const name = plain(project.name);
    let rank = 0;
    for (const word of words) {
      const as = place(name, word);
      const alike = as ?? place(latin(name), latin(word));
      if (alike === null) return [];
      rank = Math.max(rank, as === null ? alike + 3 : as);
    }
    return [{ project, rank }];
  });
  return answers.sort((a, b) => a.rank - b.rank || byName(a.project, b.project)).map((one) => one.project);
}
