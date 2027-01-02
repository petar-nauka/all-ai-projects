// The page „Отделни копия“ of one project: what was read, and the one work that goes on. It is made anew for each
// project.
import { Unread } from "../versions/unread.svelte";
import { saidOf, type Step, type Trouble, troubleOf, type Went } from "../versions/versions";
import { type Asked, bridge, type Chosen, type Compared, type Copy, first, saidOfRemoved, type Untaken } from "./copies";
import { K } from "./words";

export type Doing = "choose" | "compare" | "take" | "gather" | "look" | "remove" | null;

export class CopiesDesk {
  chosen = $state.raw<Chosen | null>(null);
  copies = $state.raw<Copy[] | null>(null);
  damaged = $state.raw<string[]>([]);
  sizes = $state.raw<ReadonlyMap<number, number>>(new Map());
  failed = $state("");
  doing = $state<Doing>(null);
  step = $state.raw<Step | null>(null);
  said = $state.raw<{ words: string; bad: boolean } | null>(null);
  /** The copy from which he takes, with the list that belongs to the press. */
  from = $state.raw<{ copy: Copy; list: Compared; trouble: Trouble | null; isNew: boolean } | null>(null);
  ticked = $state.raw<ReadonlySet<string>>(new Set());
  /** The copy that he wants to remove, with what the question says. */
  away = $state.raw<{ copy: number; read: Untaken; isNew: boolean } | null>(null);
  went = $state.raw<{ went: Went; name: string } | null>(null);
  /** The list, or the question before a removal, was drawn a moment ago. */
  readonly unread = new Unread();
  readonly #project: number;

  constructor(project: number) {
    this.#project = project;
  }

  async read() {
    try {
      const all = await bridge.list(this.#project);
      [this.copies, this.damaged, this.failed] = [all.copies, all.damaged, ""];
    } catch (e) {
      this.failed = K.notRead(saidOf(troubleOf(e)));
    }
  }
  /** It walks through the project, so the list does not wait for it. */
  async readChoice() {
    try {
      this.chosen = await bridge.choice(this.#project, true);
    } catch (e) {
      this.failed = K.notRead(saidOf(troubleOf(e)));
    }
  }

  async #work(doing: Doing, how: () => Promise<void>) {
    if (this.doing) return;
    [this.doing, this.step, this.said] = [doing, null, null];
    try {
      await how();
    } catch (e) {
      const words = saidOf(troubleOf(e));
      this.said = { words: words || K.stoppedByHim, bad: !!words };
    } finally {
      [this.doing, this.step] = [null, null];
    }
  }
  #far = (step: Step) => {
    if (this.doing) this.step = step;
  };

  async choose(on: boolean, files: string[]) {
    const was = this.chosen;
    if (!was) return;
    await this.#work("choose", async () => {
      await bridge.choose(this.#project, on, files);
      this.chosen = { ...was, on, with: files };
    });
  }

  /** What would come into the project. Nothing is changed by this. */
  async compare(copy: Copy) {
    this.went = this.away = null;
    await this.#work("compare", async () => {
      const { compared, trouble } = await bridge.compare(this.#project, copy.number, this.#far);
      this.#shows({ copy, list: compared, trouble, isNew: false });
    });
  }
  #shows(from: NonNullable<CopiesDesk["from"]>) {
    this.from = from;
    this.ticked = first(from.list);
    this.unread.drawn();
  }
  tick(path: string, on: boolean) {
    const all = new Set(this.ticked);
    if (on) all.add(path);
    else all.delete(path);
    this.ticked = all;
  }

  /** Lays the file of the project beside that of the session. His list and his ticks stay as they are. */
  async gather(path: string): Promise<Asked | null> {
    const from = this.from;
    let laid: Asked | null = null;
    if (!from) return null;
    await this.#work("gather", async () => {
      const answer = await bridge.gather(this.#project, from.copy.number, from.list.number, path, this.#far);
      if (answer.is === "other") return this.#shows({ ...from, list: answer.compared, isNew: true });
      laid = answer.asked;
      this.from = { ...from, list: { ...from.list, asked: [...from.list.asked.filter((one) => one.path !== path), answer.asked] } };
      this.tick(path, false);
    });
    return laid;
  }

  /** The press under the list that he has read. */
  async take(paths: string[]) {
    const from = this.from;
    if (!from || !paths.length) return;
    await this.#work("take", async () => {
      const answer = await bridge.take(this.#project, from.copy.number, from.list.number, paths, this.#far);
      if (answer.is === "other") return this.#shows({ ...from, list: answer.compared, isNew: true });
      this.from = null;
      this.went = { went: answer.went, name: from.copy.sessionName ?? from.copy.name };
    });
    await this.read();
  }

  async askRemove(copy: Copy) {
    this.went = this.away = null;
    await this.#work("look", async () => {
      this.away = { copy: copy.number, read: await bridge.untaken(this.#project, copy.number, this.#far), isNew: false };
      this.unread.drawn();
    });
  }
  async remove() {
    const away = this.away;
    if (!away) return;
    await this.#work("remove", async () => {
      const done = await bridge.remove(this.#project, away.copy, away.read, this.#far);
      if (done.is === "other") {
        this.away = { ...away, read: done.now, isNew: true };
        return this.unread.drawn();
      }
      this.away = null;
      this.said = { words: saidOfRemoved(done), bad: false };
    });
    await this.read();
  }
  async forget(copy: number) {
    await this.#work("remove", () => bridge.forget(this.#project, copy));
    await this.read();
  }

  async size(copy: number) {
    const size = await bridge.size(copy).catch(() => null);
    if (size !== null) this.sizes = new Map(this.sizes).set(copy, size);
  }
  stop = () => void bridge.stop(this.#project);
  file = (path: string) => bridge.file(this.#project, this.from!.copy.number, this.from!.list.number, path);
}
