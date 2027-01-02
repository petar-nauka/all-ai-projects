// The menu of a project: one list for its tab, its row in the list at the left and its row in „Общ преглед“, so
// that the same act has the same words and the same place in all three. What a place cannot do is left out.
import type { Item } from "./Menu.svelte";
import { W } from "./words.ts";

/** What stands in the menu, by its `data-menu`. */
export type Act =
  | "settings" | "helpers" | "ideas" | "harness"
  | "favourite" | "up" | "down" | "group" | "out"
  | "versions" | "copies" | "save" | "open" | "close" | "remove";

/** What the panel does itself; all else the window does, and may not have. */
type Own = "favourite" | "up" | "down" | "group" | "out" | "open" | "remove";
export type OfHost = Exclude<Act, Own>;
/** Every act of the window, and whether it leads to a page that takes the keyboard. */
const OF_HOST: Record<OfHost, boolean> = {
  settings: true, helpers: true, ideas: true, versions: true, copies: true,
  harness: false, save: false, close: false,
};
export const ofHost = Object.keys(OF_HOST) as OfHost[];
export const isOfHost = (act: string): act is OfHost => Object.hasOwn(OF_HOST, act);
export const isPage = (act: OfHost) => OF_HOST[act];

/** What the menu has to know of the project, as it is now. */
export interface Of {
  favourite: boolean;
  inGroup: boolean;
  /** It has a tab. */
  open: boolean;
  /** It is the one that is seen now. */
  front: boolean;
}

/** In this order, and a line between the parts. */
const PARTS: readonly (readonly Act[])[] = [
  ["settings", "helpers", "ideas", "harness"],
  ["favourite", "up", "down", "group", "out"],
  ["versions", "copies", "save", "open", "close", "remove"],
];

/** `can`: what this place does. `hints`: the keys that do the same there. */
export function menuOf(project: Of, can: (act: Act) => boolean, hints: Partial<Record<Act, string>> = {}): Item[] {
  const words: Record<Act, string> = {
    settings: W.settings,
    helpers: W.helpers,
    ideas: W.ideas,
    harness: W.harness,
    favourite: project.favourite ? W.notFavourite : W.favourite,
    up: W.up,
    down: W.down,
    group: W.toGroup,
    out: W.outOfGroup,
    versions: W.versions,
    copies: W.copies,
    save: W.save,
    open: W.open,
    close: W.close,
    remove: W.remove,
  };
  const fits: Partial<Record<Act, boolean>> = { out: project.inGroup, open: !project.front, close: project.open };
  const parts = PARTS.map((part) => part.filter((act) => (fits[act] ?? true) && can(act))).filter((part) => part.length);
  return parts.flatMap((part, n) =>
    part.map((act, i): Item => ({
      id: act,
      words: words[act],
      ...(hints[act] ? { hint: hints[act] } : {}),
      ...(act === "remove" ? { danger: true } : {}),
      ...(n && !i ? { apart: true } : {}),
    })),
  );
}
