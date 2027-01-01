// The ready messages of the window: the texts of the user, what waits for the end of a turn, and the way of a
// text into a session. Kept by src-tauri/src/messages.rs. The rules are in rules.ts, the steps in give.ts.
import { invoke } from "@tauri-apps/api/core";
import { pasteInto, pressEnter, touchedAt } from "desk-terminal-panel";
import { tick, untrack } from "svelte";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import { number } from "../../../../words/both.ts";
import { queue as queueClaude, say as sayClaude } from "../../../../panels/claude/src/bridge";
import { queue as queueCodex, say as sayCodex } from "../../../../panels/codex/src/bridge";
import { say as sayOpenCode } from "../../../../panels/opencode/src/bridge";
import type { Project, Session } from "../desk";
import { refusal } from "../hand";
import { markedIn } from "../marked";
import { endOf, ownWord } from "../marks";
import { room } from "../room.svelte";
import { isClaude, isOpenCode, panelOf, waits } from "../talks";
import { placeOf } from "../terminals";
import { giveTo } from "./give";
import { hours } from "./hours.svelte";
import { rest } from "./rest";
import { Shelf, type Waiting } from "./shelf";
import { AFTER_TURN } from "./timetable";
import type { Timed } from "./timetable";
import type { WayNow } from "./when";
import { LONGEST_TEXT, MOST, type Ready, readyOf, type Stand, Untouched, wayOf } from "./rules";
import { M } from "./words";

/** What is marked in this session now, if it is before his eyes. */
function markedOf(session: Session): string {
  const area = document.querySelector<HTMLElement>(`article[data-of="${session.id}"]`);
  return area ? markedIn(area, true) : "";
}

/** A message to a session in a terminal, for the end of its turn. One for a session. */
export interface Held extends Waiting {
  /** Why it did not go by itself. Without it, it still waits. */
  why?: "ended" | "doubt" | "closed" | "slept" | "unwritten" | "lost" | "pays";
}

/** What became of a text for a session. `no` says why it was not taken, in words. */
export type Became = "sent" | "queue" | "held" | "put" | "unclear" | { no: string };

const SAID_FOR = 8000;

/** What Rust says of a file, or what else was thrown. */
type Fault = { kind: "damaged"; file: string } | { kind: "disk"; file: string; words: string } | { kind: "tooLong" };
export function inWords(e: unknown): string {
  const fault = e as Partial<Fault> | null;
  if (fault?.kind === "damaged") return M.faults.damaged(fault.file!);
  if (fault?.kind === "disk") return M.faults.disk(fault.file!, fault.words!);
  if (fault?.kind === "tooLong") return M.faults.tooLong;
  return e instanceof Error ? e.message : String(e);
}

const heldOf = (given: unknown): Held[] =>
  (Array.isArray(given) ? given : [])
    .filter((one: Partial<Held> | null) => typeof one?.session === "number" && typeof one.text === "string")
    // After a closing nothing goes by itself.
    .map(({ session, text, why, goes }: Held) => ({ session, text, why: goes ? "lost" : (why ?? "closed") }));

