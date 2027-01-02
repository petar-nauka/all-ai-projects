// What a conversation is to the page. The bridge of a panel gives it in these words
// (`panels/talk/core/src/view.rs`), with what only its own program has beside them.

export type Server =
  | { stage: "starting" | "alive" | "failed" }
  | { stage: "ended"; code: number | null; asked: boolean; lastWords: string };

export type Turn = "asked" | "works" | "stops";

/** How it stands. A maker adds what only its program has. */
export type Top = {
  server: Server;
  turn: Turn | null;
  /** Nothing was started yet, and only a press starts it: the earlier conversation or a new one. */
  rests: "returns" | "new" | null;
  /** What stands there was kept, until the program has returned to the conversation. Whether the window was closed since
   * then is said by `closedSince` in words.ts: a terminal can have had it meanwhile.
   * `at` is in milliseconds since 1970. With `listed` it was opened from the list of the earlier ones,
   * and `at` is when it was last written in. With `brought` it came from another computer. */
  earlier: { at: number; cut: boolean; other: { was: string; now: string } | null; listed: boolean; brought?: true } | null;
  /** Why something from before the closing is not shown. */
  unread: string | null;
  /** Why the conversation, as it stands now, is not on the disk. */
  unkept: string | null;
  /** The program is not found on this computer, as was seen the last time that it was looked for. */
  missing?: boolean;
  /** The message that waits for the end of the turn, or that was not sent then. Only of a maker that
   * has `queue`. */
  queued?: Queued | null;
  /** The text above came from another computer and can go with the first message: so many of its
   * messages have room, the newest. Not there when nothing can be given. */
  above?: { goes: number; of: number } | null;
};

/** Why a message on the queue was not sent. `why` is in words for the person. */
export type Held = { is: "stopped" | "failed" | "lost" | "asks" | "closed" | "left" | "unsure" } | { is: "refused"; why: string };
export type Queued = Line & {
  /** Their names. */
  pictures: string[];
  /** The pictures themselves were not kept over the closing. */
  lost: boolean;
  /** It is being sent. */
  goes: boolean;
  /** null: it goes by itself when the turn ends well. */
  held: Held | null;
};

/** In tokens. */
export type Fill = { used: number; whole: number | null };
export type By = { model: string; effort: string | null };

/** What is typed and not sent. */
export type Line = { text: string; skills: string[]; files: { at: number; name: string; path: string; whole: string }[] };
/** With `waits` nothing starts by itself, and what was kept is shown. With `keep: false` nothing is
 * kept and nothing kept is shown. Both count only when the place is not open yet. */
export type Opening = { waits?: boolean; keep?: boolean };

/** A file of the project. `path` is in its folder, `whole` is what the program gets. */
export type Found = { name: string; path: string; whole: string };
/** `more`: there can be others. */
export type Search = { files: Found[]; more: boolean };
/** A file in the text of a message: `@` and the name stand at `at`. */
export type Named = { at: number; name: string; path: string };

/** `url` holds the picture itself. */
export type Picture = { name: string; url: string };

export type Waits = "waiting" | "accepted" | "declined" | "cancelled" | "answered" | "gone";
export type Change = { path: string; how: string; to: string | null; diff: string };

export type Request = {
  kind: "request";
  number: number;
  what: string;
  reason: string | null;
  command: string | null;
  folder: string | null;
  root: string | null;
  network: { host?: string; protocol?: string } | null;
  permissions: Record<string, unknown> | null;
  changes: Change[];
  /** With `tool` and `serverAsks`. */
  server?: OfServer;
  elsewhere: boolean;
  raw: unknown;
  state: Waits;
};

/** The words of a panel for a request of a kind that only its program has: over the card, and for the line
 * that stays. `whole`: what is asked for is all in the title, and is not shown a second time. */
export type Wanted = { title: string; line: [string, string]; whole?: boolean };

/** What an MCP server is asked to do, or asks itself. All but its name are words of the server. */
export type OfServer = {
  name: string;
  /** It is not one of those that the window gave: the program has it from settings of its own. */
  foreign?: boolean;
  tool: string | null;
  title: string | null;
  /** What the tool does, or the question. */
  words: string | null;
  /** Beside a tool: the question, when it is not the one that the program itself asks. */
  question?: string;
  /** What the tool gets. */
  given: unknown;
  /** The server wants this page to be opened. */
  page: string | null;
  /** Whether a "yes" is an answer. */
  yes: boolean;
};

export type Ask = {
  id: string;
  header: string;
  text: string;
  /** The text that is sent, and what it means. */
  choices: [string, string][];
  other: boolean;
  secret: boolean;
  answer: string | null;
};

export type Question = { kind: "question"; number: number; blocking: boolean; parts: Ask[]; state: Waits };
export type Cannot = { kind: "cannot"; number: number; method: string; raw: unknown; state: Waits };

export type Person = {
  kind: "person";
  text: string;
  /** With `late` it had been taken at first, so its text did not go back into the line for writing. */
  sent: { how: "sending" | "yes" | "unsure" } | { how: "refused"; why: string; late?: boolean };
  /** The names; empty for one of an earlier time. */
  pictures: string[];
  skills: string[];
  /** The whole paths of the files that are named in it. */
  files: string[];
  /** Sent while the program worked, for the turn that went on. */
  middle: boolean;
};
/** What became of one message, by the name that whoever sent it gave it (Latin letters, digits, `-` and `_`,
 * at most 64). `waits` is on the queue, `held` there for a press, `lost`: nobody said how its turn ended. */
