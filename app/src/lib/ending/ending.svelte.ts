// „Край на деня“ in the window: which sessions are in it, how each stands, and what becomes of the message to
// them. The sending is that of „До няколко сесии“, a second one, so that neither takes the other's place.
import { invoke } from "@tauri-apps/api/core";
import { untrack } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import { outcome as ofClaude } from "../../../../panels/claude/src/bridge";
import { outcome as ofCodex } from "../../../../panels/codex/src/bridge";
import { outcome as ofOpenCode } from "../../../../panels/opencode/src/bridge";
import type { Project, Session } from "../desk";
import { ownWord } from "../marks";
import { isOver, type Step } from "../messages/follow";
import { messages } from "../messages/messages.svelte";
import { Several } from "../messages/several.svelte";
import { M } from "../messages/words";
import { room } from "../room.svelte";
import { isClaude, isOpenCode } from "../talks";
import { placeOf } from "../terminals";
import { type Became, hasRecord, type Kind, kindOf, type Rec, recent, wants, workedToday } from "./ending";

export type Row = { project: Project; session: Session; record?: Rec; kind: Kind; works: boolean };

const BECAME: Partial<Record<Step | NonNullable<Awaited<ReturnType<typeof ofClaude>>>["stage"], Became>> = {
  done: "done", stopped: "stopped", interrupted: "stopped", failed: "failed", limit: "failed", ended: "ended", lost: "ended", notSent: "ended",
};

/** What became of the message with this name in a conversation, or null when nobody knows. */
const became = (session: Session, mark: string) => (isClaude(session) ? ofClaude : isOpenCode(session) ? ofOpenCode : ofCodex)(placeOf(session.id), mark).catch(() => null);

class Ending {
  readonly records = new SvelteMap<number, Rec>();
  problem = $state("");
  /** Whether the line in „Общ преглед“ was taken away. */
  lineOff = $state(false);
  readonly #since = Date.now();
  /** Of the last message to each session: the record with it may not have come back yet. */
  readonly #marks = new Map<number, string | undefined>();

  readonly sending = new Several({
    wants: (session) => wants(this.#kind(session)),
    markOf: (session, at) => `day-${at}-${session.id}`,
    went: (session, at, mark) => {
      this.#marks.set(session.id, mark);
      this.#tell(() => invoke("record_asked", { session: session.id, at, mark }));
    },
    over: (session, step) => this.#tell(() => this.#over(session, BECAME[step] ?? "ended")),
  });

  #works = ({ id, way }: Session) => {
    if (way === "conversation") return !!room.talks.get(id)?.turn;
    const { own } = ownWord(id);
    return own === "works" || own === "waits";
  };
  #kind(session: Session): Kind {
    const { id } = session;
    return kindOf(this.records.get(id), {
      runs: room.takesText(session),
      shut: session.closed,
      works: this.#works(session),
      hears: session.way === "conversation" || (isClaude(session) && ownWord(id).own !== "not-known"),
      step: this.sending.steps.get(id)?.step,
      since: this.#since,
    });
  }

  /** By project, in the order of the window: a row does not move when something becomes of it. */
  readonly rows = $derived.by<Row[]>(() => {
    const isRecent = recent([...this.records.values()], Date.now());
    return room.projects.flatMap((project) =>
      project.sessions
        .filter((s) => (s.closed ? workedToday(this.records.get(s.id)) : room.takesText(s) || isRecent(this.records.get(s.id))))
        .map((session) => ({ project, session, record: this.records.get(session.id), kind: this.#kind(session), works: this.#works(session) })),
    );
  });
  readonly found = $derived(this.rows.filter(({ kind, record }) => hasRecord(kind, record)).length);

  /** In the order in which they happened: that it is over must not come before that it was asked. */
  #told: Promise<unknown> = Promise.resolve();
  #tell(what: () => Promise<unknown>) {
    this.lineOff = false;
    this.#told = this.#told.then(what).then(
      () => (this.problem = ""),
      (e) => (this.problem = String(e)),
    );
  }

  async #over(session: Session, how: Became) {
    const mark = this.#marks.get(session.id);
    // The program of a terminal has told its files to the Rust side.
    const seen = session.way === "conversation" && mark ? await became(session, mark) : null;
    await invoke("record_over", { session: session.id, became: how, wrote: seen?.wrote });
  }

  load = async () => {
    try {
      const all = await invoke<Rec[]>("records");
      this.records.clear();
      for (const one of all) this.records.set(one.session, one);
      this.problem = "";
    } catch (e) {
      this.problem = String(e);
    }
  };

  /** Once, when the window begins. */
  follow() {
    this.sending.follow();
    let begun = false;
    $effect(() => {
      if (begun || !room.ready) return;
      begun = true;
      void untrack(this.load).then(() => this.fromBefore());
    });
  }

  /** Conversations that were asked before the closing: what was kept of them can tell the end. */
  async fromBefore() {
    for (const session of room.projects.flatMap((p) => p.sessions)) {
      const { id } = session;
      const one = this.records.get(id);
      if (session.way !== "conversation" || !one?.mark || one.over) continue;
      const seen = await became(session, one.mark);
      const how = seen && BECAME[seen.stage];
      if (how) await invoke("record_over", { session: id, became: how, wrote: seen.wrote }).catch(() => {});
    }
  }

  /** The text of the user for this, if there is one with its name. */
  begin() {
    if (!this.sending.text.trim()) this.sending.text = messages.ready.find((one) => one.name === M.firstName)?.text ?? M.firstText;
    void this.load();
  }

  /** On its way: it is not asked a second time. */
  going({ id }: Session): boolean {
    const step = this.sending.steps.get(id)?.step;
    return !!step && !isOver(step) && step !== "not" && step !== "put" && step !== "unclear";
  }
}

export const ending = new Ending();
