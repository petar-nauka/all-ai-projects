// The page „Версии“ of one project: what was read, the one work that goes on, and the list before a return. It is made
// anew for each project.
import { Unread } from "./unread.svelte";
import { type About, bridge, type Compared, type Done, isSame, type Left, saidOf, type Seen, type Step, type Trouble, troubleOf, type Went } from "./versions";
import { nameOf, V } from "./words";

/** A return that stopped and was given up on the way to one of its two versions. */
interface Half {
  /** `null`: nobody can go to it. */
  version: number | null;
  before: number;
}

/** What goes on now. */
export type Doing = "keep" | "compare" | "back" | "remove" | null;

export class VersionsDesk {
  seen = $state.raw<Seen | null>(null);
  failed = $state("");
  doing = $state<Doing>(null);
  step = $state.raw<Step | null>(null);
  /** What the last press ended with. `bad`: it was not done. */
  said = $state.raw<{ words: string; bad: boolean } | null>(null);
  name = $state("");
  done = $state.raw<{ done: Done; name: string } | null>(null);
  /** He has to say yes once more: what did not open, or how much it is. */
  asks = $state.raw<{ trouble: Trouble; without: string[]; much: boolean } | null>(null);
  /** The version that he wants to go back to, with the list that belongs to the press. */
  to = $state.raw<{ about: About; list: Compared; terminals: string[]; trouble: Trouble | null; isNew: boolean } | null>(null);
  went = $state.raw<{ went: Went; name: string } | null>(null);
  /** The list was drawn a moment ago. */
  readonly unread = new Unread();
  /** Until a return has ended the files are as the stopped one left them. It is kept, for after a new start too. */
  #half = $state.raw<Half | null>(null);
  readonly #project: number;
  readonly #place: string;

  constructor(project: number) {
    this.#project = project;
    this.#place = `versions-half-${project}`;
    try {
      const kept = JSON.parse(localStorage.getItem(this.#place) ?? "null");
      if (typeof kept?.before === "number" && (kept.version === null || typeof kept.version === "number")) this.#half = kept;
    } catch {
      // Something else stands there.
    }
  }

  /** The two versions of it, as far as they are there to go to. */
  readonly half = $derived.by(() => {
    if (!this.#half || this.seen?.half) return null;
    const there = [this.#half.before, this.#half.version].flatMap((number) => (number && this.byNumber(number)) || []);
    return there.length ? there : null;
  });
  #stays(half: Half | null) {
    this.#half = half;
    if (half) localStorage.setItem(this.#place, JSON.stringify(half));
    else localStorage.removeItem(this.#place);
  }
  /** He has seen it, and the files may stay as they are. */
  lets = () => this.#stays(null);

  #shows(to: NonNullable<VersionsDesk["to"]>) {
    this.to = to;
    this.unread.drawn();
  }

  byNumber = (number: number) => this.seen?.listed.versions.find((one) => one.number === number);

  async read() {
    try {
      this.seen = await bridge.read(this.#project);
      this.failed = "";
      // A return that the start of the program ended is whole. What it took back is again as it was before: half;
      // and taking from a copy changes only some of the files.
      const settled = this.seen.settled;
      if (settled?.how === "finished" && settled.taking === null) this.#stays(null);
    } catch (e) {
      this.failed = V.notRead(saidOf(troubleOf(e)));
    }
  }

  /** One at a time. Answers what it threw. */
  async #work(doing: Doing, how: () => Promise<void>): Promise<Trouble | null> {
    if (this.doing) return null;
    this.doing = doing;
    this.step = null;
    this.said = null;
    try {
      await how();
      return null;
    } catch (e) {
      const trouble = troubleOf(e);
      const words = saidOf(trouble);
      this.said = { words: words || V.stoppedByHim, bad: !!words };
      return trouble;
    } finally {
      this.doing = null;
      this.step = null;
    }
  }
  #far = (step: Step) => {
    if (this.doing) this.step = step;
  };

  async keep(without: string[] = [], much = false) {
    this.asks = null;
    this.done = this.went = null;
    const name = this.name.trim();
    const trouble = await this.#work("keep", async () => {
      const done = await bridge.keep(this.#project, { name, without, much }, this.#far);
      this.done = { done, name: nameOf({ name, number: done.number, kind: { is: "asked" } }) };
      this.name = "";
    });
    if (trouble?.state === "refused" && (trouble.why.state === "unread" || trouble.why.state === "much")) {
      const more = trouble.why.state === "unread" ? trouble.why.paths : [];
      this.asks = { trouble, without: [...without, ...more], much: much || trouble.why.state === "much" };
      this.said = null;
    }
    await this.read();
  }

  /** What a return to it would change. Nothing is changed by this. */
  async compare(about: About) {
    this.done = this.went = null;
    await this.#work("compare", async () => {
      const { compared, terminals, trouble } = await bridge.compare(this.#project, about.number, this.#far);
      this.#shows({ about, list: compared, terminals, trouble, isNew: false });
      const whole = isSame(compared) && !compared.blocked.length;
      if (whole && (about.number === this.#half?.before || about.number === this.#half?.version)) this.#stays(null);
    });
  }

  /** The press under the list that he has read. */
  async goBack() {
    const to = this.to;
    if (!to) return;
    const trouble = await this.#work("back", async () => {
      const answer = await bridge.back(this.#project, to.about.number, to.list.number, this.#far);
      if (answer.is === "other") this.#shows({ ...to, list: answer.compared, isNew: true });
      else {
        this.to = null;
        this.went = { went: answer.went, name: nameOf(to.about) };
        this.#stays(null);
      }
    });
    if (trouble?.state === "notRead") {
      // This list is over: under it stands only the way to a new one.
      this.to = { ...to, trouble };
      this.said = null;
    } else if (trouble?.state === "refused" && trouble.why.state === "half") this.to = null;
    await this.read();
  }

  stop = () => void bridge.stop(this.#project);

  async remove(number: number, words: (freed: number) => string) {
    this.done = this.went = null;
    await this.#work("remove", async () => {
      const freed = await bridge.remove(this.#project, number);
      this.said = { words: words(freed), bad: false };
    });
    await this.read();
  }

  /** A return that stopped is no more in the way; then he may go to one of its two versions. */
  async leave(then: number | null) {
    const [stopped, was] = [this.seen?.stopped, this.#half];
    // Before the plan of it is gone: also an end of the program between the two leaves it said.
    this.#stays(then !== null && stopped ? { version: stopped.taking ? null : stopped.version, before: stopped.before } : null);
    const trouble = await this.#work("remove", () => bridge.leave(this.#project));
    await this.read();
    if (trouble) return this.#stays(was);
    const about = then === null ? undefined : this.byNumber(then);
    if (about) await this.compare(about);
    else this.said = { words: V.stopped.left, bad: false };
  }

  left = (version: number): Promise<Left[]> => bridge.left(this.#project, version);
  file = (path: string) => bridge.file(this.#project, this.to!.list.number, path);
}
