// Where the user is among the tables of each project, and what the window gives to the panel.
import type { Snippet } from "svelte";
import { Keeper } from "./keep";
import type { Opinions, Who, Price } from "./opinions";
import { type Stand, troubleWords, W } from "./words";

/** What the window does for the panel. Each refuses with an `Error` whose words are for the user.
 * What may be left out leaves out only its own part of the page. */
export type Host = {
  /** Puts the text into the session as a paste, without Enter. `waits` says, when it is there,
   * whether the user still waits for it at the question: only then the session comes to the front. */
  handOver: (what: { session: number; text: string; waits: () => boolean }) => Promise<void>;
  /** The last answer of a session, to be put on the table by a press. Without it, or with `null`,
   * the field is empty and the user pastes the answer himself. */
  answerOf?: (session: number) => Promise<string | null>;
  /** Whether the session is a conversation, which has a last answer. Such a seat can answer there
   * also when it may write files. */
  talks?: (session: number) => boolean;
  /** Shows the session. Without it there is no button. */
  go?: (session: number) => void;
  /** What the session does now, for whether it can get a turn. Read in the page, so that the page
   * follows it. */
  stands?: (session: number) => Stand | null;
  /** How the window says that elsewhere: its sign, its words and since when. */
  mark?: Snippet<[number]>;
  /** Independent opinions. Without it the page has only tables. */
  opinions?: OpinionsHost;
  /** What `keep` got last for this project, asked once in the life of the page. */
  kept?: (project: number) => Promise<Kept | null>;
  /** Keeps it over a restart. It holds what he has typed and not put on a table. */
  keep?: (project: number, what: Kept) => Promise<void>;
};

/** What only the window can do for independent opinions: it knows the sessions, sends to them and hears when a
 * turn has ended. */
export type OpinionsHost = {
  /** How a question stands. Read in the page, so that the page follows it. */
  view: (id: number) => Opinions | undefined;
  /** What a command of the page has changed. */
  now: (view: Opinions) => void;
  /** Why a seat did not take it, or what was not kept. `c`: the one that compares. */
  why: (id: number, seat: number | "c") => string | undefined;
  /** Sends the question to all of them. Gives its number. */
  begin: (project: number, question: string, whom: Who[]) => Promise<number>;
  look: (id: number) => Promise<void>;
  compare: (id: number, by: Who) => Promise<void>;
  /** Ends a model that is still asked, or was just about to be: one that answers, or a comparison by its mark. */
  stop: (id: number, seat: number | { mark: string }) => void;
  /** The models that he has ticked for the project and that can be asked. */
  models: (project: number) => Promise<string[]>;
  /** The most that this text costs with one of them, in words. */
  price: (project: number, model: string, text: string) => Promise<Price>;
  /** Whether a session can be asked now. `no`: why not. `himself`: he puts its answer in. */
  way: (session: number) => { no: string | null; himself: boolean; pays: boolean };
};

/** Where he is in a project, and what is typed and not put on a table. */
export type Kept = { file: string | null; /** The question that several were asked, when one is open. */ asked: number | null; making: boolean; /** A new question is for independent opinions. */ alone: boolean; /** The models that are to be asked. */ models: string[]; chosen: number[]; question: string; line: string };

/** Between the last letter and the writing. */
const PAUSE = 400;

/** What he has written and not yet put on a table is kept while the panel is not on the page. */
class Place {
  file = $state<string | null>(null);
  asked = $state<number | null>(null);
  making = $state(false);
  alone = $state(false);
  models = $state<string[]>([]);
  question = $state("");
  chosen = $state.raw<number[]>([]);
  line = $state("");
  /** What was kept is here, or there is nothing. Before that nothing is written over it. */
  ready = $state(false);
  problem = $state("");
  #asked = false;
  /** Nothing before it is known what is on the disk, and nothing over what could not be read. */
  #keeper: Keeper | undefined;

  get #now() {
    const { file, asked, making, alone, models, chosen, question, line } = this;
    return JSON.stringify({ file, asked, making, alone, models, chosen, question, line } satisfies Kept);
  }

  async begin(kept?: () => Promise<Kept | null>) {
    if (this.#asked) return;
    this.#asked = true;
    try {
      Object.assign(this, await kept?.());
      this.#keeper = new Keeper(PAUSE, this.#now);
    } catch (why) {
      this.problem = W.keptUnread(troubleWords(why));
    }
    this.ready = true;
    if (this.#wanted) this.newOpinions();
  }

  #wanted = false;
  /** To a new question for independent opinions. What is typed stays. When it is not known yet what was kept,
   * this comes after it. */
  newOpinions() {
    this.#wanted = !this.ready;
    if (this.ready) Object.assign(this, { file: null, asked: null, making: true, alone: true });
  }

  keep(keep: (what: Kept) => Promise<void>) {
    const now = this.#now;
    this.#keeper?.told(now, (what) => keep(JSON.parse(what)), (why) => (this.problem = why && W.notKept(why)));
  }

  /** At once, for a window that is about to close. Gives why it could not. */
  settled = async () => (await this.#keeper?.settled()) ?? "";
}
const places = new Map<number, Place>();
export function placeOf(project: number): Place {
  let place = places.get(project);
  if (!place) places.set(project, (place = new Place()));
  return place;
}
export const newOpinions = (project: number) => placeOf(project).newOpinions();

/** Writes what waits to be written, for a window that is about to close. Gives the projects of
 * which it could not. */
export async function keepTables(): Promise<number[]> {
  const all = await Promise.all([...places].map(async ([project, place]) => ((await place.settled()) ? [project] : [])));
  return all.flat();
}