class Messages {
  /** Null before he has changed anything: then there is the first text, in the language of now. */
  #ready = $state.raw<Ready[] | null>(null);
  ready = $derived<Ready[]>(this.#ready ?? [{ name: M.firstName, text: M.firstText, sends: true }]);
  readonly #shelf = new Shelf<Held>(new SvelteMap(), (list) => (this.broken ? Promise.reject(this.broken) : invoke("keep_waiting_messages", { list })));
  readonly held = this.#shelf.all;
  /** Why what was kept does not open. Nothing is written over it. */
  broken = $state.raw<Fault | Error | null>(null);
  /** What is told over a session, until he takes it away or some seconds have passed. */
  said = new SvelteMap<number, string>();
  /** For whom the list is open: the session that was in front then, whichever comes there later. Empty when
   * there was none. */
  /** `marked`: what was marked in the session when it was opened. After that the dialog has the keyboard, and
   * nothing is marked any more. */
  menu = $state.raw<{ project?: Project; session?: Session; marked?: string } | null>(null);
  /** What he writes on the page and has not saved. It is here also when he looks elsewhere. */
  draft = $state<{ at: number | null; name: string; text: string; sends: boolean } | null>(null);

  /** Are told what became of one that was held. */
  readonly heard: ((session: Session, became: Became | "goes") => void)[] = [];
  #tell = (session: Session, became: Became | "goes") => this.heard.forEach((tell) => tell(session, became));

  readonly #known = new Map<number, Untouched>();

  /** Once, when the window begins. */
  begin() {
    void this.#take(invoke("messages")).catch((e) => (this.broken = e instanceof Error ? e : new Error(String(e))));
    $effect(() => {
      for (const [id] of room.terminals) {
        const own = ownWord(id).own;
        const touched = touchedAt(placeOf(id));
        if (!touched) continue;
        if (!this.#known.has(id)) this.#known.set(id, new Untouched());
        this.#known.get(id)!.hears(own, touched);
      }
    });
    $effect(() => {
      for (const held of this.held.values()) this.#look(held);
    });
    $effect(() => {
      void [room.ready, room.projects];
      hours.follow();
    });
    // The text of a session that is gone goes with it.
    $effect(() => {
      if (!room.ready || !this.held.size) return;
      const there = new Set(room.projects.flatMap((p) => p.sessions).map((s) => s.id));
      for (const id of this.held.keys()) if (!there.has(id)) untrack(() => void this.drop(id));
    });
  }

  async #take(answer: Promise<{ ready: unknown; waiting: unknown; hours: Timed[]; broken: Fault | null }>) {
    const { ready, waiting, hours: timed, broken } = await answer;
    this.#ready = ready === null ? null : readyOf(ready);
    this.held.clear();
    for (const one of heldOf(waiting)) this.held.set(one.session, one);
    // It opens as a list and holds something else: that too is not written over.
    this.broken = broken ?? (ready !== null && !this.#ready ? { kind: "damaged", file: "messages.json" } : null);
    hours.take(timed);
  }

  /** What it throws is said on the page, and the old texts stay. */
  async keep(ready: Ready[]) {
    if (this.broken) throw this.broken;
    await invoke("keep_messages", { list: ready });
    this.#ready = ready;
  }

  putAside = () => this.#take(invoke("put_messages_aside"));

  /** Why this text cannot be kept, or nothing. */
  fault({ name, text }: Pick<Ready, "name" | "text">, isNew: boolean): string {
    if (!name.trim()) return M.needsName;
    if (!text.trim()) return M.needsText;
    if (text.length > LONGEST_TEXT) return M.tooLong(number(LONGEST_TEXT));
    return isNew && this.ready.length >= MOST ? M.full(number(MOST)) : "";
  }

  /** The list for the session in front, or its end: then the keyboard goes back as with Escape. */
  toggle() {
    if (this.menu) return document.querySelector<HTMLDialogElement>("dialog[data-what=messages]")?.close();
    const project = room.current;
    const place = project && room.tabOf(project);
    const session = project && room.tabsOf(project).find((tab) => tab.place === place)?.session;
    this.menu = project && session ? { project, session, marked: markedOf(session) } : {};
  }

  open(project: Project, session: Session) {
    this.menu = { project, session, marked: markedOf(session) };
  }

  /** As it is now: its way may have been changed since it was asked for. */
  #now = (session: Session) => room.projects.flatMap((p) => p.sessions).find((s) => s.id === session.id) ?? session;

  stand(asked: Session): Stand {
    const session = this.#now(asked);
    const [claude, runs] = [isClaude(session), room.takesText(session)];
    if (session.way === "conversation") {
      const talk = room.talks.get(session.id);
      const handed = !!talk && "handed" in talk && talk.handed;
      return { way: "conversation", claude, deaf: isOpenCode(session), runs: runs && !handed, works: !!talk?.turn, waits: waits(talk ?? null) > 0, quiet: false };
    }
    const { own, rests } = ownWord(session.id);
    return { way: "terminal", claude, runs, works: own === "works", waits: own === "waits", quiet: rests && this.#untouched(session.id) };
  }

  /** In its terminal nothing was touched since its program rests. */
  isUntouched = (id: number) => this.#untouched(id);
  #untouched(id: number) {
    const touched = touchedAt(placeOf(id));
    return !!touched && !!this.#known.get(id)?.is(touched);
  }

  /** Into a terminal goes one after the other. */
  readonly #sending = new SvelteSet<number>();

  way(session: Session, text: string, sends: boolean): WayNow {
    const way = wayOf(this.stand(session), text, sends);
    const occupied = way.how !== "no" && (this.#sending.has(session.id) || (way.how === "hold" && this.held.has(session.id)));
    return occupied ? { how: "no", why: "occupied" } : way;
  }

  /** Gives the text to this session, by the way that holds in this moment. What is to be said of it stands
   * over the session. `mark` names it in a conversation, for `outcome` of its panel. */
  async give(asked: Session, text: string, sends: boolean, mark?: string): Promise<Became> {
    const session = this.#now(asked);
    const { id } = session;
    this.hush(id);
    try {
      const way = this.way(session, text, sends);
      if (way.how === "no") return this.#not(id, M.why[way.why]);
      if (way.how === "hold") {
        await this.#hold({ session: id, text });
        return "held";
      }
      if (way.how === "put") return await this.#put(session, text);
      if (session.way === "terminal") return await this.#send(session, text);
      const line = { text, skills: [], files: [] };
      if (isOpenCode(session)) await sayOpenCode(placeOf(id), text, [], [], [], false, mark);
      else if (isClaude(session)) await (way.how === "queue" ? queueClaude(placeOf(id), line, [], mark) : sayClaude(placeOf(id), text, [], [], [], false, mark));
      else await (way.how === "queue" ? queueCodex(placeOf(id), line, [], mark) : sayCodex(placeOf(id), text, [], [], [], false, room.approvesIn(session), mark));
      return way.how === "queue" ? "queue" : "sent";
    } catch (e) {
      return this.#not(id, inWords(e));
    }
  }

  #not(id: number, why: string): Became {
    this.#say(id, why);
    return { no: why };
  }

  async #put(session: Session, text: string): Promise<Became> {
    const answer = await (session.way === "terminal" ? pasteInto : panelOf(session).putInto)(placeOf(session.id), text);
    const no = refusal(answer);
    if (no) return this.#not(session.id, no);
    this.#say(session.id, M.said.put, true);
    return "put";
  }

  async #send(session: Session, text: string): Promise<Became> {
    this.#sending.add(session.id);
    const given = await this.#give(session.id, text).finally(() => this.#sending.delete(session.id));
    if (given === "notRunning") return this.#not(session.id, M.why.off);
    if (given === "notUnderstood") return this.#not(session.id, M.said.notUnderstood);
    if (given !== "sent") this.#say(session.id, M.said[given], given === "put");
    return given;
  }

