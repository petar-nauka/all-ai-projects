// The commands of the Rust side (bridge/src/lib.rs), with their types (bridge/src/view.rs).
// What every conversation has is in `desk-talk/view`.
import { Channel, invoke } from "@tauri-apps/api/core";
import type * as Common from "desk-talk/view";
import type { Decision, Drag, Found, Line, Named, Opening, Outcome, Picture, Search, Server, Turn } from "desk-talk/view";

export type Problem =
  /** It was not started. */
  | { kind: "start"; why: string }
  /** It works in another mode than the person chose. It was ended. */
  | { kind: "mode"; mode: string }
  /** It did not take „Claude сам“ at the start. It was ended before anything was sent. */
  | { kind: "notByItself"; words: string }
  /** Claude Code does not have the conversation any more. */
  | { kind: "gone" }
  /** The window did not let it be started: the account is not confirmed. */
  | { kind: "account" };

/** How many there are, and the first of them. */
export type Several = { all: number; first: string[] };
/** What the folder has set for Claude Code (bridge/src/inside.rs). */
export type Inside = {
  /** What starts by itself. */
  commands: Several;
  servers: Several;
  /** What needs no permission. */
  allowed: Several;
  /** Only the names. */
  variables: Several;
  plugins: Several;
  /** The files that are there and could not be read. */
  unread: string[];
};

/** Who approves what Claude Code wants to do: the person, or Claude Code by itself. */
export type Who = "person" | "claude";
/** null: Claude Code decides by itself. */
export type Choice = { model: string | null; effort: string | null };
/** `name` is without the `/`. `terminal`: it is made for a terminal, and may do nothing here. */
export type Command = { name: string; description: string; hint: string; terminal: boolean };
export type Model = { value: string; name: string; efforts: string[] };
/** As Claude Code told it last: `used` is from 0 to 1, `resetsAt` in seconds since 1970. */
export type Limit = { status: string; kind: string | null; used: number | null; resetsAt: number | null; needsCredits: boolean };

export type Top = Common.Top & {
  /** The folder in which the person is asked whether Claude Code may be started. */
  asksTrust: string | null;
  /** What stands in that folder, while the question does. */
  folderHas: Inside | null;
  problem: Problem | null;
  /** `handed`: it is in a terminal, and nothing is started for it here. */
  conversation: { id: string; folder: string; version: string | null; model: string | null; mode: string | null; handed?: boolean } | null;
  /** The name of the service whose model answers in place of Claude; null with a login. */
  service: string | null;
  /** The question about the folder is one of them. */
  waiting: number;
  unknown: Record<string, number>;
  notices: Record<string, number>;
  last: Standing["last"];
  /** Why the last turn failed, by the names of `CAUSES` in bridge/src/view.rs. */
  why: string | null;
  /** With what the next start will be made. */
  choice: Choice;
  /** The model that was asked for and has not answered yet. */
  askedModel: string | null;
  /** The model that the last answer names; null until there is one from this start. */
  answers: string | null;
  /** As the person chose. It goes with every start. */
  who: Who;
  /** Asked of Claude Code and not confirmed yet: until then nothing is sent. `late`: for too long. */
  askedWho: Who | null;
  late: boolean;
  /** „ти“ was chosen while a turn works, and is taken when that turn ends. */
  afterTurn: boolean;
  /** How much of what Claude started works in the background, also between the turns. */
  background: number;
  /** By Claude Code itself; empty until it has started. */
  commands: Command[];
  models: Model[];
  limits: Limit[];
};

/** What only a conversation with Claude Code has. */
export type Own =
  | { kind: "helper"; text: string }
  | { kind: "words"; words: string }
  | { kind: "strange"; names: Record<string, number>; broken: number }
  | { kind: "refused"; name: string; words: string }
  /** „Claude сам“ was not taken in the conversation. */
  | { kind: "stillAsks"; words: string }
  /** Claude Code stopped this by itself. `check`: by the check of the auto mode. */
  | { kind: "blocked"; tool: string; check: boolean; why: string }
  | { kind: "notRead"; text: string }
  | { kind: "handed"; back: boolean }
  /** What worked in the background ended, for the person chose anew who approves. */
  | { kind: "cut" }
  /** Claude Code never named its mode. */
  | { kind: "unnamed"; who: Who }
  /** Claude knows more than what stands here. `other`: from here on it is another conversation. */
  | { kind: "unseen"; other: boolean };
