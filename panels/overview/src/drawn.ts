// How a state and a session are drawn: signs, colours, times and the words of a narrow row.
// Worked out without a page and without the bridge, so that the trial window of another panel can
// draw the same from made-up rows.
import { type Language, language } from "desk-words";
import type { Colour, Mark, Row, Where } from "./bridge";
import { W } from "./words.ts";

// The colours of the window by their names, and the same ones here in case it has none.
const COLOURS = {
  waits: "var(--wait, light-dark(#855f00, #cca700))",
  failed: "var(--bad, light-dark(#b01011, #f88070))",
  works: "var(--accent, light-dark(#005fb8, #4daafc))",
  over: "var(--good, light-dark(#007100, #73c991))",
};
export const colourOf = (what: string | null): string =>
  what && what in COLOURS ? COLOURS[what as Colour] : "var(--soft, light-dark(#616161, #a6a6a6))";

/** So that no state is told by a colour alone. U+FE0E: as a letter, not as a picture. */
const SIGNS: Record<string, string> = {
  waits: "?",
  failed: "✕",
  works: "▶\uFE0E",
  over: "✓",
  stopped: "■",
  review: "✓",
  open: "○",
  closed: "–",
  "not-started": "◇",
};
export const signOf = (what: string): string => SIGNS[what] ?? "·";

const formsOf = (place: string) => ({
  day: new Intl.DateTimeFormat(place, { day: "numeric", month: "long" }),
  short: new Intl.DateTimeFormat(place, { day: "numeric", month: "short" }),
  hour: new Intl.DateTimeFormat(place, { hour: "2-digit", minute: "2-digit", hourCycle: "h23" }),
});
const FORMS: Record<Language, ReturnType<typeof formsOf>> = { bg: formsOf("bg"), en: formsOf("en-GB") };
const hourOf = (then: Date) => FORMS[language()].hour.format(then);
/** „3.02“ and “3 Feb”. */
const dayOf = (then: Date) =>
  language() === "bg" ? `${then.getDate()}.${`${then.getMonth() + 1}`.padStart(2, "0")}` : FORMS.en.short.format(then);
const sameDay = (one: Date, other: Date) => one.toDateString() === other.toDateString();

/** „от 14:05“, and with the day when it is another one than today. */
export function sinceWhen(time: number | null): string {
  if (time === null) return "";
  const then = new Date(time);
  return W.since(sameDay(then, new Date()) ? hourOf(then) : `${FORMS[language()].day.format(then)}, ${hourOf(then)}`);
}

/** For a narrow place: the hour of today, or only the day. */
export function sinceShort(time: number, now = new Date()): string {
  const then = new Date(time);
  return W.since(sameDay(then, now) ? hourOf(then) : dayOf(then));
}

/** What a narrow row shows, and what it says in its tip and to a screen reader. */
export type View = {
  where: Where;
  project: string;
  name: string;
  task: string | null;
  account: string;
  sign: string;
  /** None for what is remembered from before the program was closed. */
  colour: string | undefined;
  word: string;
  tip: string;
  label: string;
  /** The session is closed: a press leads nowhere. */
  gone: boolean;
};

type State = { sign: string; colour: string | undefined; word: string; words: string; since: number | null };

/** Of the group of its row; without a row, of its mark; without both it is closed. */
function stateOf(row: Row | undefined, mark: Mark | undefined): State {
  if (row) {
    const { group, words, since } = row;
    const word = group === "works" && since !== null ? sinceShort(since) : row.short;
    return { sign: signOf(group), colour: row.kept ? undefined : colourOf(group === "review" ? "over" : group), word, words, since };
  }
  if (mark) return { sign: signOf(mark.look), colour: mark.kept ? undefined : colourOf(mark.look), word: mark.short, words: mark.words, since: mark.since };
  return { sign: signOf("closed"), colour: colourOf(null), word: W.closed, words: W.closed, since: null };
}

/** `row`: what the picture says of the session now. It has none for one that has just left the
 * overview and is still drawn under the mouse: then the names are of `last`, its last row, and the
 * state is that of its mark. */
export function viewOf(row: Row | undefined, last: Row, mark: Mark | undefined): View {
  const of = row ?? last;
  const project = of.projectName ?? W.noProject;
  const name = of.sessionName ?? W.noSession;
  const account = of.accountName ?? W.noAccount;
  const task = of.taskName;
  const { sign, colour, word, words, since } = stateOf(row, mark);
  const again = row && row.group !== "works" && mark?.look === "works" ? [W.worksAgain] : [];
  const says = [[words, sinceWhen(since)].filter(Boolean).join(", "), ...again];
  return {
    where: row?.where ?? { ...last.where, task: null },
    project,
    name,
    task,
    account,
    sign,
    colour,
    word,
    tip: [project, [name, task].filter(Boolean).join(" · "), account, ...says, ...(row?.question ? ["", row.question] : [])].join("\n"),
    label: [[project, name, task].filter(Boolean).join(", "), ...says, account].join(". "),
    gone: !row && !mark,
  };
}
