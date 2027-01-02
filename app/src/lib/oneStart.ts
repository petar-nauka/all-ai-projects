// From a press on „Пусни“ or „Продължи“ to its one start. The questions between the two take seconds,
// and meanwhile the user may go to another page, come back, press again, or close the tab.
import { First } from "./first.svelte";
import type { Client } from "./desk";
import type { Held } from "./otherModels";
import { S } from "./startWords";

type From = "form" | "button" | "panel";

/** The head of a conversation, the same one before its panel is on the page and after it. */
interface Panel {
  /** Only while the panel is on the page. */
  readonly rests: "new" | "returns" | null;
  start(): void;
  goOn?(): void;
}

/** A session as its view has it now. Once the view is gone, reading anything here is an error. */
export interface Shown {
  readonly project: number;
  readonly id: number;
  readonly client: Client;
  /** It has a conversation from before. */
  readonly goesOn: boolean;
  readonly asTalk: boolean;
  /** Who is paid for each start; null for a login. */
  readonly payer: string | null;
  /** It rests in its panel, and only the panel can go on with it. */
  readonly inPanel: boolean;
  readonly above: Panel;
  /** The press is for the conversation from before: without it nothing starts. */
  readonly onlyReturns?: boolean;
}

/** What was found out before a start. `folder`: the problem may be the folder. */
export interface Found {
  go: boolean;
  problem?: string;
  warning?: string;
  folder?: boolean;
}

type Waiting = Pick<First<Found>, "late" | "over" | "again" | "answer">;

export interface Asks {
  waiting: ReadonlyMap<number, Pick<First<unknown>, "late" | "over" | "again">>;
  written(): Promise<boolean>;
  lookFor(client: Shown["client"], again: boolean): Promise<{ problem: string | null; warning: string | null }>;
  checkFor(id: number, moment: "look" | "start", again: boolean): Promise<{ seen: { say: string; held?: Held | null } | null; problem: string }>;
  isHere(project: number, id: number): boolean;
  start(id: number): void;
  pressTalk(id: number): void;
}

/** What only the view can do. These hold also when it is gone. */
export interface Own {
  /** Whether the program says what it would start. */
  planned(id: number, again: boolean): Promise<boolean>;
  pay(id: number, fine: boolean): Promise<void>;
  isOnPage(): boolean;
}

const NOBODY: Found = { go: false };

const mayPay = (held: Held | null, fine: boolean) => !held || held.why === "not-pressed" || (fine && held.why === "new-version");

/** Nothing starts in a panel that is not there, and then nothing is paid. */
const hasPlace = (from: From, one: Shown, own: Own) => (from === "panel" ? own.isOnPage() : !one.inPanel || !!one.above.rests);

/** Everything that is asked between a press and the start. It starts nothing, so it may be asked once
 * more while the first asking still has no answer. */
async function find(one: Shown, from: From, fine: boolean, room: Asks, own: Own, more: boolean, over: () => boolean): Promise<Found> {
  const { id, client, goesOn, asTalk, payer } = one;
  let warning: string | undefined;
  if (from === "form") {
    // Another account that was pressed a moment ago may still wait for its turn to be written.
    if (!(await room.written())) return { go: false, problem: S.notWritten };
    if (over()) return NOBODY;
    // The version is asked with the first start and not with the tab: a sign starts nothing.
    if (!goesOn) {
      const seen = await room.lookFor(client, more).catch((e: unknown) => ({ problem: String(e), warning: null }));
      warning = seen.warning ?? "";
      if (seen.problem) return { go: false, problem: seen.problem, warning };
      if (over()) return NOBODY;
    }
  }
  // Codex is asked by the server of the conversation itself, before it is opened. The panel could only
  // say that it was refused, and not why: the view says it.
  if (asTalk && client === "codex") return { go: await own.planned(id, more), warning };
  if (payer && !asTalk) await own.pay(id, fine);
  if (over()) return NOBODY;
  // A conversation that is paid: what stands in the way is said before the question about the folder,
  // and the press is used up only after it.
  const paidTalk = !!payer && asTalk;
  const { seen, problem } = await room.checkFor(id, paidTalk ? "look" : "start", more);
  const go = !problem && (paidTalk ? mayPay(seen?.held ?? null, fine) : seen?.say === "go-on");
  if (over()) return NOBODY;
  // The press is told, when nothing but it is missing. Each start is paid, and one press is for one.
  if (go && paidTalk) {
    if (!hasPlace(from, one, own) || !room.isHere(one.project, id)) return NOBODY;
    await own.pay(id, fine);
  }
  return { go, problem, warning, folder: true };
}

/** One press is one start at most, however many times it was asked: only this goes on after the answer.
 * Null when an earlier press on this session still waits, or the session is just being closed. With `panel` the panel itself starts after it. */
export async function begin(view: Shown, from: From, fine: boolean, room: Asks, own: Own): Promise<Found | null> {
  // As it stands at the press. After the first wait the view may be gone.
  const one: Shown = { ...view };
  const { id } = one;
  if (room.waiting.has(id) || !room.isHere(one.project, id)) return null;
  // Who closes the session, empties it or changes its way takes the press away with it.
  const holds = () => room.waiting.get(id) === asked;
  // The first question comes after the press has its place in `waiting`.
  const asked: Waiting = new First((more, over) => Promise.resolve().then(() => find(one, from, fine, room, own, more, () => over() || !holds())));
  room.waiting = new Map(room.waiting).set(id, asked);
  try {
    const found = await asked.answer.catch((e: unknown): Found => ({ go: false, problem: String(e) }));
    // The session may have been closed meanwhile, and nobody sees what starts then.
    const anew = one.onlyReturns && one.inPanel && one.above.rests !== "returns";
    const go = found.go && holds() && room.isHere(one.project, id) && hasPlace(from, one, own) && !anew;
    if (go && from !== "panel") {
      if (!one.asTalk) room.start(id);
      else if (!one.inPanel) room.pressTalk(id);
      else if (one.above.rests === "returns" && one.above.goOn) one.above.goOn();
      else one.above.start();
    }
    return { ...found, go };
  } finally {
    // Not before the start: between the two the button would be there to be pressed. And always, else it
    // would stay shut until the program is started anew.
    if (holds()) room.waiting = new Map([...room.waiting].filter(([other]) => other !== id));
  }
}
