// The commands of the Rust side (bridge/src/lib.rs), with their types (bridge/src/view.rs).
// What every conversation has is in `desk-talk/view`.
import { Channel, invoke } from "@tauri-apps/api/core";
import type * as Common from "desk-talk/view";
import type { Decision, Drag, Found, Line, Named, Opening, Outcome, Picture, Search, Server, Turn } from "desk-talk/view";

export type Problem =
  /** Another version than the one whose locks were tried. */
  | { kind: "version"; found: string | null; checked: string }
  /** Settings of an organisation are on this computer, and they would win over ours. */
  | { kind: "managed"; place: string }
  /** OpenCode began a conversation of its own that is not seen here, and was ended. */
  | { kind: "strayed" }
  /** The window gave no key: there is none, or it may not be used now. */
  | { kind: "key" }
  /** OpenCode does not give this conversation back. */
  | { kind: "return"; why: string }
  | { kind: "other"; why: string };

/** The model that answers, by whom, and its price, of what goes in and of what comes out: thousandths of a
 * dollar for a million tokens, or nothing when nobody knows it. `here`: on this computer. `priced` is empty
 * for a price that the place itself says. */
export type Model = { model: string; service: string; here: boolean; price: [number, number] | null; priced: string };
/** The count of the relay. The costs are in billionths of a dollar. `unknown`: so many questions had no
 * count, and `unknownAtMost` is the most that they can have cost. */
export type Spent = { cost: number; into: number; out: number; unknown: number; unknownAtMost: number };
/** What a request has beside the common card. */
export type About = {
  /** The helper that asks. */
  helper: string | null;
  /** A step of a script: OpenCode does not say which, and a "no" ends only that step. */
  inScript: boolean;
  outside: boolean;
  /** The command goes on after the turn. */
  background: boolean;
  /** What can be allowed with it until the end of the session. */
  session: Allowed | null;
};

/** A command in the same words and the same folder, or the searches of helpers. `seen` stands for what was in the files that
 * the command names. */
export type Allowed = { kind: "command"; command: string; folder: string; seen: string } | { kind: "searches" };

export type Top = Common.Top & {
  problem: Problem | null;
  paid: Model;
  /** `partly`: `spent` is without an earlier part, of which nothing was kept here. */
  conversation: { id: string; model: string; spent: Spent; partly: boolean } | null;
  /** Works now, also after the turn has ended. */
  works: { asks: number; commands: number; helpers: number };
  /** It thinks, and says nothing yet. */
  thinks: boolean;
  /** All of it was stopped. The next message starts OpenCode again. */
  sleeps: boolean;
  /** That start goes on now. */
  wakes: boolean;
  /** By the numbers of the requests that wait. */
  about: Record<number, About>;
  last: Standing["last"];
  /** Why the last turn failed: see `Told::why` in bridge/src/talk.rs. */
  why: string | null;
  allowed: Allowed[];
  /** OpenCode does not search in the text of files: our own program for it is missing. */
  noSearch: boolean;
  unknown: Record<string, number>;
};

/** What only a conversation with OpenCode has. */
export type Own =
  | { kind: "step"; tool: string; about: string; status: string; /** A search in one file that is not searched here. */ shut?: boolean }
  | { kind: "helper"; id: string; title: string; state: string; why: string; steps: string[]; text: string }
  /** What went on after a turn was stopped by the person. */
  | { kind: "stoppedRest" }
  /** The relay did not let something through to OpenCode. `place`: of `network` and `unclear`. */
  | { kind: "heldBack"; why: "network" | "unclear" | "notUnderstood"; place: string };
export type Update = Common.Update<Top, Own>;

export type Standing = {
  place: string;
  waiting: number;
  server: Server;
  turn: Turn | null;
  /** Something works after the turn, and can cost. */
  afterTurn: boolean;
  conversation: string | null;
  last: "done" | "interrupted" | "failed" | "lost" | null;
  spent: Spent;
};

const ask = <T = void>(command: string, given: Record<string, unknown> = {}) =>
  invoke<T>(`plugin:desk-opencode-talk|${command}`, given);

/** Nothing starts by it, whatever `waits` says. */
export function open(place: string, name: string, take: (update: Update) => void, { keep }: Opening = {}) {
  const panel = new Channel<Update>();
  panel.onmessage = take;
  return ask<number>("open", { place, name, panel, keep });
}

export const leave = (place: string, panel: number) => ask("leave", { place, panel });
export const start = (place: string, fresh: boolean) => ask("start", { place, fresh });
export const say = (place: string, text: string, pictures: Picture[], _skills: string[], files: Named[], _above = false, mark?: string) =>
  ask("say", { place, text, pictures, files, mark });
/** How far a message with this name has come, and which files its turn wrote. */
export const outcome = (place: string, mark: string) => ask<Outcome | null>("outcome", { place, mark });
/** OpenCode takes nothing in the middle of a turn, and the page does not offer it. */
export const add = () => Promise.reject(new Error("no message in the middle of a turn"));
export const reply = () => Promise.reject(new Error("no questions with choices"));
export const decide = (place: string, number: number, decision: Decision) => ask("decide", { place, number, decision });
/** From now on it asks for this again. */
export const takeBack = (place: string, one: Allowed) => ask("take_back", { place, one });
/** Ends all that works, also after the turn. */
export const stop = (place: string) => ask("stop", { place });
export const end = (place: string) => ask("end", { place });
export const close = (place: string) => ask("close", { place });
/** Only http and https, written as the person saw it. */
export const openLink = (address: string) => ask("open_link", { address });
export const typed = (place: string, line: Line) => ask("typed", { place, line });
/** Writes all conversations of this window now; gives the places that could not be written. */
export const keep = () => ask<string[]>("keep");
export const forget = (place: string) => ask("forget", { place });
export const standing = () => ask<Standing[]>("standing");

export const findFiles = (place: string, letters: string) => ask<Search>("find_files", { place, letters });
export const nameFile = (place: string, path: string) => ask<Found>("name_file", { place, path });
export const projectPicture = (place: string, path: string) => ask<ArrayBuffer>("project_picture", { place, path });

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
