// What stands in the head of a conversation and what its buttons do: for the panel itself, and
// for a window that has a line of its own above it and hides the head.
import { closedSince } from "desk-talk/words";
import type { OpenCodeTalk } from "./talk.svelte";
import { failedOf, W } from "./words";

/** `good`: at work or ready; `wait`: waits for the person; `bad`: something went wrong. */
export type Mark = "good" | "wait" | "bad" | "";
export type Said = { words: string; mark: Mark };

export class Above {
  /** The conversation while its panel is on the page. */
  #talk = $state.raw<OpenCodeTalk | null>(null);
  /** The same, for a panel that leaves: Svelte gives it the value of `#talk` from before the panel in its
   * place came, and by that it would take the new one off. */
  #last: OpenCodeTalk | null = null;
  /** Whether „Подробности“ is open. The panel draws them, also without its head. */
  details = $state(false);
  /** Whether the panel asks before it ends the process. */
  asked = $state(false);

  /** For the panel. The answer is for leaving the page. */
  shows(talk: OpenCodeTalk) {
    this.#talk = this.#last = talk;
    return () => {
      if (this.#last !== talk) return;
      this.#talk = this.#last = null;
      this.details = this.asked = false;
    };
  }

  get #top() {
    return this.#talk?.top ?? null;
  }

  /** The process of OpenCode; null while the panel is not on the page or not open yet. */
  get stage() {
    return this.#top?.server.stage ?? null;
  }

  /** All of it in one word, the most pressing first. */
  get state(): Said | null {
    const top = this.#top;
    if (!top) return null;
    const as = (words: string, mark: Mark = ""): Said => ({ words, mark });
    const { server } = top;
    if (top.missing && server.stage !== "alive") return as(W.state.notFound, "bad");
    if (server.stage === "starting") return as(W.state.starting);
    if (server.stage === "failed") return as(W.state.notStarted, "bad");
    if (top.problem) return as(W.state.stoppedItself, "bad");
    if (top.earlier) return as(closedSince(top.earlier.at) ? W.state.beforeClosing : W.state.before);
    if (top.rests) return as(W.state.notStarted);
    if (server.stage === "ended") return server.asked ? as(W.state.stoppedHere) : as(W.state.stoppedItself, "bad");
    if (top.turn === "stops") return as(W.state.stopping);
    if (this.#talk?.waiting.length) return as(W.state.needsYou, "wait");
    if (top.wakes) return as(W.state.wakes);
    if (top.turn) return as(top.thinks ? W.state.thinks : W.state.working, "good");
    if (this.#talk?.rest) return as(W.state.goesOn, "good");
    if (top.last === "failed" || top.last === "lost") return as(failedOf(top.why), "bad");
    return top.sleeps ? as(W.state.sleeps) : as(W.state.ready, "good");
  }

  /** The model that answers and is paid. */
  get model() {
    return this.#top?.paid.model || null;
  }

  /** The service through which it answers, as the person knows it. */
  get service() {
    return this.#top?.paid.service || null;
  }

  get canEnd() {
    return this.stage === "alive";
  }

  /** Asks over the conversation; the process ends only on the "yes" there. */
  askToEnd() {
    if (this.canEnd) this.asked = true;
  }

  /** Nothing was started yet, and nothing starts by itself. The panel has the button. */
  get rests() {
    return this.#top?.rests ?? null;
  }

  /** The conversation that is shown is from before the closing, until OpenCode gives it back. */
  get earlier() {
    return this.#top?.earlier ?? null;
  }

  /** For „Нов разговор“: what is shown can give its place to a new conversation. While the panel itself
   * has the button, beside the words about it, this is false. */
  get canStart() {
    const top = this.#top;
    if (!top || top.rests || top.missing || top.problem?.kind === "return") return false;
    return this.stage === "ended" || this.stage === "failed";
  }

  /** For „Продължи“: OpenCode has ended, and there is a conversation to which it can go back. */
  get canGoOn() {
    return this.canStart && !!this.#talk?.written;
  }

  /** Starts OpenCode with the conversation that is shown, also one that `rests`. Nothing of it is sent
   * again. What the window has to hear before a paid start is asked by the one who calls. */
  goOn() {
    if (!this.canGoOn && this.rests !== "returns") return;
    this.asked = false;
    this.#talk?.start(false);
  }

  /** Begins a new conversation. What is shown goes from the page. */
  start() {
    if (!this.canStart && !this.rests) return;
    this.asked = false;
    this.#talk?.start(true);
  }
}

const all = new Map<string, Above>();

/** The head of the conversation at this place. The same one at each call, also before its panel
 * is on the page and after it. */
export function conversationAt(place: string): Above {
  let above = all.get(place);
  if (!above) all.set(place, (above = new Above()));
  return above;
}