  #give(id: number, text: string) {
    const place = placeOf(id);
    const known = this.#known.get(id);
    return giveTo(
      {
        paste: (text) => pasteInto(place, text),
        enter: () => pressEnter(place),
        typed: () => touchedAt(place)?.all ?? -1,
        rests: () => ownWord(id).rests,
        // A turn can be over before it is heard that it had begun.
        turn: () => `${known?.turns} ${endOf(id)}`,
        pause: rest,
        now: Date.now,
      },
      text,
    );
  }

  // ---------------------------------------------------------------- for the end of a turn

  /** On the disk before it is seen. */
  async #hold(held: Held) {
    if (this.broken) throw new Error(M.broken(inWords(this.broken)));
    await this.#shelf.set(held.session, () => held);
    hours.goOn();
  }

  async drop(session: number) {
    await this.#shelf.drop(session).catch((e) => this.#say(session, M.notKept(inWords(e))));
  }

  /** Whether one waits for the end of a turn. */
  get holds() {
    return [...this.held.values()].some((one) => !one.why && !one.goes);
  }

  /** The computer has slept: what he meant may have changed. */
  slept() {
    for (const one of this.held.values()) if (!one.why && !one.goes) void this.#stays(one, "slept").catch((e) => this.#say(one.session, M.notKept(inWords(e))));
  }

  #at = (id: number) => room.projects.flatMap((p) => p.sessions).find((s) => s.id === id);
  async #stays(held: Held, why: NonNullable<Held["why"]>) {
    const session = this.#at(held.session);
    if (session) this.#tell(session, { no: M.said[why].replace(/:$/, ".") });
    await this.#shelf.stays(held, { ...held, why });
  }

  readonly #going = new Set<number>();
  /** Looks whether the turn is over, and how. */
  #look(held: Held) {
    const { session: id } = held;
    const { own, rests } = ownWord(id);
    if (held.why || held.goes || own === "works" || own === "waits" || this.#going.has(id)) return;
    this.#going.add(id);
    void untrack(() => this.#goes(held, own, rests))
      .catch((e) => this.#say(id, M.notKept(inWords(e))))
      .finally(() => {
        this.#going.delete(id);
        // What came meanwhile was not looked at.
        const now = this.held.get(id);
        if (now && (now !== held || ownWord(id).own !== own)) this.#look(now);
      });
  }

  async #goes(held: Held, own: ReturnType<typeof ownWord>["own"], rests: boolean) {
    const session = this.#at(held.session);
    // „Open“ is what a program says that was started anew.
    if (!session || own !== "over") return this.#stays(held, own === "failed" ? "ended" : "closed");
    const slept = hours.watch();
    /** Why it stays, nothing when it goes now, and `works` as with what he typed while it worked: then its next end counts. */
    const not = (): NonNullable<Held["why"]> | "works" | null => {
      const now = this.stand(session);
      return slept() ? "slept" : room.paysOn(session) ? "pays" : now.works || now.waits ? "works" : !now.runs ? "closed" : !rests || !now.quiet ? "doubt" : null;
    };
    await rest(AFTER_TURN);
    if (!this.#shelf.has(held)) return;
    const why = not();
    if (why === "works") return;
    if (why) return this.#stays(held, why);
    const last = async () => {
      const why = not();
      return why === "works" ? {} : why && { why };
    };
    let begun = false;
    const give = () => {
      begun = true;
      this.#tell(session, "goes");
      return this.#send(session, held.text);
    };
    const sent = await this.#shelf.send(held, give, last).catch(async (e) => {
      if (!begun) await this.#stays(held, "unwritten");
      throw e;
    });
    if (!sent) return;
    // In the field, or perhaps taken: once more it would be there twice. What is said over it tells.
    if (typeof sent.became === "object") return this.#stays(sent.gone, "closed");
    this.#tell(session, sent.became);
    // He may have gone away meanwhile.
    if (sent.became === "put") this.tell(held.session, M.said.put);
    await this.#shelf.done(sent.gone);
  }

  /** His press, for one that did not go by itself. By the rules as any other. */
  async now(session: Session) {
    const { id } = session;
    const held = this.held.get(id);
    if (!held?.why || held.goes) return;
    try {
      // In the middle of a turn it waits for its end once more.
      if (wayOf(this.stand(session), held.text, true).how === "hold") return await this.#hold({ session: id, text: held.text });
      const sent = await this.#shelf.send(held, () => this.give(session, held.text, true));
      if (sent) await (typeof sent.became === "object" ? this.#shelf.stays(sent.gone, held) : this.#shelf.done(sent.gone));
    } catch (e) {
      this.#say(id, M.notKept(inWords(e)));
    }
  }

  /** After a press on a button that is gone with it: the keyboard would be nowhere, and his Enter with it. */
  async pressed(does: Promise<void> | void) {
    await does;
    await tick();
    if (document.activeElement === document.body) void room.toFrontHalf();
  }

  // ---------------------------------------------------------------- what is told

  readonly #timers = new Map<number, ReturnType<typeof setTimeout>>();
  #say(id: number, words: string, passes = false) {
    this.hush(id);
    this.said.set(id, words);
    if (passes) this.#timers.set(id, setTimeout(() => this.hush(id), SAID_FOR));
  }
  /** Stays until he takes it away. */
  tell = (id: number, words: string) => this.#say(id, words);
  hush(id: number) {
    clearTimeout(this.#timers.get(id));
    this.said.delete(id);
  }
}

export const messages = new Messages();
