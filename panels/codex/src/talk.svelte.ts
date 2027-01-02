// A conversation with Codex as the page sees it: what `desk-talk` has for every program, and here
// what is asked of Codex alone.
import { Room, Talk } from "desk-talk/talk";
import * as bridge from "./bridge";
import { W } from "./words";

/** A list of Codex: not asked yet, being asked, or why it cannot be given. */
export type List<T> = { all: T[] } | { why: string } | "asked" | null;

const room = new Room<bridge.Top, bridge.Own>(bridge);
export const { addPicture, closeConversation, forgetConversation, keepConversations, nameFile, putInto } = room;

export class CodexTalk extends Talk<bridge.Top, bridge.Own> {
  models = $state.raw<List<bridge.Offer>>(null);
  skills = $state.raw<List<bridge.Skill>>(null);
  /** What Git says that can be reviewed; asked again each time that the choice is opened. */
  reviewable = $state.raw<bridge.Reviewable | { why: string } | "asked" | null>(null);

  constructor(place: string) {
    super(room, place);
  }

  protected override free(adds: boolean) {
    const t = this.top;
    return !!t && !t.problem && !t.hold && !t.askedApproves && (adds ? !t.compacts && !t.reviews && !t.afterTurn : !!t.state);
  }

  override get lists() {
    return [this.models, this.skills, this.reviewable];
  }

  protected override called(skill: string) {
    return `$${skill}`;
  }

  protected override told(top: bridge.Top) {
    // Another start of the server can have another account, and other lists.
    if (top.server.stage !== "alive" || top.hold === "accountChecked") this.models = this.skills = this.hunt = null;
  }

  /** Who approves now. */
  get who() {
    return this.top?.approves ?? "person";
  }
  /** A review and a summary take no rules of their own, so they go only by those of the person. */
  get byPerson() {
    return this.who === "person" && !this.top?.afterTurn;
  }

  /** The model and the effort of the next turn. */
  get next(): { model: string; effort: string | null } | null {
    const { choice, conversation } = this.top ?? {};
    if (!conversation) return null;
    return choice?.model ? { model: choice.model, effort: choice.effort } : conversation;
  }

  /** What Codex says of that model, once the list was asked for. */
  get offer() {
    const model = this.next?.model;
    return this.models && typeof this.models === "object" && "all" in this.models
      ? this.models.all.find((one) => one.model === model)
      : undefined;
  }

  override get blind() {
    const no = this.draft.pictures.length > 0 && this.offer?.pictures === false;
    return no ? W.noPictures(`${this.next?.model}`) : "";
  }

  /** What a menu shows is asked for when the menu is opened. */
  askFor(menu: string) {
    if (menu === "model" || menu === "effort") this.askModels();
    if (menu === "skills") this.askSkills();
    if (menu === "review") this.askReviewable();
  }
  askModels = () => this.#ask("models", bridge.models);
  askSkills = () => this.#ask("skills", bridge.skills);

  #ask<K extends "models" | "skills">(which: K, from: (place: string) => Promise<unknown[]>) {
    const now = this[which];
    if (now === "asked" || (now && "all" in now)) return;
    this[which] = "asked" as this[K];
    // An answer that comes after the server has ended is no news.
    const take = (list: object) => this[which] === "asked" && (this[which] = list as this[K]);
    from(this.place).then(
      (all) => take({ all }),
      (e) => take({ why: String(e) }),
    );
  }

  askReviewable = () => {
    if (this.reviewable === "asked") return;
    this.reviewable = "asked";
    bridge.reviewable(this.place).then(
      (all) => (this.reviewable = all),
      (e) => (this.reviewable = { why: String(e) }),
    );
  };

  review(wanted: bridge.Wanted) {
    if (this.ready) this.do(bridge.review(this.place, wanted));
  }

  choose = (choice: bridge.Choice) => this.do(bridge.choose(this.place, choice));
  compact = () => this.do(bridge.compact(this.place));
  approves = (to: bridge.Approves, sure = false) => this.do(bridge.approves(this.place, to, sure));
  trust = (yes: boolean | null) => this.do(bridge.trust(this.place, yes));
  letIn = () => this.do(bridge.letIn(this.place));
  accountSeen = () => this.do(bridge.accountSeen(this.place));
}
