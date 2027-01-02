// The commands of the Rust side (bridge/src/lib.rs), with their types (bridge/src/view.rs).
// What every conversation has is in `desk-talk/view`. Only types are taken from there: the window
// loads this file by its path too.
import { Channel, invoke } from "@tauri-apps/api/core";
import type { SaidCopy, SaidPart } from "desk-talk/said";
import type * as Common from "desk-talk/view";
import type { By, Decision, Drag, Found, Line, Named, Opening, Outcome, Person, Picture, Search, Server, Turn } from "desk-talk/view";


export type Problem =
  /** `differs`: a newer one, whose messages are not all known. */
  | { kind: "version"; found: string | null; checked: string[]; differs?: boolean }
  /** A newer one that was not tried. Its messages are known, and it waits for `letIn`. */
  | { kind: "untried"; found: string }
  | { kind: "login" }
  | { kind: "reviewer" }
  | { kind: "return"; why: string }
  /** Codex did not take who approves: `why` in its words when it refused, `got` when it gave other rules. */
  | { kind: "notTaken"; wanted: Approves; why: string | null; got: { reviewer: "person" | "codex"; approvals: unknown; sandbox: string } | null }
  | { kind: "other"; why: string };

/** Who approves what Codex wants to do: the person, a second agent of Codex, or nobody at all. */
export type Approves = "person" | "codex" | "all";

export type Who =
  | { kind: "nobody" }
  | { kind: "apiKey" }
  | { kind: "chatgpt"; email: string | null; plan: string; workspace: string | null }
  | { kind: "other"; name: string };

export type Top = Common.Top & {
  version: string | null;
  /** The program was not tried with this version, and the person has let it in. */
  untried?: boolean;
  problem: Problem | null;
  account: Who | null;
  /** What the project has set for Codex waits for the answer of the person, and nothing starts before it. */
  asksTrust?: AsksTrust;
  /** The answer by which this Codex was started; not there when nothing is set in the project. */
  usesProject?: boolean;
  hold: "accountChecked" | "accountChanged" | "accountUnknown" | "reviewer" | null;
  /** The window asks the person about the account, so the panel shows no question of its own. */
  waitsForAccount: boolean;
  conversation: {
    id: string;
    folder: string;
    model: string;
    effort: string | null;
    /** `other`: a name that the bridge does not know. */
    reviewer: "person" | "codex" | "other";
    approvals: unknown;
    sandboxAsked: string | null;
    sandbox: { type?: string; networkAccess?: unknown };
  } | null;
  /** What holds, by the last answer of Codex; not there for "person". */
  approves?: Approves;
  /** Codex is being started again with this one; nothing is sent until it has answered. */
  askedApproves?: Approves;
  /** "person" waits for the end of the turn. */
  afterTurn?: boolean;
  state: "notLoaded" | "idle" | "works" | "waitsForApproval" | "waitsForAnswer" | "error" | null;
  waiting: number;
  unknown: Record<string, number>;
  /** What the person chose for the next turns; null is what Codex has. */
  choice: Choice;
  fill: Common.Fill | null;
  /** A choice of an earlier time that Codex no longer offers, and what goes on in its place. With
   * `effort` only that step is gone. */
  gone: { model: string; effort: string | null; now: By } | null;
  /** How much of its limits the account has used; null while Codex has not said it. */
  limits: Limits | null;
  /** How the last turn ended, since Codex was started; null while one goes on. */
  last: Standing["last"];
  /** Why it failed, by the names of `Told::why` in bridge/src/talk.rs; null when Codex does not say. */
  why: string | null;
  /** The turn makes the conversation shorter, and takes no message. */
  compacts: boolean;
  /** The turn is a review of this, and takes no message. */
  reviews: Reviewed | null;
  /** The second agent of Codex is deciding on a request; it can take minutes. */
  decides?: boolean;
};

type Several = { all: number; first: string[] };
/** What the files in `.codex/` say, by names and commands; of a variable only its name. */
export type Inside = {
  /** Each `.codex/` that was found, the nearest first. */
  folders: string[];
  servers: Several;
  commands: Several;
  allowed: Several;
  variables: Several;
  settings: Several;
  files: Several;
  /** With one of these "yes" is not taken. */
  unread: Several;
};
/** `again`: the person has answered for this folder before, and something there is no longer the same. */
export type AsksTrust = { folder: string; inside: Inside; again: boolean };

/** What is reviewed. `other` is in the words of Codex. */
export type Reviewed =
  | { what: "changes" }
  | { what: "commit"; short: string; title: string }
  | { what: "branch"; name: string }
  | { what: "other"; words: string };
/** What is asked to be reviewed, by the names that `reviewable` gave last. */
export type Wanted = { what: "changes" } | { what: "commit"; sha: string } | { what: "branch"; name: string };

