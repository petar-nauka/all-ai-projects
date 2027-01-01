// How a question reaches each of those that were asked, and how its answer comes back: by the turn that this very
// message began, and never by what stands last in the conversation. Nothing is sent twice: before each sending the
// disk has it, and what was on its way when the program ended is only looked for. Needs no page:
// scripts/opinions.test.mjs.
import type { Asked, Opinions, Who, Why } from "../../../../panels/table/src/opinions";

/** What the two bridges answer: `panels/talk/core/src/deeds.rs`. */
export type Stage = "waits" | "held" | "works" | "done" | "interrupted" | "failed" | "limit" | "lost" | "notSent";
export type Outcome = { stage: Stage; answer: string | null };
/** `mark`: by it the answer will be found. Without one he puts the answer in himself, as from a terminal. */
export type Given = { mark: string | null } | { no: string };

/** What a model of Ollama said. `cut`: the end of it is missing. */
export type Said = { answer: string; cut: boolean } | { no: string; why: Why };

/** `c`: whoever compares. */
export type Seat = number | "c";

export interface World {
  look: (id: number) => Promise<Opinions>;
  /** The text for this one, once. */
  ask: (id: number, seat: number) => Promise<string>;
  given: (id: number, seat: number, turn: string | null) => Promise<Opinions>;
  answered: (id: number, seat: number, text: string, cut: boolean) => Promise<Opinions>;
  ended: (id: number, seat: number, why: Why) => Promise<Opinions>;
  /** The text with the answers for this one, once. The three after it are for its answer. */
  /** `mark`: the name of this comparison. What comes of another one is refused. */
  compare: (id: number, by: Who, mark: string) => Promise<string>;
  comparisonGiven: (id: number, mark: string, turn: string | null) => Promise<Opinions>;
  compared: (id: number, mark: string, text: string, cut: boolean) => Promise<Opinions>;
  comparisonEnded: (id: number, mark: string, why: Why) => Promise<Opinions>;
  /** Puts it into the session, with this name for it in a conversation. */
  give: (session: number, text: string, mark: string) => Promise<Given>;
  /** Asks a model, once, and waits for its answer. By `mark` it can be stopped. */
  helper: (id: number, model: string, text: string, mark: string) => Promise<Said>;
  /** What became of the message with this name. `null`: it is not there. */
  outcome: (session: number, mark: string) => Promise<Outcome | null>;
  /** Whether the session is still in the list, not closed. */
  there: (session: number) => boolean;
  /** How it stands now, also after a word that could not be kept. */
  now: (view: Opinions) => void;
  /** Why a session did not take it, in words, or what a command refused with. */
  said: (id: number, seat: Seat, why: unknown) => void;
}

/** By it a bridge finds the message again, after a restart too. */
export const markOf = (id: number, seat: number) => `op-${id}-${seat}`;

/** From whom something is still to come. */
export const isAwaited = ({ state }: Asked) => state === "goes" || state === "asked";

const ENDS: Partial<Record<Stage, Why>> = { interrupted: "stopped", failed: "fault", limit: "limit", lost: "lost", notSent: "notSent" };

/** What to write down of it, if it has ended. */
export function cameOf(outcome: Outcome): { answer: string } | { why: Why } | null {
  // An answer in a turn that was broken off is only a beginning.
  if (outcome.stage === "done") return outcome.answer?.trim() ? { answer: outcome.answer } : { why: "fault" };
  const why = ENDS[outcome.stage];
  return why ? { why } : null;
}

/** Why a helper gave no answer (`NoHelp` in crates/desk-secret-use), in the words of the opinions. */
export function whyOfHelper(why: unknown): Why {
  const [name, facts] = why && typeof why === "object" ? (Object.entries(why)[0] ?? ["", null]) : [String(why), null];
  if (name === "stopped_by_user") return "stopped";
  if (name === "too_much" || name === "plan_low") return "limit";
  if (name === "service") return (facts as { status?: number } | null)?.status === 429 ? "limit" : "fault";
  return name === "over" || !/^[a-z_]+$/.test(name) ? "fault" : "notSent";
}

