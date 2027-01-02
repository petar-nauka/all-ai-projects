// The boards in the window: which projects have one on, what stands on each, and the way of an answer to the lead
// session. Nothing goes without a press. By one press alone it goes only where the person approves himself and the
// program saw a session of this project write the text; else „Изпрати“ is needed too.
import { invoke } from "@tauri-apps/api/core";
import { untrack } from "svelte";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import type { Project, Session } from "../desk";
import { ending } from "../ending/ending.svelte";
import { messages } from "../messages/messages.svelte";
import { room } from "../room.svelte";
import { isClaude, isOpenCode } from "../talks";
import { type Fault, type Found, fits, isNow, isSaid, message, needs, type Placed, placed, type Said, signOf, type Told, type What } from "./board";
import { T } from "./words";

/** To take an answer back, in seconds: the owner chose them. */
export const SECONDS = 3;
/** So often a board that is before his eyes is read anew. */
export const AGAIN = 3000;
/** So long „Изпрати“ stands there before it takes a press: one that was meant for a choice, or for „Върни“, is none for
 * it. */
export const STILL = 1000;
/** So long it is said that an answer went. */
const TOLD_FOR = 8000;

export interface Seen {
  /** Null until it is read for the first time. */
  told: Told | null;
  /** The last one that could be read: it stays when the new one cannot. */
  last: Found | null;
}
type Why = "decides" | "unseen" | "file" | "names";
type Became = "sent" | "queue" | "held" | "put" | "unclear";
export interface Going {
  id: number;
  project: number;
  /** The session, and its name at the press. */
  to: number;
  name: string;
  key: string;
  sign: string;
  title: string;
  what: What;
  text: string;
  /** `counts`: it goes by itself at `until`. `asks`: only by „Изпрати“. `changed`: it does not go any more. */
  step: "counts" | "asks" | "goes" | "over" | "changed";
  until: number;
  why: Why | { no: string } | null;
  /** „Изпрати“ takes a press. */
  ripe?: boolean;
  became?: Became;
}

/** Who gets what is pressed: the lead session, or the only one that is open. The file never chooses it. */
export function leadOf(project: Project): Session | null {
  const open = project.sessions.filter((s) => !s.closed);
  const lead = project.sessions.find((s) => s.lead);
  if (lead) return lead.closed ? null : lead;
  return open.length === 1 ? open[0]! : null;
}

/** Whether it is known that in this session the person allows each thing himself. */
function asksHim(session: Session): boolean {
  const talk = room.talks.get(session.id);
  if (session.way !== "conversation" || isOpenCode(session) || !talk) return false;
  if (isClaude(session)) return "who" in talk && talk.who === "person";
  // Codex says it only when it is another.
  return !("approves" in talk) || !talk.approves || talk.approves === "person";
}

class Boards {
  readonly on = new SvelteSet<number>();
  /** Until it is known which are on, nothing is said of any. */
  ready = $state(false);
  readonly seen = new SvelteMap<number, Seen>();
  readonly said = new SvelteMap<number, Said>();
  readonly passed = new SvelteMap<number, ReadonlySet<string>>();
  readonly chosen = new SvelteMap<number, string>();
  /** His own words for a task, by the project and the task: they stay when the board is read anew. */
  readonly words = new SvelteMap<string, string>();
  going = $state.raw<readonly Going[]>([]);
  /** Turns of the lead session since the board was written. */
  readonly turns = new SvelteMap<number, number>();
  problem = $state("");

  /** Files on other computers that he has said may be read, as the board names them. Until the window ends. */
  readonly #far = new Map<number, string[]>();
  readonly #asked = new Map<number, number>();
  readonly #last = new Map<number, { mark: string; written: number | null; began: number | null }>();
  /** Reads that have not come back, and the boards that are to be read once more after them. */
  readonly #reads = new Map<number, number>();
  readonly #after = new Set<number>();
  #number = 0;