export type Repository = {
  state: "here";
  /** The folder of the repository, when the project is only a part of it. */
  top: string | null;
  branch: string | null;
  changed: number;
  new: number;
  commits: { sha: string; short: string; title: string; at: number }[];
  /** `own`: how many commits the open branch has that this one has not; null when Git did not say. */
  branches: { name: string; own: number | null }[];
  more: boolean;
};
export type Reviewable = {
  repository: Repository | { state: "none" | "noGit" } | { state: "unclear"; why: string };
  /** Whether Codex can read the changes in a review; null when it did not say. */
  reads: boolean | null;
};

export type Limits = {
  /** The usual limit first. */
  all: Limit[];
  /** Codex answered, and this login has no limit that it can tell. */
  none: boolean;
  /** Why the last reading gave nothing. */
  why: string | null;
};
/** Every time is in seconds since 1970; `at` is when Codex said it. */
export type Limit = {
  id: string;
  name: string | null;
  primary: Window | null;
  secondary: Window | null;
  own: { used: string; limit: string; unit: string; remainingPercent: number; resetsAt: number; at: number } | null;
  credits: { has: boolean; unlimited: boolean; balance: string | null } | null;
  reached: string | null;
  spendingReached: boolean | null;
};
export type Window = { usedPercent: number; resetsAt: number | null; minutes: number | null; at: number };

/** An earlier conversation that Codex holds. */
export type PastOne = {
  id: string;
  /** Its name or its first words, in one line. Can be empty. */
  words: string;
  named: boolean;
  /** In seconds since 1970. */
  at: number;
  model: string | null;
  from: "terminal" | "exec" | "codex" | null;
  copy: boolean;
  /** It stands in another place of the program. */
  elsewhere: boolean;
};
/** `next` gives the part after this one. `strays` were of another folder, and are not given. */
export type PastList = { all: PastOne[]; next: string | null; strays: number; unread: number };
/** `asks`: nothing has changed, because something goes on in the present conversation. */
export type Picked = { is: "opened" } | { is: "asks"; turn: boolean; waiting: number; brought: boolean };

export type Choice = { model: string | null; effort: string | null };

/** A model that Codex offers for this account. */
export type Offer = {
  model: string;
  name: string;
  description: string;
  isDefault: boolean;
  /** The name of each and what Codex says of it. */
  efforts: [string, string][];
  defaultEffort: string;
  pictures: boolean;
};

export type Skill = { name: string; description: string; scope: string };
/** Where the path of a finding leads. Only what is `inside` can be opened. */
export type Place = { is: "inside"; path: string; whole: string } | { is: "missing" | "outside"; path: string };
export type Finding = {
  kind: "finding";
  title: string;
  /** From 0, the gravest, to 3; null when Codex did not say. */
  grave: number | null;
  place: Place;
  from: number;
  to: number;
  body: string;
};
export type Findings = {
  kind: "findings";
  form: "list" | "nothing" | "unread" | "earlier" | "words" | "silent";
  words: string;
  parts: (Finding | { kind: "text"; text: string })[];
};

/** What only a conversation with Codex has. */
export type Own = { kind: "review"; of: Reviewed; sent: Person["sent"] } | Findings | SelfReview;
/** A request on which Codex decided by itself. Without `decided` only that is known. */
export type SelfReview = { kind: "selfReview"; decided?: Decided };
export type Decided = { what: string; about: string; how: string; why: string | null };
export type Update = Common.Update<Top, Own>;

export type Standing = {
  place: string;
  waiting: number;
  server: Server;
  turn: Turn | null;
  conversation: string | null;
  /** How the last turn ended, since this server was started; null while one goes on. */
  last: "done" | "interrupted" | "failed" | "lost" | null;
  /** Not there for "person". */
  approves?: Approves;
};

const ask = <T = void>(command: string, given: Record<string, unknown> = {}) =>
  invoke<T>(`plugin:desk-conversation|${command}`, given);

export function open(place: string, name: string, take: (update: Update) => void, { waits, keep }: Opening = {}) {
  const panel = new Channel<Update>();
  panel.onmessage = take;
  return ask<number>("open", { place, name, panel, waits, keep });
}

export const leave = (place: string, panel: number) => ask("leave", { place, panel });
export const start = (place: string, fresh: boolean) => ask("start", { place, fresh });
/** `under`: who approved when it was decided to send it. It does not go when that is another one now. */
export const say = (place: string, text: string, pictures: Picture[], skills: string[], files: Named[] = [], above = false, under?: Approves, mark?: string) =>
  ask("say", { place, text, pictures, skills, files, above, under, mark });
/** Adds a message to the turn that goes on. */
export const add = (place: string, text: string, pictures: Picture[], skills: string[], files: Named[]) =>
  ask("add", { place, text, pictures, skills, files });
/** For the end of the turn that goes on. The Rust side sends it, once, when that turn ends well, and
 * says in `Top.queued` how it stands. */
