// What stands in the head of a conversation and what its buttons do: for the panel itself, and
// for a window that has a line of its own above it and hides the head.
import { closedSince } from "desk-talk/words";
import type { Who } from "./bridge";
import type { CodexTalk } from "./talk.svelte";
import { failedOf, W } from "./words";

/** `good`: at work or ready; `wait`: waits for the person; `bad`: something went wrong. */
export type Mark = "good" | "wait" | "bad" | "";
export type Said = { words: string; mark: Mark };

const ENDED_BY_DESK = 0xde5c;


/** Whom Codex named, in words. */
export function nameOf(one: Who): string {
  if (one.kind === "nobody") return W.account.nobody;
  if (one.kind === "apiKey") return W.account.apiKey;
  return (one.kind === "other" ? one.name : one.email) ?? W.account.noEmail;
}

export class Above {
  /** The conversation while its panel is on the page. */
  #talk = $state.raw<CodexTalk | null>(null);
  /** The same, for a panel that leaves: Svelte gives it the value of `#talk` from before the panel in its
   * place came, and by that it would take the new one off. */
  #last: CodexTalk | null = null;
  #name = $state("");
  /** Whether „Подробности“ is open. The panel draws them, also without its head. */
  details = $state(false);
  /** Whether the panel asks before it ends the process. */
  asked = $state(false);
  /** Whether the list of the earlier conversations is open over this one. The panel draws it. */
  pastOpen = $state(false);

  /** For the panel. The answer is for leaving the page. */
  shows(talk: CodexTalk) {
    this.#talk = this.#last = talk;
    return () => {
      if (this.#last !== talk) return;
      this.#talk = this.#last = null;
      this.details = this.asked = this.pastOpen = false;
    };
  }

  /** The name that the window has for the account. */
  named(name = "") {
    this.#name = name;
  }

  get #top() {
    return this.#talk?.top ?? null;
  }

  get #endedHere() {
    const server = this.#top?.server;
    return server?.stage === "ended" && (server.asked || server.code === ENDED_BY_DESK);
  }

  /** The process of Codex; null while the panel is not on the page or not open yet. */
  get stage() {
    return this.#top?.server.stage ?? null;
  }

  /** All of it in one word, the most pressing first. */
  get state(): Said | null {
    const top = this.#top;
    if (!top) return null;
    const as = (words: string, mark: Mark = ""): Said => ({ words, mark });
    if (top.missing && top.server.stage !== "alive") return as(W.state.notFound, "bad");
    if (top.rests) {
      if (!top.earlier) return as(W.state.notStarted);
      if (top.earlier.listed) return as(W.state.listed);
      if (top.earlier.brought) return as(W.state.brought);
      return as(closedSince(top.earlier.at) ? W.state.beforeClosing : W.state.before);
    }
    if (top.server.stage === "ended") return this.#endedHere ? as(W.state.stoppedHere) : as(W.state.stoppedItself, "bad");
    if (top.server.stage === "failed") return as(W.state.notStarted, "bad");
    if (top.asksTrust) return as(W.state.needsYou, "wait");
    if (top.server.stage === "starting") return as(W.state.starting);
    if (this.#talk?.waiting.length) return as(W.state.needsYou, "wait");
    if (top.turn === "stops") return as(W.state.stopping);
    if (top.turn === "works") return as(top.reviews ? W.state.reviewing : W.state.working, "good");
    if (top.waitsForAccount) return as(W.state.waitsForAccount, "wait");
    if (top.problem || top.hold) return as(W.state.held, "bad");
    if (top.turn) return as(W.state.sent);
    // Until the next turn begins, also when Codex itself is ready again.
    if (top.last === "failed" || top.last === "lost") return as(failedOf(top.why), "bad");
    if (!top.state) return as(W.state.opening);
    return top.state === "error" ? as(W.state.withError, "bad") : as(W.state.ready, "good");
  }

  /** What is known of the process, for „Подробности“. */
  get process() {
    const server = this.#top?.server;
    if (!server) return "";
    if (this.rests || this.#top?.asksTrust) return W.process.rests;
    if (server.stage !== "ended") return W.process[server.stage];
    if (this.#endedHere) return W.process.endedHere;
    return server.code === null ? W.process.endedSomehow : W.process.ended(server.code);
  }

  /** Who is logged in. With `warns` the words must be read by the person: then they are not the
   * name that the window gave. */
  get account(): { words: string; warns: boolean } | null {
    const top = this.#top;
    if (!top) return null;
    const one = top.account;
    if (!one) {
      if (top.server.stage === "alive" && top.state) return { words: W.account.notConfirmed, warns: true };
      return this.#name ? { words: this.#name, warns: false } : null;
    }
    if (one.kind === "nobody" || one.kind === "apiKey") return { words: nameOf(one), warns: true };
    if (one.kind === "chatgpt" && top.hold === "accountChanged") return { words: nameOf(one), warns: true };
    return { words: this.#name || nameOf(one), warns: !this.#name && one.kind === "chatgpt" && !one.email };
  }

  /** The model of the last turn. */
  get model() {
    return this.#top?.conversation?.model || null;
  }

  get canEnd() {
    return this.stage === "alive";
  }

  /** Asks over the conversation; the process ends only on the "yes" there. */
  askToEnd() {
    if (this.canEnd) this.asked = true;
  }

  /** Nothing was started yet, and nothing starts by itself: `"returns"` when there is an earlier
   * conversation to go on with, `"new"` when there is none. The panel says so and has the
   * buttons, also without its head; `start()` does what the first of them does. */
  get rests() {
    return this.#top?.rests ?? null;
  }

  /** The conversation that is shown is from before the closing, or with `listed` from the list of
   * the earlier ones; `at` in milliseconds since 1970. */
  get earlier() {
    return this.#top?.earlier ?? null;
  }

  /** For „Пусни отново“. Not while it `rests`. */
  get canStart() {
    return !this.rests && (this.stage === "ended" || this.stage === "failed");
  }

  start() {
    if (!this.canStart && !this.rests) return;
    this.asked = false;
    this.#talk?.start(false);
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
