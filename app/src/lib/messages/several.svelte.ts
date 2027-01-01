// One text to several sessions, and how far each has come. It lives as long as the window: the box can be
// closed meanwhile, and a line in „Общ преглед“ stays.
import { SvelteMap } from "svelte/reactivity";
import { untrack } from "svelte";
import type { Project, Session } from "../desk";
import { endOf, looksStopped, ownWord } from "../marks";
import { room } from "../room.svelte";
import { waits } from "../talks";
import { type Followed, inTalk, inTerminal, isLast, isOver, type Step } from "./follow";
import { type Became, messages } from "./messages.svelte";
import { LONGEST_TEXT } from "./rules";
import { M } from "./words";
import { number } from "../../../../words/both.ts";

export type Asked = { project: Project; session: Session };

/** After the end of a turn the queue lets its message go at once. */
const QUEUE_GOES = 4000;

/** What „Край на деня“ has besides: `lib/ending/ending.svelte.ts`. */
export interface Besides {
  /** Whether this session has a tick by itself. */
  wants?: (session: Session) => boolean;
  /** How the message to this session is named in a conversation. */
  markOf?: (session: Session, at: number) => string;
  /** It has gone, at that hour. Once for each sending, and before `over`. */
  went?: (session: Session, at: number, mark?: string) => void;
  /** Its turn is over. */
  over?: (session: Session, step: Step) => void;
}

export class Several {
  readonly #more: Besides;
  constructor(more: Besides = {}) {
    this.#more = more;
  }
  open = $state(false);
  text = $state("");
  /** What he has ticked or unticked himself. */
  readonly #picked = new SvelteMap<number, boolean>();
  /** The sessions of the last sending, in their order, with their names of then. */
  sent = $state.raw<Asked[]>([]);
  readonly steps = new SvelteMap<number, Followed>();

  /** All whose program runs. */
  all = $derived<Asked[]>(
    room.projects.flatMap((project) =>
      project.sessions.filter((s) => !s.closed && room.takesText(s)).map((session) => ({ project, session })),
    ),
  );
  chosen = $derived(this.all.filter(({ session }) => this.ticked(session)));

  way = (session: Session) => messages.way(session, this.text || "…", true);
  /** By itself only what takes it without him, and costs nothing beside his subscription. */
  ticked(session: Session): boolean {
    const { how } = this.way(session);
    if (how === "no" || (how === "put" && this.asks(session))) return false;
    return this.#picked.get(session.id) ?? (how !== "put" && !room.pays(session) && (this.#more.wants?.(session) ?? true));
  }
  /** It waits for him: then there is no tick to give. */
  asks(session: Session): boolean {
    const way = this.way(session);
    return "why" in way && way.why === "asks";
  }
  tick = (session: Session, on: boolean) => this.#picked.set(session.id, on);

  /** With this text, or with what is still going on. */
  begin(text: string) {
    if (!this.sent.length) this.anew(text);
    this.open = true;
  }
  /** Lets the last sending go. What was sent stays sent. */
  anew(text = this.text) {
    this.sent = [];
    this.steps.clear();
    this.#picked.clear();
    this.text = text;
  }

  fault = () => (!this.text.trim() ? M.needsText : this.text.length > LONGEST_TEXT ? M.tooLong(number(LONGEST_TEXT)) : "");

  /** Each for itself: one that does not take it stops no other. */
  send() {
    if (this.fault() || !this.chosen.length) return;
    const [text, chosen, at] = [this.text, this.chosen, Date.now()];
    const now = new Set(chosen.map(({ session }) => session.id));
    // Those of an earlier sending may still be on their way.
    this.sent = [...this.sent.filter(({ session }) => !now.has(session.id)), ...chosen];
    this.#picked.clear();
    for (const { session } of chosen) {
      const { how } = this.way(session);
      const mark = session.way === "conversation" ? this.#more.markOf?.(session, at) : undefined;
      this.#goes.set(session.id, { at, mark });
      this.steps.set(session.id, { step: how === "queue" || how === "hold" ? "waiting" : "given", was: this.#was(session) });
      void messages.give(session, text, true, mark).then((became) => this.#became(session, became));
    }
  }

  /** Of those that have not gone yet, as far as is known: since when it may be on its way. */
  readonly #goes = new Map<number, { at: number; mark?: string }>();
  #set(session: Session, next: Followed, sent = false) {
    const [was, goes] = [this.steps.get(session.id)?.step, this.#goes.get(session.id)];
    this.steps.set(session.id, next);
    if (goes && (sent || next.step === "works" || next.step === "asks" || isOver(next.step))) {
      this.#goes.delete(session.id);
      // From the queue of a conversation it goes when its turn begins.
      this.#more.went?.(session, was === "waiting" && session.way === "conversation" ? Date.now() : goes.at, goes.mark);
    }
    if (isOver(next.step)) this.#more.over?.(session, next.step);
  }

  #was = ({ id, way }: Session) => (way === "conversation" ? (room.talks.get(id)?.turn ?? null) : endOf(id));

  #became(session: Session, became: Became) {
    const { id } = session;
    const now = this.steps.get(id);
    if (!now || isLast(now.step)) return;
    if (typeof became === "object") this.steps.set(id, { step: "not", why: became.no });
    // Its turn may have been heard before this answer.
    else if (became === "sent") this.#set(session, now.step === "waiting" ? { ...now, step: "given" } : now, true);
    else if (became === "queue" || became === "held") this.steps.set(id, { ...now, step: "waiting" });
    else this.steps.set(id, { step: became });
  }

  /** Once, when the window begins. */
  follow() {
    messages.heard.push((session, became) => {
      const now = this.steps.get(session.id);
      if (became !== "goes") return this.#became(session, became);
      if (now?.step !== "waiting") return;
      // The turn that it waited for is over: from here on another end is its own.
      this.steps.set(session.id, { ...now, was: endOf(session.id) });
      const goes = this.#goes.get(session.id);
      if (goes) goes.at = Date.now();
    });
    $effect(() => {
      for (const { session } of this.sent) {
        const { id, way } = session;
        const now = this.steps.get(id);
        if (!now || isLast(now.step)) continue;
        const talk = way === "conversation" ? room.talks.get(id) : undefined;
        const heard = { own: ownWord(id).own, stopped: looksStopped(id), end: endOf(id) };
        const next = way === "conversation"
          ? inTalk(now, { alive: talk?.server.stage === "alive", turn: talk?.turn ?? null, waits: waits(talk ?? null) > 0, last: talk?.last ?? null }, M.notGone)
          : inTerminal(now, heard);
        if (next !== now) untrack(() => this.#set(session, next));
        if (way === "conversation" && next.step === "waiting" && !talk?.turn) this.#late(id);
      }
    });
  }

  readonly #lates = new Set<number>();
  /** Taken off the queue by him, it would count his next message as this one. */
  #late(id: number) {
    if (this.#lates.has(id)) return;
    this.#lates.add(id);
    setTimeout(() => {
      this.#lates.delete(id);
      const now = this.steps.get(id);
      if (now?.step === "waiting" && !room.talks.get(id)?.turn) this.steps.set(id, { step: "not", why: M.notGone });
    }, QUEUE_GOES);
  }

  count = (...steps: Followed["step"][]) => this.sent.filter(({ session }) => steps.includes(this.steps.get(session.id)?.step ?? "given")).length;
}

export const several = new Several();