export const queue = (place: string, line: Line, pictures: Picture[], mark?: string) => ask("queue", { place, line, pictures, mark });
/** What became of the message that was sent or put on the queue with this name; null when it is not here. */
export const outcome = (place: string, mark: string) => ask<Outcome | null>("outcome", { place, mark });
/** Takes it off the queue and gives it back; refused when it is already on its way. */
export const unqueue = (place: string) => ask<{ line: Line; pictures: Picture[] }>("unqueue", { place });
export const findFiles = (place: string, letters: string) => ask<Search>("find_files", { place, letters });
/** A file of the project that the window points at. Refused in words. */
export const nameFile = (place: string, path: string) => ask<Found>("name_file", { place, path });
/** A picture of the project that the window points at. Refused as `takeDropped`, or in words. */
export const projectPicture = (place: string, path: string) => ask<ArrayBuffer>("project_picture", { place, path });
export const models = (place: string) => ask<Offer[]>("models", { place });
export const skills = (place: string) => ask<Skill[]>("skills", { place });
export const choose = (place: string, { model, effort }: Choice) => ask("choose", { place, model, effort });
/** Asks Git, which only reads, and Codex about its sandbox; no model. */
export const reviewable = (place: string) => ask<Reviewable>("reviewable", { place });
export const review = (place: string, wanted: Wanted) => ask("review", { place, wanted });
export const compact = (place: string) => ask("compact", { place });
/** Only http and https, written as the person saw it. */
// The search in what was said, in the conversations that are kept for the account and the project
// of a place: `Finder` in `desk-talk/said` says what each does. Codex is not asked.
export const findSaid = (place: string, words: string) => ask<number>("find_said", { place, words });
export const moreSaid = (place: string, number: number) => ask<SaidPart | null>("more_said", { place, number });
export const saidOver = (place: string) => ask("said_over", { place });
export const readSaid = (place: string, of: string) => ask<SaidCopy<Own>>("read_said", { place, of });
export const openLink = (address: string) => ask("open_link", { address });
/** The conversations of this account and this project, the newest first. Where Codex is not started,
 * a server is started that only reads them, until `pastOver`. */
export const past = (place: string, after: string | null) => ask<PastList>("past", { place, after });
/** Puts one of them in the place, to be read. `sure`: the person has answered `asks`. */
export const openPast = (place: string, id: string, sure: boolean) => ask<Picked>("open_past", { place, id, sure });
export const pastOver = (place: string) => ask("past_over", { place });
export const decide = (place: string, number: number, decision: Decision) => ask("decide", { place, number, decision });
export const reply = (place: string, number: number, answers: Record<string, string>) =>
  ask("reply", { place, number, answers });
/** Starts Codex again in the same conversation. `sure`: the second press, without which "all" is refused. */
export const approves = (place: string, to: Approves, sure = false) => ask("approves", { place, to, sure });
/** The answer to `Top.asksTrust`. `null` takes an earlier one back: Codex is started again, and asks. */
export const trust = (place: string, yes: boolean | null) => ask("trust", { place, yes });
/** The answer to the problem `untried`, for every conversation until Codex is updated. */
export const letIn = (place: string) => ask("let_in", { place });
export const accountSeen = (place: string) => ask("account_seen", { place });
export const stop = (place: string) => ask("stop", { place });
export const end = (place: string) => ask("end", { place });
export const close = (place: string) => ask("close", { place });
export const typed = (place: string, line: Line, moved = false) => ask("typed", { place, line, moved });
/** Writes all conversations of this window now; gives the places that could not be written. */
export const keep = () => ask<string[]>("keep");
export const forget = (place: string) => ask("forget", { place });
export const standing = () => ask<Standing[]>("standing");

const takers = new Set<(all: Standing[]) => void>();
let latest: Standing[] | null = null;
let page: Channel<Standing[]> | null = null;

const drags = new Set<(drag: Drag) => void>();
let drop: Channel<Drag> | undefined;

/** Returns what ends it. */
export function watchDrops(take: (drag: Drag) => void): () => void {
  drags.add(take);
  if (!drop) {
    drop = new Channel();
    drop.onmessage = (drag) => drags.forEach((one) => one(drag));
    ask("watch_drops", { page: drop }).catch(() => (drop = undefined));
  }
  return () => void drags.delete(take);
}

/** One picture of the last drop, once. Refused with `"kind"`, `"size"` or `"unread"`. */
export const takeDropped = (number: number) => ask<ArrayBuffer>("take_dropped", { number });

/** `take` gets what `standing` gives: once at the beginning, and after each change. Returns
 * what ends it. */
export function watch(take: (all: Standing[]) => void): () => void {
  takers.add(take);
  if (latest) take(latest);
  if (!page) {
    page = new Channel();
    page.onmessage = (all) => {
      latest = all;
      for (const one of takers) one(all);
    };
    void ask("watch", { page });
  }
  return () => void takers.delete(take);
}
