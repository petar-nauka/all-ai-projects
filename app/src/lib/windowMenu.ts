// The one menu of the window: where each page stands in it, its sign, and what is said of it at the mouse and
// at the keyboard. WindowMenu.svelte draws it.
import type { SignName } from "../../../theme/signs/Sign.svelte";
import { W as D } from "../../../panels/day/src/words";
import { W as I } from "../../../panels/ideas/src/words";
import { S } from "../../../panels/secret-use/src/serverWords";
import { G } from "./helpWords";
import { N, type Place } from "./menuWords";
import { M } from "./messages/words";
import { O } from "./modelPlacesWords";
import type { FoundPage, PageName } from "./pageNames";
import { P } from "./pageWords";

interface Entry {
  id: Place;
  /** The page that it opens, and those that stand in it. */
  page: FoundPage;
  pages?: readonly PageName[];
  words: () => string;
  /** It opens also when the data could not be read. */
  always?: true;
}

const ITEMS: readonly (readonly Entry[])[] = [
  [
    { id: "overview", page: "projects", words: () => P.overview, always: true },
    { id: "ideas", page: "ideas", words: () => I.page },
    { id: "day", page: "day", pages: ["start-day", "ending"], words: () => D.page },
    { id: "messages", page: "messages", words: () => M.page, always: true },
  ],
  [
    { id: "accounts", page: "accounts", pages: ["limits", "costs"], words: () => N.accounts },
    { id: "models", page: "models", pages: ["helpers"], words: () => O.title },
    { id: "secrets", page: "secrets", pages: ["secret-uses"], words: () => P.secrets },
    { id: "servers", page: "servers", words: () => S.page },
  ],
  [
    { id: "settings", page: "settings", pages: ["keys", "diagnostics"], words: () => P.settings, always: true },
    { id: "help", page: "help", pages: ["first-steps"], words: () => G.title, always: true },
  ],
];

export interface Item {
  id: Place;
  page: FoundPage;
  sign: SignName;
  words: string;
  about: string;
  /** Its page is the one that is seen. */
  here: boolean;
}

/** The menu as it is now, in its groups. `page`: what is seen, and nothing when that is a project. `shut`: the
 * data could not be read. */
export const menuNow = (page: PageName | null, shut = false): Item[][] =>
  ITEMS.map((group) =>
    group
      .filter((one) => !shut || one.always)
      .map((one) => ({
        id: one.id,
        page: one.page,
        sign: one.id,
        words: one.words(),
        about: N.about[one.id],
        here: page !== null && (one.page === page || !!one.pages?.includes(page)),
      })),
  ).filter((group) => group.length);

/** Under this height of the window only the first group is in sight, with the page that is seen. */
export const LOW = 700;

/** What of it is in sight in a low window, and what „Още“ opens. */
export function folded(groups: readonly Item[][]): { seen: Item[]; rest: Item[][] } {
  const [first = [], ...rest] = groups;
  return { seen: [...first, ...rest.flat().filter((one) => one.here)], rest: [...rest] };
}
