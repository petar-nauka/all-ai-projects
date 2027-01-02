// A conversation with OpenCode as the page sees it: what `desk-talk` has for every program, and here
// what is asked of OpenCode alone.
import { Room, Talk } from "desk-talk/talk";
import type { Decision } from "desk-talk/view";
import * as bridge from "./bridge";
import { W } from "./words";

const room = new Room<bridge.Top, bridge.Own>(bridge);
export const { addPicture, closeConversation, forgetConversation, keepConversations, nameFile, putInto } = room;

export class OpenCodeTalk extends Talk<bridge.Top, bridge.Own> {
  /** The window lets nothing more be sent, and says why. */
  stopped = $state(false);

  constructor(place: string) {
    super(room, place);
  }

  protected override free(adds: boolean) {
    return !adds && !!this.top && !this.top.problem && !this.stopped;
  }

  override get blind() {
    return this.draft.pictures.length ? W.noPictures : "";
  }

  /** The person wrote something here. */
  get written() {
    return this.entries.some((one) => one.kind === "person");
  }

  /** Something works although the turn has ended. */
  get rest() {
    const top = this.top;
    const { asks, commands, helpers } = top?.works ?? { asks: 0, commands: 0, helpers: 0 };
    return !!top && !top.turn && asks + commands + helpers > 0;
  }

  takeBack = (one: bridge.Allowed) => this.do(bridge.takeBack(this.place, one));

  /** The Rust side takes only the first answer; the second press of a double click is not told to the
   * person as something that went wrong. */
  #given = new Set<number>();
  override decide = (number: number, decision: Decision) => {
    if (this.#given.has(number)) return;
    this.#given.add(number);
    const sent = bridge.decide(this.place, number, decision);
    this.do(sent);
    void sent.catch(() => {}).then(() => this.#given.delete(number));
  };
}