export type Update = Common.Update<Top, Own>;

export type Standing = {
  place: string;
  waiting: number;
  server: Server;
  turn: Turn | null;
  conversation: string | null;
  /** How the last turn ended, since the program was started; null while one goes on. */
  last: "done" | "interrupted" | "failed" | "lost" | null;
  /** It is in a terminal. */
  handed: boolean;
  /** How much of what Claude started works in the background, also between the turns. */
  background: number;
  /** Who approves what Claude wants to do now. */
  who: Who;
};

const ask = <T = void>(command: string, given: Record<string, unknown> = {}) =>
  invoke<T>(`plugin:desk-claude-talk|${command}`, given);

export function open(place: string, name: string, take: (update: Update) => void, { waits, keep }: Opening = {}) {
  const panel = new Channel<Update>();
  panel.onmessage = take;
  return ask<number>("open", { place, name, panel, waits, keep });
}

export const leave = (place: string, panel: number) => ask("leave", { place, panel });
export const start = (place: string, fresh: boolean) => ask("start", { place, fresh });
/** The press of the person under the question about the folder. */
export const trust = (place: string, yes: boolean) => ask("trust", { place, yes });
export const say = (place: string, text: string, pictures: Picture[], _skills: string[], files: Named[], above = false, mark?: string) =>
  ask("say", { place, text, pictures, files, above, mark });
/** For the turn that goes on. */
export const add = (place: string, text: string, pictures: Picture[], _skills: string[], files: Named[]) =>
  ask("add", { place, text, pictures, files });
/** For its end: the bridge sends it, once, when the turn ends well. */
export const queue = (place: string, line: Line, pictures: Picture[], mark?: string) => ask("queue", { place, line, pictures, mark });
/** What became of the message that was sent or put on the queue with this name; null when it is not here. */
export const outcome = (place: string, mark: string) => ask<Outcome | null>("outcome", { place, mark });
export const unqueue = (place: string) => ask<{ line: Line; pictures: Picture[] }>("unqueue", { place });
/** Before a start both parts anew; in a conversation one of them, which goes as a message. */
export const choose = (place: string, choice: Choice) => ask("choose", { place, choice });
/** Never in the middle of a turn: there „ти“ is kept for its end, and „Claude сам“ takes that back. After a problem with the mode it also starts Claude Code again. */
export const approves = (place: string, who: Who) => ask("approves", { place, who });
/** The words go to Claude only with a refusal. */
export const decide = (place: string, number: number, decision: Decision, words = "") =>
  ask("decide", { place, number, decision, words });
export const reply = (place: string, number: number, answers: Record<string, string>) => ask("reply", { place, number, answers });
/** The person lets Claude Code know that this request has no answer here. */
export const cannot = (place: string, number: number) => ask("cannot", { place, number });
export const stop = (place: string) => ask("stop", { place });
export const end = (place: string) => ask("end", { place });
export const close = (place: string) => ask("close", { place });
/** Only http and https, written as the person saw it. */
export const openLink = (address: string) => ask("open_link", { address });
export const typed = (place: string, line: Line, moved = false) => ask("typed", { place, line, moved });
/** Writes all conversations of this window now; gives the places that could not be written. */
export const keep = () => ask<string[]>("keep");
export const forget = (place: string) => ask("forget", { place });
export const standing = () => ask<Standing[]>("standing");

export const findFiles = (place: string, letters: string) => ask<Search>("find_files", { place, letters });
export const nameFile = (place: string, path: string) => ask<Found>("name_file", { place, path });
export const projectPicture = (place: string, path: string) => ask<ArrayBuffer>("project_picture", { place, path });

/** For the window, when it opens a terminal for this conversation: Claude Code ends here, and until
 * `takeBack` nothing is started here for it. Gives the number of the conversation. `name` is that of its
 * program on the list of the Rust side: its panel need not have been on the page. */
export const handOver = (place: string, name = place) => ask<string>("hand_over", { place, name });
/** For the window, when that terminal has ended. Starts nothing. */
export const takeBack = (place: string) => ask("take_back", { place });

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

const takers = new Set<(all: Standing[]) => void>();
let latest: Standing[] | null = null;
let page: Channel<Standing[]> | null = null;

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
