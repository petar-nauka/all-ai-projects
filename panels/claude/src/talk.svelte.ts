// A conversation with Claude Code as the page sees it: what `desk-talk` has for every program, and
// here what is asked of Claude Code alone.
import { Room, Talk } from "desk-talk/talk";
import type { Decision } from "desk-talk/view";
import * as bridge from "./bridge";

const room = new Room<bridge.Top, bridge.Own>(bridge);
export const { addPicture, closeConversation, forgetConversation, keepConversations, nameFile, putInto } = room;

export class ClaudeTalk extends Talk<bridge.Top, bridge.Own> {
  /** What the person writes to a refusal, by the number of the request. */
  words = $state<Record<number, string>>({});

  /** The window lets nothing more be sent, and says why. */
  stopped = $state(false);

  constructor(place: string) {
    super(room, place);
  }

  protected override free() {
    return !!this.top && !this.top.problem && !this.top.askedWho && !(this.top.afterTurn && !this.top.turn) && !this.handed && !this.stopped;
  }

  override isCommand(text: string) {
    return text.trimStart().startsWith("/");
  }

  /** The conversation is in a terminal. */
  get handed() {
    return !!this.top?.conversation?.handed;
  }

  get alive() {
    return this.top?.server.stage === "alive";
  }

  /** The person wrote something here. */
  get written() {
    return this.entries.some((one) => one.kind === "person");
  }

  /** Something was said in it, here or in a terminal: Claude Code can go on with it. */
  get said() {
    return this.written || this.entries.some((one) => one.kind === "unseen");
  }

  /** What was chosen, or else what Claude Code said last; null when neither is known. */
  get model(): string | null {
    const top = this.top;
    if (!top) return null;
    return (this.alive ? top.askedModel : top.choice.model) ?? top.conversation?.model ?? null;
  }

  /** Before a start it is only remembered. In a conversation it goes as a message of the person. */
  choose(what: Partial<bridge.Choice>) {
    const none = { model: null, effort: null };
    this.do(bridge.choose(this.place, { ...((!this.alive && this.top?.choice) || none), ...what }));
  }

  approves = (who: bridge.Who) => this.#once("who", () => bridge.approves(this.place, who));

  override decide = (number: number, decision: Decision) =>
    this.#once(number, () => bridge.decide(this.place, number, decision, this.words[number] ?? ""));
  override reply = (number: number, answers: Record<string, string>) =>
    this.#once(number, () => bridge.reply(this.place, number, answers));
  cannot = (number: number) => this.#once(number, () => bridge.cannot(this.place, number));
  trust = (yes: boolean) => this.#once("trust", () => bridge.trust(this.place, yes));

  /** What was pressed and is on its way. The Rust side takes only the first answer; here the
   * second press of a double click is not told to the person as something that went wrong. */
  #given = new Set<number | "trust" | "who">();
  #once(what: number | "trust" | "who", send: () => Promise<void>) {
    if (this.#given.has(what)) return;
    this.#given.add(what);
    const sent = send();
    this.do(sent);
    void sent.catch(() => {}).then(() => this.#given.delete(what));
  }
}
