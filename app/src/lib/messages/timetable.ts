// What becomes of the messages that wait for an hour, beat by beat. It has no clock, no disk and no session of its
// own: scripts/messages-go.test.mjs.
import type { Shelf, Waiting } from "./shelf";
import { type Belongs, type NotGone, same, whyNot, type WayNow } from "./when.ts";

export interface Timed extends Waiting {
  /** In milliseconds since 1970, so that a change to summer time sends nothing twice. */
  at: number;
  /** For which conversation, account and way of paying it was set. */
  of: Belongs;
  /** The limit at whose beginning it goes: how long its window is. */
  limit?: { minutes: number | null };
  /** Its hour has come, and it waits for the end of the turn that goes on. */
  turn?: boolean;
  /** Why it did not go. Without it, it waits. */
  why?: NotGone;
}

/** What is asked of the window. */
export interface World {
  now: () => number;
  /** Not by a clock of the page: the browser may slow it down when nobody sees it. */
  rest: (ms: number) => Promise<unknown>;
  there: (session: number) => boolean;
  /** Null when it cannot be read. */
  belongs: (session: number) => Promise<Belongs | null>;
  way: (session: number, text: string) => WayNow;
  /** The program in it is paid, and the user has taken that away from its account. */
  paysOn: (session: number) => boolean;
  /** The program in it asks nobody for anything. */
  allowed: (session: number) => boolean;
  /** The last turn did not end well. */
  endedBadly: (session: number) => boolean;
  stillReached: (one: Timed) => Promise<boolean>;
  /** `{ no }`: it was not taken. */
  give: (session: number, text: string) => Promise<unknown>;
  /** It did not go. */
  stayed: (one: Timed) => void;
  /** The disk refused something. */
  refused: (session: number, why: unknown) => void;
}

const BEAT = 5000;
/** A beat that is late by more is a sleep of the computer. */
const SLEPT = 30_000;
/** The program may still be putting its field on the screen when it says that the turn is over. */
export const AFTER_TURN = 500;

export class Timetable {
  readonly #shelf: Shelf<Timed>;
  readonly #world: World;
  #runs = false;
  /** When the beat that is waited for should come. */
  #due = 0;
  /** How many times the computer has slept, as far as it was seen. */
  #sleeps = 0;
  /** Those that are looked at or given just now. */
  readonly #busy = new Set<number>();

  constructor(shelf: Shelf<Timed>, world: World) {
    this.#shelf = shelf;
    this.#world = world;
  }

  waits = () => [...this.#shelf.all.values()].filter((one) => !one.why && !one.goes);
  #late = () => this.#due > 0 && this.#world.now() - this.#due > SLEPT;
  /** Tells, whenever it is asked, whether the computer has slept since now. */
  watch() {
    const before = this.#sleeps;
    return () => this.#sleeps !== before || this.#late();
  }

  /** The text of a session that is gone goes with it, also of one that did not go. */
  async tidy() {
    for (const { session } of [...this.#shelf.all.values()]) if (!this.#world.there(session)) await this.#shelf.drop(session).catch((e) => this.#world.refused(session, e));
  }

  /** Goes on as long as one waits here, or another waits for the end of a turn. One at a time, whoever asks. */
  async run(others: () => boolean, slept: () => void) {
    if (this.#runs) return;
    this.#runs = true;
    try {
      while (this.waits().length || this.#busy.size || others()) {
        const now = this.#world.now();
        this.#due = Math.min(now + BEAT, ...this.waits().map((one) => one.at).filter((at) => at > now));
        await this.#world.rest(this.#due - now);
        const late = this.#late();
        if (late) {
          this.#sleeps++;
          slept();
        }
        // None waits for another: a program may be slow to take its text.
        for (const one of this.waits()) if (!this.#busy.has(one.session)) void this.#alone(one, late);
      }
    } finally {
      [this.#runs, this.#due] = [false, 0];
    }
  }

  async #alone(one: Timed, late: boolean) {
    this.#busy.add(one.session);
    const slept = this.watch();
    await this.#look(one, () => late || slept())
      .catch((e) => this.#world.refused(one.session, e))
      .finally(() => this.#busy.delete(one.session));
  }

  async #why(one: Timed, slept: () => boolean): Promise<NotGone | "turn" | null> {
    const world = this.#world;
    const [of, reached] = [await world.belongs(one.session), !!one.limit && (await world.stillReached(one))];
    // From here on without a pause: it is asked right before the message goes.
    const why = whyNot(world.way(one.session, one.text), { lateBy: world.now() - one.at, turn: !!one.turn, slept: slept(), other: !!of && !same(one.of, of), paysOn: world.paysOn(one.session), allowed: world.allowed(one.session), endedBadly: world.endedBadly(one.session) });
    return why ?? (!of ? "refused" : reached ? "limit" : null);
  }

  async #look(asked: Timed, slept: () => boolean) {
    const [shelf, world] = [this.#shelf, this.#world];
    // The text of a session that is gone goes with it.
    if (!world.there(asked.session)) return shelf.drop(asked.session);
    const one = await this.#named(asked);
    if (!one || one.at > world.now()) return;
    const why = await this.#why(one, slept);
    if (why === "turn") return void (one.turn || (await shelf.stays(one, { ...one, turn: true })));
    if (why) return this.#stays(one, why);
    if (one.turn) await world.rest(AFTER_TURN);
    let not: NotGone | undefined;
    const last = async () => {
      const why = await this.#why(one, slept);
      if (why && why !== "turn") not = why;
      return why && (why === "turn" ? { turn: true } : { why });
    };
    let wrote = false;
    const give = () => ((wrote = true), world.give(one.session, one.text));
    const sent = await shelf.send(one, give, last).catch(async (e) => {
      if (wrote || not) throw e;
      await this.#stays(one, "unwritten");
    });
    if (sent) await this.#became(sent.gone, sent.became, { ...one, why: "refused" });
    else if (not) world.stayed({ ...one, why: not });
  }

  /** One that was set before its conversation had a number belongs to the first that it gets. */
  async #named(one: Timed): Promise<Timed | null> {
    if (one.of.conversation !== null) return this.#shelf.has(one) ? one : null;
    const of = await this.#world.belongs(one.session);
    if (!of?.conversation || !same(one.of, { ...of, conversation: null })) return this.#shelf.has(one) ? one : null;
    const named = { ...one, of };
    return (await this.#shelf.stays(one, named)) ? named : null;
  }

  async #stays(one: Timed, why: NotGone) {
    const next = { ...one, why };
    const kept = this.#shelf.stays(one, next);
    await kept.finally(() => this.#shelf.has(next) && this.#world.stayed(next));
  }

  async #became(gone: Timed, became: unknown, not: Timed) {
    if (typeof became !== "object") return this.#shelf.done(gone);
    if (await this.#shelf.stays(gone, not)) this.#world.stayed(not);
  }

  /** His press, for one that did not go. By the rules of now. */
  async now(session: number) {
    const one = this.#shelf.all.get(session);
    if (!one?.why) return;
    const sent = await this.#shelf.send(one, () => this.#world.give(session, one.text));
    if (sent) await (typeof sent.became === "object" ? this.#shelf.stays(sent.gone, one) : this.#shelf.done(sent.gone));
  }
}