  /** Once, when the window begins. */
  follow() {
    void this.load();
    $effect(() => {
      for (const project of room.projects) {
        if (!this.on.has(project.id)) continue;
        const [found, lead] = [this.seen.get(project.id)?.last, leadOf(project)];
        const began = (lead && ending.records.get(lead.id)?.began) ?? null;
        if (found) untrack(() => this.#turn(project.id, found, began));
      }
    });
  }

  load = async () => {
    try {
      const on = await invoke<number[]>("boards");
      for (const id of this.on) if (!on.includes(id)) this.on.delete(id);
      for (const id of on) this.on.add(id);
      this.ready = true;
      await Promise.all(on.map(this.look));
    } catch (e) {
      this.problem = String(e);
    }
  };

  /** A turn of a session has begun or ended: what stands on the boards may be another. */
  hear = () => {
    for (const id of this.on) {
      // What is being read now may be from before it.
      if (this.#reads.get(id)) this.#after.add(id);
      else void this.look(id);
    }
  };

  #turn(project: number, found: Found, began: number | null) {
    const was = this.#last.get(project);
    this.#last.set(project, { mark: found.mark, written: found.written, began });
    // Also when only the hour is another: the session has looked, and all is still true.
    if (was?.mark !== found.mark || was.written !== found.written) this.turns.set(project, 0);
    const isNew = began !== null && began !== was?.began && began > (found.written ?? Infinity);
    if (isNew) this.turns.set(project, (this.turns.get(project) ?? 0) + 1);
  }

  async turn(project: number, on: boolean) {
    try {
      await invoke("turn_board", { project, on });
      this.problem = "";
      if (!on) {
        this.on.delete(project);
        this.seen.delete(project);
        // What he has pressed and has not gone yet was for a board that he no longer wants.
        this.going = this.going.filter((one) => one.project !== project || one.step === "goes");
        return;
      }
      this.on.add(project);
      await this.look(project);
    } catch (e) {
      this.problem = String(e);
    }
  }

  /** From time to time. Not while one is on its way: on a slow disk they would pile up, and each would put aside the
   * one before it. */
  glance = (project: number) => {
    if (!this.#reads.get(project)) void this.look(project);
  };

  /** Reads it. Of two that are asked for, only the later one counts. */
  look = async (project: number): Promise<Told | null> => {
    this.#reads.set(project, (this.#reads.get(project) ?? 0) + 1);
    const told = await this.#read(project);
    const left = this.#reads.get(project)! - 1;
    this.#reads.set(project, left);
    if (!left && this.#after.delete(project) && this.on.has(project)) void this.look(project);
    return told;
  };
  async #read(project: number): Promise<Told | null> {
    const number = (this.#asked.get(project) ?? 0) + 1;
    this.#asked.set(project, number);
    const told = await invoke<Told | null>("board", { project, far: this.#far.get(project) ?? [] }).catch((): Told => ({ found: null, fault: { kind: "busy" }, ours: false }));
    if (!told || this.#asked.get(project) !== number || !this.on.has(project)) return told;
    const was = this.seen.get(project);
    if (!was || JSON.stringify(was.told) !== JSON.stringify(told)) {
      // A file that is gone is no damaged one: then there is no board.
      this.seen.set(project, { told, last: told.found ?? (told.fault ? (was?.last ?? null) : null) });
    }
    return told;
  }

  readFar(project: number, file: string) {
    this.#far.set(project, [...(this.#far.get(project) ?? []), file]);
    return this.look(project);
  }

  saidOf = (project: number): Said => this.said.get(project) ?? new Map();
  /** How many wait for him today, for the button and for „Общ преглед“. */
  waits(project: number): number {
    const found = this.on.has(project) ? this.seen.get(project)?.last : null;
    return found ? placed(found.board).filter((one) => isNow(one) && !isSaid(this.saidOf(project), one)).length : 0;
  }

  pass(project: number, key: string, all: Placed[]) {
    const open = all.filter((one) => isNow(one) && !isSaid(this.saidOf(project), one) && one.key !== key);
    const passed = new Set(this.passed.get(project)).add(key);
    // The round is over: all but this one come again.
    this.passed.set(project, open.every((one) => passed.has(one.key)) ? new Set([key]) : passed);
    this.chosen.delete(project);
  }

  // ---------------------------------------------------------------- an answer on its way

  /** Whether one press is enough, and if not, why. */
  #why(session: Session, ours: boolean, title: string, what: What): Why | null {
    if (!asksHim(session)) return "decides";
    return ours ? needs(title, what) : "unseen";
  }
  /** One press is one answer: while one for this very text is on its way, a second is none. The same question too. */
  #goes(project: number, one: Placed, what: What): Going | undefined {
    const same = (other: What) => (what.kind === "ask" ? other.kind === "ask" && other.text === what.text : other.kind !== "ask");
    return this.going.find((g) => g.project === project && g.key === one.key && g.sign === signOf(one.task) && g.step !== "changed" && same(g.what));
  }

  /** Null: it is on its way. Else why nothing of it goes. */
  press(project: Project, one: Placed, what: What): string | null {
    const session = leadOf(project);
    // The buttons of an old board send nothing.
    const told = this.seen.get(project.id)?.told;
    const { title } = one.task;
    if (!session) return T.why.nobody;
    if (!told?.found) return T.faults.busy;
    if (!fits(title, what)) return T.tooLong;
    const other = this.#goes(project.id, one, what);
    if (other) return other.step === "goes" || other.step === "over" ? T.why.gone : T.why.another;
    const why = this.#why(session, told.ours, title, what);
    const going: Going = {
      id: ++this.#number, project: project.id, to: session.id, name: session.name, key: one.key, sign: signOf(one.task),
      title, what, text: message(title, what), step: why ? "asks" : "counts", until: Date.now() + SECONDS * 1000, why,
    };
    this.going = [...this.going, going];
    if (what.kind !== "ask") this.#mark(going, what.kind);
    // The next one comes up. After a question this one stays, for its answer.
    if (what.kind !== "ask") this.chosen.delete(project.id);
    if (why) this.#ripens(going.id);
    else setTimeout(() => void this.#over(going.id), SECONDS * 1000);
    return null;
  }

  #mark({ project, key, sign }: Going, what: "done" | "answer" | null) {
    const said = new Map(this.saidOf(project));
    if (what) said.set(key, { sign, what, at: Date.now() });
    else if (said.get(key)?.sign === sign) said.delete(key);
    this.said.set(project, said);
  }
  #change(id: number, to: Partial<Going>) {
    this.going = this.going.map((one) => (one.id === id ? { ...one, ...to } : one));
  }
  #asks(id: number, why: Going["why"]) {
    this.#change(id, { step: "asks", why, ripe: false });
    this.#ripens(id);
  }
  #ripens(id: number) {
    setTimeout(() => this.#at(id)?.step === "asks" && this.#change(id, { ripe: true }), STILL);
  }
  #at = (id: number) => this.going.find((one) => one.id === id);

  /** „Върни“ and „Отказ“. What goes already is not taken back. */
  takeBack(id: number) {
    const one = this.#at(id);
    if (!one || one.step === "goes") return;
    if (one.step === "counts" || one.step === "asks") {
      this.#mark(one, null);
      // It is before his eyes again.
      if (one.what.kind !== "ask") this.chosen.set(one.project, one.key);
    }
    this.going = this.going.filter((other) => other.id !== id);
  }

  async #over(id: number) {
    const one = this.#at(id);
    if (one?.step !== "counts") return;
    const session = this.#session(one);
    // While it counted, another may have begun to approve.
    const ours = !!this.seen.get(one.project)?.told?.ours;
    const why = session ? this.#why(session, ours, one.title, one.what) : "decides";
    if (why) return this.#asks(id, why);
    await this.#go(one, false);
  }
  /** „Изпрати“. */
  async send(id: number) {
    const one = this.#at(id);
    if (one?.step === "asks" && one.ripe) await this.#go(one, true);
  }

  #session(one: Going): Session | null {
    const project = room.projects.find((p) => p.id === one.project);
    const lead = project && leadOf(project);
    return lead?.id === one.to ? lead : null;
  }

  async #go(one: Going, pressed: boolean) {
    this.#change(one.id, { step: "goes" });
    const not = (no: string) => this.#asks(one.id, { no });
    // What he saw has to be what stands there now.
    const told = await this.look(one.project);
    const now = told?.found && placed(told.found.board).find((other) => other.key === one.key);
    if (told?.fault?.kind === "busy") return not(T.faults.busy);
    if (!now || signOf(now.task) !== one.sign) {
      this.#mark(one, null);
      return this.#change(one.id, { step: "changed" });
    }
    const session = this.#session(one);
    if (!session) return not(T.why.nobody);
    const why = pressed ? null : this.#why(session, told!.ours, one.title, one.what);
    if (why) return this.#asks(one.id, why);
    const became = await messages.give(session, one.text, true, `board-${Date.now()}-${one.id}`);
    if (typeof became === "object") return not(became.no);
    this.#change(one.id, { step: "over", became });
    setTimeout(() => (this.going = this.going.filter((other) => other.id !== one.id)), TOLD_FOR);
  }
}

export const boards = new Boards();

export const faultWords = (fault: Fault): string => (fault.kind === "broken" ? T.faults.broken(fault.line) : T.faults[fault.kind]);
