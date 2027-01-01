// What stands in the head of a conversation and what its buttons do: for the panel itself, and
// for a window that has a line of its own above it and hides the head.
import { closedSince } from "desk-talk/words";
import type { ClaudeTalk } from "./talk.svelte";
import { failedOf, W } from "./words";

/** `good`: at work or ready; `wait`: waits for the person; `bad`: something went wrong. */
export type Mark = "good" | "wait" | "bad" | "";
export type Said = { words: string; mark: Mark };

export class Above {
  /** The conversation while its panel is on the page. */
  #talk = $state.raw<ClaudeTalk | null>(null);
  /** The same, for a panel that leaves: Svelte gives it the value of `#talk` from before the panel in its
   * place came, and by that it would take the new one off. */
  #last: ClaudeTalk | null = null;
  /** Whether „Подробности“ is open. The panel draws them, also without its head. */
  details = $state(false);
  /** Whether the panel asks before it ends the process. */
  asked = $state(false);

  /** For the panel. The answer is for leaving the page. */
  shows(talk: ClaudeTalk) {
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

  /** The process of Claude Code; null while the panel is not on the page or not open yet. */
  get stage() {
    return this.#top?.server.stage ?? null;
  }

  get #endedHere() {
    const server = this.#top?.server;
    return server?.stage === "ended" && server.asked;
  }

  /** All of it in one word, the most pressing first. */
  get state(): Said | null {
    const top = this.#top;
    if (!top) return null;
    const as = (words: string, mark: Mark = ""): Said => ({ words, mark });
    if (top.missing && top.server.stage !== "alive") return as(W.state.notFound, "bad");
    if (this.handed) return as(W.state.inTerminal, "wait");
    if (top.asksTrust) return as(W.state.needsYou, "wait");
    if (top.problem?.kind === "gone") return as(W.state.gone, "bad");
    if (top.problem?.kind === "mode") return as(W.state.otherMode, "bad");
    if (top.problem?.kind === "notByItself") return as(W.state.chooseWho, "wait");
    if (top.problem?.kind === "account") return as(W.state.noAccount, "wait");
    if (top.server.stage === "starting") return as(W.state.starting);
    if (top.server.stage === "failed") return as(W.state.notStarted, "bad");
    if (top.earlier?.brought) return as(W.state.brought);
    if (top.earlier) return as(closedSince(top.earlier.at) ? W.state.beforeClosing : W.state.before);
    if (top.rests) return as(W.state.notStarted);
    if (top.server.stage === "ended") return this.#endedHere ? as(W.state.stoppedHere) : as(W.state.stoppedItself, "bad");
    if (top.turn === "stops") return as(W.state.stopping);
    if (this.#talk?.waiting.length) return as(W.state.needsYou, "wait");
    if (top.askedWho) return top.late ? as(W.state.chooseWho, "wait") : as(W.state.changesWho);
    if (top.turn === "works") return as(W.state.working, "good");
    if (top.turn) return as(W.state.sent);
    // Until the next turn begins, also when the program itself is ready again.
    if (top.last === "failed" || top.last === "lost") return as(failedOf(top.why, top.service), "bad");
    return as(W.state.ready, "good");
  }

  /** What is known of the process, for „Подробности“. */
  get process() {
    const top = this.#top;
    if (!top) return "";
    if (top.rests || top.earlier || top.asksTrust) return W.process.rests;
    if (top.server.stage !== "ended") return W.process[top.server.stage];
    if (this.#endedHere) return W.process.endedHere;
    return top.server.code === null ? W.process.endedSomehow : W.process.ended(top.server.code);
  }

  /** The model that answers, once Claude Code has said it. */
  get model() {
    return this.#top?.conversation?.model || null;
  }

  /** By the answers alone, and not by what Claude Code was started with. */
  get answers() {
    return this.#top?.answers ?? null;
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

  /** The conversation is in a terminal, until the window takes it back. */
  get handed() {
    return !!this.#talk?.handed;
  }

  /** The conversation that is shown is from before the closing, until Claude Code gives it back. */
  get earlier() {
    return this.#top?.earlier ?? null;
  }

  /** For „Нов разговор“: what is shown can give its place to a new conversation. While the panel itself
   * has the button, beside the words about it, this is false. */
  get canStart() {
    const top = this.#top;
    if (!top || top.rests || top.asksTrust || top.missing || top.problem?.kind === "gone" || this.handed) return false;
    return this.stage === "ended" || this.stage === "failed";
  }

  /** For „Продължи“: Claude Code has ended, and there is a conversation to which it can go back. */
  get canGoOn() {
    return this.canStart && !!this.#talk?.said;
  }

  /** Claude Code approves by itself here, as the person chose it. */
  get byItself() {
    return this.#top?.who === "claude";
  }

  /** A card asks who approves, and its two answers go on. A third button beside them would not say which. */
  get chooses() {
    const why = this.#top?.problem?.kind;
    return why === "mode" || why === "notByItself";
  }
  /** Starts Claude Code with the conversation that is shown, also one that `rests`. Nothing of it is sent
   * again. */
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
