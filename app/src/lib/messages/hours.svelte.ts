// The messages that wait for an hour, one for a session. They are on the disk before the page shows them. What
// becomes of them is in timetable.ts.
import { invoke } from "@tauri-apps/api/core";
import { SvelteMap } from "svelte/reactivity";
import type { Project, Session } from "../desk";
import { limitsOf } from "../limits";
import { looksStopped, ownWord } from "../marks";
import { room } from "../room.svelte";
import { inWords, messages } from "./messages.svelte";
import { rest } from "./rest";
import { Shelf } from "./shelf";
import { type Timed, Timetable } from "./timetable";
import { type Belongs, clock, stillReached } from "./when";
import { M } from "./words";


class Hours {
  readonly #shelf = new Shelf<Timed>(new SvelteMap(), (list) => (messages.broken ? Promise.reject(messages.broken) : invoke("keep_hour_messages", { list })));
  /** Set or changed for this one. */
  box = $state.raw<{ project: Project; session: Session; text: string } | null>(null);
  readonly all = this.#shelf.all;
  waits = $derived([...this.all.values()].filter((one) => !one.why && !one.goes));
  #ready = $state(false);

  #where = (id: number) => {
    const project = room.projects.find((p) => p.sessions.some((s) => s.id === id));
    return project && { project, session: project.sessions.find((s) => s.id === id)! };
  };
  #pays = (id: number) => {
    const session = this.#where(id)?.session;
    return !!session && room.pays(session);
  };
  async #belongs(id: number): Promise<Belongs> {
    const of = await invoke<Belongs>("message_belongs", { session: id });
    const session = this.#where(id)?.session;
    return { ...of, payer: session ? room.paidTo(session) : null };
  }
  readonly #table = new Timetable(this.#shelf, {
    now: Date.now,
    rest,
    there: (id) => !!this.#where(id),
    belongs: (id) => this.#belongs(id).catch(() => null),
    way: (id, text) => {
      const session = this.#where(id)?.session;
      return session ? messages.way(session, text, true) : { how: "no", why: "off" };
    },
    paysOn: (id) => {
      const session = this.#where(id)?.session;
      return !!session && room.paysOn(session);
    },
    allowed: (id) => {
      const session = this.#where(id)?.session;
      return !!session && room.allowsAll(session);
    },
    endedBadly: (id) => {
      const last = this.#where(id)?.session.way === "conversation" && room.talks.get(id)?.last;
      return last ? last !== "done" : ownWord(id).own === "failed" || looksStopped(id);
    },
    // The limits are those of the login of the account. What is paid for each use has another one, or none.
    stillReached: async ({ session, limit }) => !this.#pays(session) && stillReached((await limitsOf(session))?.all ?? [], limit!.minutes, Date.now()),
    give: async (id, text) => {
      const session = this.#where(id)?.session;
      if (!session) return { no: "" };
      const became = await messages.give(session, text, true);
      // Nobody may be there to read what passes in some seconds.
      if (became === "put") messages.tell(id, M.said.put);
      return became;
    },
    stayed: (one) => {
      const there = this.#where(one.session);
      if (there) this.#notice(one.session, `${there.project.name}\n${there.session.name}: ${M.hour.notice(clock(one.at))}`);
    },
    refused: (id, e) => messages.tell(id, M.notKept(inWords(e))),
  });

  /** With what stood on the disk, once at the beginning and after a file was put aside. */
  take(given: Timed[]) {
    this.all.clear();
    // Its turn is over with the program that worked on it.
    for (const one of given) this.all.set(one.session, one.goes ? { ...one, goes: false, why: "lost" } : one.turn && !one.why ? { ...one, why: "late" } : one);
    this.#ready = true;
  }

  /** Once the projects are known, and whenever they are others: before that no session is there. */
  follow() {
    if (!room.ready || !this.#ready) return;
    void this.#table.tidy();
    this.goOn();
  }

  /** The clock, for those that wait here and for those that wait for the end of a turn. */
  goOn = () => void this.#table.run(() => messages.holds, () => messages.slept());
  /** Tells, whenever it is asked, whether the computer has slept since now. */
  watch = () => this.#table.watch();

  async set(session: Session, text: string, at: number, limit?: Timed["limit"]) {
    if (!this.#ready) throw messages.broken ?? new Error("");
    await this.#shelf.set(session.id, async () => ({ session: session.id, text, at, of: await this.#belongs(session.id), limit }));
    this.#notice(session.id, null);
    this.goOn();
  }

  async drop(session: number) {
    this.#notice(session, null);
    await this.#shelf.drop(session).catch((e) => messages.tell(session, M.notKept(inWords(e))));
  }

  /** A notice of Windows, by the one switch in „Общ преглед“, or its end. That Windows takes none is said there. */
  #notice = (session: number, words: string | null) => void invoke("message_stays", { session, words }).catch(() => {});

  /** His press, for one that did not go. */
  async now({ id }: Session) {
    await this.#table.now(id).catch((e) => messages.tell(id, M.notKept(inWords(e))));
    if (!this.all.has(id)) this.#notice(id, null);
  }
}

export const hours = new Hours();
