// „Започни деня“ in the window: who is in the list, and the starting of the chosen ones, one after another. A start
// is the one of „Продължи“: the view of the session presses it (`room.goesOn` in SessionView.svelte), because only it
// knows what stands in the way. StartPlace.svelte has that view while nobody looks at the session.
import { pasteInto } from "desk-terminal-panel";
import { untrack } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import { shortOfAccount } from "../all-limits";
import type { Project, Session } from "../desk";
import { ending } from "../ending/ending.svelte";
import { lastOf } from "../ending/ending";
import { allLimits } from "../everyLimit.svelte";
import { messages } from "../messages/messages.svelte";
import { LONGEST_TEXT } from "../messages/rules";
import { M } from "../messages/words";
import { paidFrom } from "../paidWords";
import { room } from "../room.svelte";
import { placeOf } from "../terminals";
import { T as OfWindows } from "../windowsLoginWords";
import { number } from "../../../../words/both.ts";
import { type Cannot, cannot, dayOf, isOf, keep, type Kept, lastDay, readKept, tickOf } from "./start-day";
import { B } from "./words";

export type Row = { project: Project; session: Session; at: number; runs: boolean; cannot: Cannot | null };
/** How far a start has come. `why`: with "not" and "not-sent". */
export type Step = { step: keyof typeof B.steps } | { step: "not" | "not-sent"; why: string };

/** „his“: he has started it himself. „late“: it was started and is not ready yet. */
type Pressed = "here" | "his" | "late" | { no: string };

/** The column of the sessions among the three of a project. */
const SESSIONS = 1;
/** In milliseconds. An answer that is later than this is not waited for, and the next one goes. */
const LONGEST = 60_000;
/** After one is there, before the next: a program is at its heaviest just after its start. */
const BETWEEN = 4000;
const LOOK = 200;
const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));

class StartDay {
  #kept = $state.raw<Kept>(readKept(localStorage));
  #now = $state(Date.now());
  /** Whether this is the first opening of a day and he has not taken the line in „Общ преглед“ away. */
  line = $state(false);
  /** Off for each press anew, since a text spends. Without it nothing is sent. */
  withText = $state(false);
  readonly steps = new SvelteMap<number, Step>();
  /** The sessions of the last press. */
  asked = $state.raw<number[]>([]);
  /** The one that is being started now. */
  now = $state<number | null>(null);
  going = $state(false);
  /** Which of them it has come to, from one. */
  at = $state(0);
  #stops = false;

