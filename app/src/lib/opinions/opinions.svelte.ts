// Independent opinions in the window: whom a question goes to, and what each conversation has answered. The rules
// are in asking.ts, the kept questions in crates/desk-table.
import { untrack } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import { outcome as outcomeOfClaude } from "../../../../panels/claude/src/bridge";
import { outcome as outcomeOfCodex } from "../../../../panels/codex/src/bridge";
import { outcome as outcomeOfOpenCode } from "../../../../panels/opencode/src/bridge";
import { beginOpinions, listOf, of, type Opinions, type Price, type Who } from "../../../../panels/table/src/opinions";
import { troubleWords } from "../../../../panels/table/src/words";
import { askHelper, helpers, lookAtTask, stopOwnTask } from "../../../../panels/secret-use/src/helperBridge";
import { cost, H, ownRefused } from "../../../../panels/secret-use/src/helperWords";
import type { Session } from "../desk";
import { messages } from "../messages/messages.svelte";
import { room } from "../room.svelte";
import { isClaude, isOpenCode } from "../talks";
import { placeOf } from "../terminals";
import { Asking, type Given, Helping, isAwaited, markOf, type Said, type Seat, whyOfHelper } from "./asking";

/** All from whom something is still to come. */
const awaited = ({ asked, comparison }: Opinions) => [...asked, ...(comparison ? [comparison.by] : [])].filter(isAwaited);

class OpinionsHere {
  /** Those that he has open, and those that still wait for somebody. */
  readonly views = new SvelteMap<number, Opinions>();
  /** Why somebody did not take it, or what was not kept: by the question and the seat. */
  readonly said = new SvelteMap<string, string>();

  readonly #helping = new Helping(stopOwnTask);

  #session = (id: number): Session | undefined => room.projects.flatMap((p) => p.sessions).find((s) => s.id === id && !s.closed);

  readonly asking = new Asking({
    look: (id) => of(id).look(),
    ask: (id, seat) => of(id).ask(seat),
    given: (id, seat, turn) => of(id).given(seat, turn),
    answered: (id, seat, text, cut) => of(id).answered(seat, text, cut),
    ended: (id, seat, why) => of(id).ended(seat, why),
    compare: (id, by, mark) => of(id).compare(by, mark),
    comparisonGiven: (id, mark, turn) => of(id).comparisonGiven(mark, turn),
    compared: (id, mark, text, cut) => of(id).compared(mark, text, cut),
    comparisonEnded: (id, mark, why) => of(id).comparisonEnded(mark, why),
    give: (session, text, mark) => this.#give(session, text, mark),
    helper: (id, model, text, mark) => this.#helper(id, model, text, mark),
    outcome: async (id, mark) => {
      const session = this.#session(id);
      if (!session) return null;
      return (isClaude(session) ? outcomeOfClaude : isOpenCode(session) ? outcomeOfOpenCode : outcomeOfCodex)(placeOf(id), mark);
    },
    there: (id) => !!this.#session(id),
    now: (view) => this.now(view),
    said: (id, seat, why) => void this.said.set(`${id}-${seat}`, typeof why === "string" ? why : troubleWords(why)),
  });

  /** How one stands now. The same again is no news, or each look would ask for the next one. */
  now(view: Opinions) {
    if (JSON.stringify(this.views.get(view.id)) !== JSON.stringify(view)) this.views.set(view.id, view);
  }

  why = (id: number, seat: Seat) => this.said.get(`${id}-${seat}`);

  async #give(id: number, text: string, mark: string): Promise<Given> {
    const session = this.#session(id);
    if (!session) return { no: troubleWords({ kind: "noSession" }) };
    const became = await messages.give(session, text, true, mark);
    if (typeof became === "object") return became;
    // What only stands in the field, or went into a terminal, has no name: he puts the answer in.
    return { mark: session.way === "conversation" && (became === "sent" || became === "queue") ? mark : null };
  }

  #task(project: number, model: string, task: string) {
    const own = room.projects.find((one) => one.id === project);
    if (!own) throw new Error(troubleWords({ kind: "noSession" }));
    return { project: { number: project, folder: own.folder }, projectName: own.name, model, task };
  }

  async #helper(id: number, model: string, text: string, name: string): Promise<Said> {
    try {
      const came = await this.#helping.ask(name, async () => askHelper({ ...this.#task(this.views.get(id)!.project, model, text), name }));
      return came ? { answer: came.text, cut: came.end.how !== "whole" } : { no: "", why: "stopped" };
    } catch (why) {
      return { no: ownRefused(why), why: whyOfHelper(why) };
    }
  }

  /** The models that he has ticked for this project, when there is a key and a most for a day. */
  models = async (project: number): Promise<string[]> => {
    const own = room.projects.find((one) => one.id === project);
    if (!own) return [];
    const { choice, keys, day } = await helpers({ number: project, folder: own.folder }, 0);
    return day !== null && keys.some((one) => one.number === choice.key) ? choice.models : [];
  };

  /** The most that this text can cost. Nothing is sent. */
  price = async (project: number, model: string, text: string): Promise<Price> => {
    try {
      const { worst, left, unseen } = await lookAtTask(this.#task(project, model, text));
      return worst > left ? { no: H.ask.tooMuch } : { most: cost(worst), more: unseen ? H.ask.unseen : undefined };
    } catch (why) {
      return { no: ownRefused(why) };
    }
  };

  /** What a model of this question does now is not paid any further. A session is not stopped. */
  stop = (id: number, seat: number | { mark: string }) => void this.#helping.stop(typeof seat === "number" ? markOf(id, seat) : seat.mark);

  /** His press on „Попитай“. */
  async begin(project: number, question: string, whom: Who[]): Promise<number> {
    const view = await beginOpinions(project, question, whom);
    this.views.set(view.id, view);
    void this.asking.send(view);
    return view.id;
  }

  /** The answers to one that compares them, at his press. */
  async compare(id: number, by: Who) {
    this.said.delete(`${id}-c`);
    await this.asking.compare(id, by);
  }

  /** What ended while the program was closed. */
  async #again(project: number) {
    const [rows] = await listOf(project);
    for (const { id, open } of rows) if (!open) await this.asking.look(id).catch(() => {});
  }

  /** Once, when the window begins. */
  follow() {
    let begun = false;
    $effect(() => {
      if (begun || !room.ready) return;
      begun = true;
      untrack(() => room.projects.forEach(({ id }) => void this.#again(id).catch(() => {})));
    });
    $effect(() => {
      for (const view of this.views.values()) {
        // Every end of a turn of one of them is a word, and so is its closing.
        for (const { session } of awaited(view)) {
          if (session === null) continue;
          const talk = room.talks.get(session);
          void [talk?.turn, talk?.last, talk?.server.stage, this.#session(session)];
        }
        if (awaited(view).length) untrack(() => void this.asking.look(view.id).catch(() => {}));
      }
    });
  }
}

export const opinions = new OpinionsHere();