export type Outcome = {
  stage: "waits" | "held" | "works" | "done" | "interrupted" | "failed" | "limit" | "lost" | "notSent";
  /** The last whole answer of its own turn. Whole for certain only when it is `done`. */
  answer: string | null;
  /** The files that the turn wrote, as the program gave them. */
  wrote: string[];
};
export type Answer = {
  kind: "answer";
  text: string;
  finished: boolean;
  /** null: an answer of an earlier time. */
  by: By | null;
};

/** Every entry has its kind. A maker can add kinds of its own under other names. */
export type Kind = { kind: string };
export type Entry =
  | Person
  | Answer
  | { kind: "command"; command: string; folder: string; status: string; code: number | null }
  | { kind: "files"; changes: Change[]; status: string }
  | { kind: "did"; what: string; text: string; end?: string }
  | { kind: "turnEnded"; how: "interrupted" | "failed" | "lost"; why: string }
  /** A turn ended well and took so long, in milliseconds. It stands at the end of the turn; without it
   * nobody knows how long the turn took. */
  | { kind: "worked"; turn: string; ms: number }
  | { kind: "trouble"; why: string; goesOn: boolean }
  | { kind: "returned"; turns: number }
  /** What stands above came from another computer, with the file of the project. `knows`: the program
   * has a conversation of its own here, and remembers its part of it. `given`: the person gave it that text. */
  | { kind: "brought"; knows: boolean; turns: number; given?: true; whole?: true }
  | Request
  | Question
  | Cannot;

/** The kinds that are drawn here. Every other one is drawn by the panel of its maker. */
const KINDS: Record<Entry["kind"], true> = {
  person: true, answer: true, command: true, files: true, did: true, request: true,
  question: true, cannot: true, turnEnded: true, worked: true, trouble: true, returned: true,
  brought: true,
};
export const isCommon = (one: Entry | Kind): one is Entry => Object.hasOwn(KINDS, one.kind);

/** What the bridge tells. `whole`: forget what was there. `added`: letters for the end of an answer.
 * `typed`: the line that the disk has, with the first word to a panel. The page takes it once. */
export type Update<T extends Top = Top, Own extends Kind = never> = {
  whole: boolean;
  top: T | null;
  entries: [number, Entry | Own][];
  added: [number, string][];
  typed: Line | null;
};

/** `acceptSession`: and the same until the end of the session. Only where the panel offers it. */
export type Decision = "accept" | "acceptSession" | "decline" | "cancel";

/** Files that are dragged over the window from another program, and where, in points of the screen.
 * Their paths stay in the bridge. */
export type Drag = { is: "over"; at: [number, number] } | { is: "gone" } | { is: "dropped"; at: [number, number]; files: { number: number; name: string }[] };

/** What the page asks of the maker of a conversation: the commands of its bridge. A refusal is
 * words for the person. */
export type Maker<T extends Top = Top, Own extends Kind = never> = {
  /** Shows a place, and starts it when `how` lets it. Gives the number of this panel. */
  open(place: string, name: string, take: (update: Update<T, Own>) => void, how?: Opening): Promise<number>;
  leave(place: string, panel: number): Promise<void>;
  start(place: string, fresh: boolean): Promise<void>;
  /** `above`: with the text of `Top.above`. */
  say(place: string, text: string, pictures: Picture[], skills: string[], files: Named[], above?: boolean): Promise<void>;
  /** For the turn that goes on. */
  add(place: string, text: string, pictures: Picture[], skills: string[], files: Named[]): Promise<void>;
  /** For the end of the turn that goes on. The bridge sends it, once, when that turn ends well, and
   * says how it stands in `Top.queued`. Without the two there is no queue. */
  queue?(place: string, line: Line, pictures: Picture[]): Promise<void>;
  /** Takes it off the queue and gives it back; refused when it is already on its way. A sudden end
   * does not lose it: the bridge has it on the disk until `typed` says that it has moved. */
  unqueue?(place: string): Promise<{ line: Line; pictures: Picture[] }>;
  /** Only a press of the person comes here. */
  decide(place: string, number: number, decision: Decision): Promise<void>;
  reply(place: string, number: number, answers: Record<string, string>): Promise<void>;
  stop(place: string): Promise<void>;
  end(place: string): Promise<void>;
  close(place: string): Promise<void>;
  /** Only http and https, written as the person saw it. */
  openLink(address: string): Promise<void>;
  /** The line, for the disk. `moved`: what was taken off the queue is where the person wants it now:
   * in this line, in the conversation, or nowhere. */
  typed(place: string, line: Line, moved?: boolean): Promise<void>;
  /** Writes all conversations of this window now; gives the places that could not be written. */
  keep(): Promise<string[]>;
  forget(place: string): Promise<void>;
  standing(): Promise<{ place: string; server: Server }[]>;
  findFiles(place: string, letters: string): Promise<Search>;
  nameFile(place: string, path: string): Promise<Found>;
  /** Refused as `takeDropped`, or in words. */
  projectPicture(place: string, path: string): Promise<ArrayBuffer>;
  /** Returns what ends it. */
  watchDrops(take: (drag: Drag) => void): () => void;
  /** One picture of the last drop, once. Refused with `"kind"`, `"size"` or `"unread"`. */
  takeDropped(number: number): Promise<ArrayBuffer>;
};

/** What the window has to hear before the program starts. `first` answers no when something stands in the
 * way, and the window says what. Where each start is paid, `words` stand on its buttons. */
export interface Paid {
  words?: { begin: string; goOn: string; fresh: string };
  busy: boolean;
  first(): Promise<boolean>;
}

/** Every press that starts the program goes through here. */
export function starts(paid: Paid | undefined, go: () => void) {
  if (!paid) return go();
  void paid.first().then((yes) => yes && go());
}