  readonly rows = $derived.by<Row[]>(() =>
    room.projects.flatMap((project) =>
      project.sessions
        .filter((s) => !s.closed && isOf(ending.records.get(s.id), this.#kept.last, this.#now))
        .map((session) => ({
          project,
          session,
          at: lastOf(ending.records.get(session.id)),
          runs: room.takesText(session),
          cannot: cannot({
            conversation: session.conversation,
            allowed: project.allowed.includes(session.profile) && !room.profiles.some((p) => p.id === session.profile && p.offSince !== null),
            folder: !room.missing.has(project.id),
          }),
        })),
    ),
  );
  readonly able = $derived(this.rows.filter(({ runs, cannot }) => !runs && !cannot));
  readonly chosen = $derived(this.able.filter(({ session }) => this.ticked(session)));
  readonly started = $derived(this.asked.filter((id) => !["not", "late", "late-text", "waits", "starts", "asks"].includes(this.steps.get(id)?.step ?? "not")).length);

  /** As he left it. One that is paid for with a key only after he has ticked it himself, while it was paid so: how it
   * is paid can change later. */
  ticked = (session: Session) => this.#kept.ticks[tickOf(session.id, room.pays(session))] ?? !room.pays(session);
  tick(session: Session, on: boolean) {
    this.#keep({ ticks: { ...this.#kept.ticks, [tickOf(session.id, room.pays(session))]: on } });
  }

  get text() {
    return this.#kept.text ?? B.first;
  }
  set text(text: string) {
    this.#keep({ text: text === B.first ? undefined : text });
  }

  #keep(what: Partial<Kept>) {
    this.#kept = { ...this.#kept, ...what };
    keep(localStorage, this.#kept, new Set(room.projects.flatMap((p) => p.sessions.map((s) => s.id))));
  }

  /** What is left for each account that takes part, in the order of the list. With its program: one of Claude and one
   * of Codex can have the same name. */
  readonly left = $derived.by<{ profile: string; account: string; words: string }[]>(() => {
    const accounts = new Map(this.chosen.map(({ session }) => [session.profile, session]));
    return [...accounts].map(([profile]) => {
      const service = room.serviceOf(profile);
      const words = service ? paidFrom(service) : room.isFromWindows(profile) ? OfWindows.pays : shortOfAccount(allLimits.all?.get(profile)?.all ?? [], allLimits.now);
      return { profile, account: room.profileLabel(profile), words: words || B.notKnown };
    });
  });

  fault = () => (!this.withText ? "" : !this.text.trim() ? M.needsText : this.text.length > LONGEST_TEXT ? M.tooLong(number(LONGEST_TEXT)) : "");

  /** A day begins: which one was the last with work is found now, before anybody works in the new one. */
  #begin = async () => {
    await ending.load();
    // Asked again in a minute.
    if (ending.problem) return;
    const now = Date.now();
    this.#now = now;
    if (this.#kept.day === dayOf(now)) return;
    this.#keep({ day: dayOf(now), last: lastDay([...ending.records.values()], now) });
    if (this.going) return;
    this.line = true;
    this.asked = [];
    this.steps.clear();
  };

  /** Once, when the window begins. It can stay open over the night. */
  follow() {
    let begun = false;
    $effect(() => {
      if (begun || !room.ready) return;
      begun = true;
      void untrack(this.#begin);
    });
    $effect(() => {
      const timer = setInterval(() => dayOf(Date.now()) !== this.#kept.day && room.ready && void this.#begin(), 60_000);
      return () => clearInterval(timer);
    });
  }

  /** Only the button calls this. */
  async start() {
    if (this.going || this.fault() || !this.chosen.length) return;
    const [chosen, text] = [this.chosen, this.withText ? this.text : ""];
    [this.going, this.#stops, this.asked] = [true, false, chosen.map(({ session }) => session.id)];
    this.at = 1;
    this.steps.clear();
    for (const id of this.asked) this.steps.set(id, { step: "waits" });
    try {
      for (const [at, { project, session }] of chosen.entries()) {
        if (at) await pause(BETWEEN);
        if (this.#stops) break;
        this.at = at + 1;
        await this.#one(project.id, session.id, text);
      }
    } finally {
      for (const id of this.asked) if (this.steps.get(id)?.step === "waits") this.steps.delete(id);
      this.asked = this.asked.filter((id) => this.steps.has(id));
      [this.now, this.going, this.withText] = [null, false, false];
    }
  }
  /** The one that is on its way is not broken off. */
  stop() {
    this.#stops = true;
  }

  #session = (id: number) => room.projects.flatMap((p) => p.sessions).find((s) => s.id === id);

  async #one(project: number, id: number, text: string) {
    const not = (why: string) => this.steps.set(id, { step: "not", why });
    const runs = () => {
      const session = this.#session(id);
      return !!session && room.takesText(session);
    };
    // He may have closed it or started it himself meanwhile.
    if (!room.isHere(project, id)) return not(B.why.look);
    let became: Pressed = "his";
    if (!runs()) {
      this.steps.set(id, { step: "starts" });
      // Its tab is there to be seen, and not in front of what he does now.
      if (!room.tabs.includes(project)) room.openBehind(project);
      became = await this.#press(id, runs);
      if (typeof became === "object") return not(became.no);
    }
    if (became === "late") return void this.steps.set(id, { step: text ? "late-text" : "late" });
    // What he has started himself he may be using already: a text of ours does not go in between.
    if (became === "his") return void this.steps.set(id, { step: text ? "his" : "runs" });
    this.steps.set(id, { step: text ? "sends" : "runs" });
    if (text) await this.#give(id, text);
  }

  /** The press of „Продължи“, and the program there. */
  async #press(id: number, runs: () => boolean): Promise<Pressed> {
    let told: { go: boolean; why: string } | undefined;
    let over = false;
    const talk = () => room.talks.get(id)?.server;
    /** How the one before it ended stands there for a moment after the press too. */
    const [before, same] = [JSON.stringify(talk()), () => JSON.stringify(talk()) === before];
    let until = Date.now() + LONGEST;
    /** False when it took too long. His own time for an answer is not counted. */
    const waits = async () => {
      await pause(LOOK);
      const asks = room.asksKey.has(id);
      if (asks) until = Date.now() + LONGEST;
      this.steps.set(id, { step: asks ? "asks" : "starts" });
      return Date.now() < until;
    };
    room.goesOn = { session: id, wanted: () => !over, tell: (answer) => (told = answer) };
    this.now = id;
    try {
      while (!told && !runs()) if (!(await waits())) return { no: B.why.late };
      if (!told) return "his";
      if (!told.go) return { no: told.why || (room.seen.get(id)?.say && room.seen.get(id)?.say !== "go-on" ? B.why.account : B.why.look) };
      until = Date.now() + LONGEST;
      let [was, began] = [false, false];
      while (!runs()) {
        const stage = room.terminals.get(id)?.stage;
        const there = !!stage || room.talks.has(id);
        // It was there and has gone: it was not let open, or has ended at once.
        if (stage === "failed" || stage === "ended" || (was && !there)) return { no: B.why.look };
        began ||= talk()?.stage === "starting";
        if ((began || !same()) && ["failed", "ended"].includes(talk()?.stage ?? "")) return { no: B.why.look };
        was ||= there;
        // Its program is on its way, and that is not taken back.
        if (!(await waits())) return "late";
      }
      return "here";
    } finally {
      over = true;
      // Without an answer until now nothing is to start by this press later.
      if (!told) room.takeBack(id);
      this.now = null;
    }
  }

  /** To a conversation it goes. In a terminal that has just begun nobody can know what an Enter would answer, so the
   * text only lies in its field. */
  async #give(id: number, text: string) {
    const not = (why: string) => this.steps.set(id, { step: "not-sent", why });
    const session = this.#session(id);
    if (!session) return not(B.why.look);
    if (session.way === "conversation") {
      const became = await messages.give(session, text, true);
      return typeof became === "object" ? not(became.no) : void this.steps.set(id, { step: became === "put" ? "put" : became === "sent" ? "sent" : "queue" });
    }
    // Before it says that it understands a paste, it would take the text for keys.
    for (const until = Date.now() + LONGEST; Date.now() < until; await pause(LOOK)) {
      const answer = await pasteInto(placeOf(id), text);
      if (answer === "pasted") return void this.steps.set(id, { step: "put" });
      if (answer === "notRunning") return not(B.why.look);
    }
    not(B.why.paste);
  }

  /** Whether he looks at this session himself: then its own view is on the page, and no other may be. */
  isSeen({ project, session }: Pick<Row, "project" | "session">): boolean {
    if (room.current?.id !== project.id) return false;
    if (project.panels.folded[SESSIONS]) return false;
    const place = placeOf(session.id);
    return room.tabOf(project) === place || (room.seesTwo(project) && room.inHalves(project.id, place));
  }
}

export const startDay = new StartDay();