const words = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** One that is awaited: a seat, or whoever compares. */
interface Awaited {
  id: number;
  seat: Seat;
  /** `null`: a model, by this name. Its answer comes to who has asked it, and nobody can look for it later. */
  session: number | null;
  name: string;
  /** By which it will be found again, and by which a second one of the same is known. */
  mark: string;
  ask: () => Promise<string>;
  given: (turn: string | null) => Promise<Opinions>;
  answered: (text: string, cut: boolean) => Promise<Opinions>;
  ended: (why: Why) => Promise<Opinions>;
}

type Named = Pick<Asked, "session" | "name">;

/** He has gone on without it, or removed the question. */
const isOver = (kind: string | undefined) => kind === "seatEnded" || kind === "noOpinions";

/** The models that are asked now, by their marks: „Спри“ holds however early it comes. */
export class Helping {
  readonly #asks = new Set<string>();
  readonly #stopped = new Set<string>();
  readonly #stop: (mark: string) => Promise<boolean>;
  readonly #pause: number;
  /** `stop`: whether somebody there knew it. */
  constructor(stop: (mark: string) => Promise<boolean>, pause = 100) {
    this.#stop = stop;
    this.#pause = pause;
  }

  /** `null`: stopped before it was asked. */
  async ask<T>(mark: string, how: () => Promise<T>): Promise<T | null> {
    if (this.#stopped.has(mark)) return null;
    this.#asks.add(mark);
    try {
      return await how();
    } finally {
      this.#asks.delete(mark);
    }
  }

  async stop(mark: string) {
    this.#stopped.add(mark);
    // It can be on its way there and not known yet.
    while (this.#asks.has(mark) && !(await this.#stop(mark).catch(() => false))) await new Promise((r) => setTimeout(r, this.#pause));
  }
}

export class Asking {
  readonly #world: World;
  /** On their way in this life of the window, by their marks: until the session has answered nobody looks for them. */
  readonly #goes = new Set<string>();
  /** One look at a time for each question; a second asks for one more after it. */
  readonly #looks = new Map<number, "looks" | "again">();
  #comparisons = 0;
  constructor(world: World) {
    this.#world = world;
  }

  /** To all that still wait, by one press. Each for itself: one that does not take it stops no other. */
  async send(view: Opinions) {
    await Promise.all(view.asked.map((one, seat) => (one.state === "waits" ? this.#one(this.#seat(view.id, seat, one)) : undefined)));
    await this.look(view.id);
  }

  /** The answers, to one that compares them. Each time under another name: he may ask for a second one while the first
   * is still on its way to its end. */
  async compare(id: number, by: Who) {
    const [session, name] = "session" in by ? [by.session, ""] : [null, by.model.name];
    await this.#one(this.#comparison(id, by, { session, name }, `op-${id}-c-${Date.now()}-${++this.#comparisons}`));
    await this.look(id);
  }

  #seat(id: number, seat: number, { session, name }: Named): Awaited {
    const world = this.#world;
    return {
      id,
      seat,
      session,
      name,
      mark: markOf(id, seat),
      ask: () => world.ask(id, seat),
      given: (turn) => world.given(id, seat, turn),
      answered: (text, cut) => world.answered(id, seat, text, cut),
      ended: (why) => world.ended(id, seat, why),
    };
  }

  #comparison(id: number, by: Who, { session, name }: Named, mark: string): Awaited {
    const world = this.#world;
    return {
      id,
      seat: "c",
      session,
      name,
      mark,
      ask: () => world.compare(id, by, mark),
      given: (turn) => world.comparisonGiven(id, mark, turn),
      answered: (text, cut) => world.compared(id, mark, text, cut),
      ended: (why) => world.comparisonEnded(id, mark, why),
    };
  }

  async #one(to: Awaited) {
    const { id, seat, session, name, mark } = to;
    const world = this.#world;
    // A second press while the first is on its way, before the disk has it.
    if (this.#goes.has(mark)) return;
    this.#goes.add(mark);
    try {
      // After an error nothing may be sent: somebody else has sent it, or it could not be written down.
      const text = await to.ask().catch((e) => (world.said(id, seat, e), null));
      if (text === null) return;
      if (session === null) {
        // Only one that is still awaited is paid for. That it was given is no error for one that he has left meanwhile,
        // so the look at it says so.
        if (!(await this.#isAsked(to))) return void (await this.#write(to, () => to.ended("notSent")));
        const said = await world.helper(id, name, text, mark).catch((e): Said => ({ no: words(e), why: "fault" }));
        if ("answer" in said) return void (await this.#take(to, said.answer, said.cut));
        if (await this.#write(to, () => to.ended(said.why))) world.said(id, seat, said.no);
        return;
      }
      const given = await world.give(session, text, mark).catch((e): Given => ({ no: words(e) }));
      if ("no" in given) {
        if (await this.#write(to, () => to.ended("notSent"))) world.said(id, seat, given.no);
      } else await this.#write(to, () => to.given(given.mark));
    } finally {
      this.#goes.delete(mark);
    }
  }

  /** What has become of those that are awaited. When a conversation of one of them has moved, and once at the start. */
  async look(id: number): Promise<void> {
    if (this.#looks.has(id)) return void this.#looks.set(id, "again");
    this.#looks.set(id, "looks");
    try {
      // Removed while one was asked: nobody is awaited any more, and that is no fault.
      const view = await this.#world.look(id).catch((e) => (isOver((e as { kind?: string } | null)?.kind) ? null : Promise.reject(e)));
      if (!view) return;
      this.#world.now(view);
      for (const [seat, one] of view.asked.entries()) {
        if (isAwaited(one)) await this.#seen(this.#seat(id, seat, one), one.state === "asked" && one.turn === null);
      }
      const by = view.comparison?.by;
      if (by && isAwaited(by)) await this.#seen(this.#comparison(id, { session: by.session! }, by, view.comparison!.mark), by.state === "asked" && by.turn === null);
    } finally {
      const again = this.#looks.get(id) === "again";
      this.#looks.delete(id);
      if (again) await this.look(id);
    }
  }

  /** `his`: it went into a terminal, so he puts the answer in or goes on without it. */
  async #seen(one: Awaited, his: boolean) {
    const { id, seat, session, mark } = one;
    const world = this.#world;
    const goes = () => this.#goes.has(mark);
    if (goes()) return;
    // A model that was asked before the program was started anew: nobody hears its answer any more.
    if (session === null || !world.there(session)) return void (await this.#write(one, () => one.ended("lost")));
    if (his) return;
    // What cannot be asked now is asked at the next word of the session.
    const outcome = await world.outcome(session, mark).catch(() => undefined);
    if (outcome === undefined || goes()) return;
    const came = outcome ? cameOf(outcome) : { why: "lost" as const };
    if (!came) return;
    if ("why" in came) return void (await this.#write(one, () => one.ended(came.why)));
    await this.#take(one, came.answer, false);
  }

  async #take(one: Awaited, answer: string, cut: boolean) {
    const { id, seat } = one;
    const taken = await one.answered(answer, cut).then(
      (view) => (this.#world.now(view), true),
      (e) => {
        const { kind } = (e ?? {}) as { kind?: string };
        // He has gone on without it meanwhile: that is no fault.
        if (isOver(kind)) return true;
        this.#world.said(id, seat, e);
        return kind === "kept";
      },
    );
    // Too long, or no text: nobody is to wait for it.
    if (!taken) await this.#write(one, () => one.ended("fault"));
  }

  /** Written down as asked, and the library shows it so, with this very mark. */
  async #isAsked(to: Awaited): Promise<boolean> {
    const { id, seat, mark } = to;
    try {
      const view = await to.given(mark);
      this.#world.now(view);
      const one = seat === "c" ? view.comparison?.by : view.asked[seat];
      return one?.state === "asked" && one.turn === mark;
    } catch (e) {
      if (!isOver((e as { kind?: string })?.kind)) this.#world.said(id, seat, e);
      return false;
    }
  }

  /** What is written down stands also when the disk did not take it: then it is said, and nothing is sent again.
   * False: it has ended meanwhile, by his „Без този отговор“ or in another window. */
  async #write({ id, seat }: Awaited, how: () => Promise<Opinions>): Promise<boolean> {
    try {
      this.#world.now(await how());
    } catch (e) {
      const { kind } = e as { kind?: string };
      if (isOver(kind)) return false;
      this.#world.said(id, seat, e);
    }
    return true;
  }
}
