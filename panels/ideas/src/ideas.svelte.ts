// What the window knows of the ideas. They are kept by src-tauri/src/ideas.rs; the page asks for
// them through a `Bridge`, so it can be tried without a program.
import { hourOf } from "./words.ts";

export type Why =
  | "no-right"
  | "gone"
  | "unsaved"
  | "not-text"
  | "too-large"
  | "disk-full"
  | "busy"
  | "not-markdown"
  | "bad-name"
  | "taken"
  | "other";
export type Fault =
  | { kind: "empty" | "too-long" | "too-many" | "bad-hour" | "changed" | "damaged" | "newer" }
  | { kind: "disk"; said: string }
  | { kind: "file"; why: Why };

export interface Item {
  at: string;
  text: string;
}
export interface Idea extends Item {
  number: number;
  project: number | null;
  why: Why | null;
}
export interface Draft {
  project: number | null;
  text: string;
}
export interface Kept {
  ideas: Idea[];
  /** By project, the name inside its folder. */
  files: Record<string, string>;
  draft: Draft;
}
export interface InFile {
  items: Item[];
  other: boolean;
}
export interface Put {
  file: string | null;
  why: Why | null;
}
export interface Project {
  id: number;
  name: string;
}

/** Each throws a `Fault`. */
export interface Bridge {
  kept(): Promise<Kept>;
  add(project: number | null, at: string, text: string, typed: boolean): Promise<number>;
  /** One of them, or all of the project. */
  toFile(project: number, only: number | null): Promise<Put>;
  keepDraft(draft: Draft): Promise<void>;
  inFile(project: number): Promise<InFile | null>;
  choose(project: number, title: string): Promise<string | null>;
  keepIn(project: number, file: string, fresh: boolean): Promise<Put>;
  keepHere(project: number): Promise<void>;
  rewrite(number: number, text: string): Promise<void>;
  giveTo(number: number, project: number | null): Promise<void>;
  remove(number: number): Promise<void>;
  removeFromFile(project: number, item: Item): Promise<void>;
  putAside(): Promise<void>;
}

export interface Row extends Item {
  key: string;
  project: number | null;
  /** Of one that the program keeps; null for one of the file. */
  number: number | null;
  /** On its way into the file. Moved or changed now, it would stand there as well, or only there. */
  goes: boolean;
}
export interface Group {
  project: Project | null;
  file: string | null;
  /** Newest first; those that wait for the file are among them. */
  rows: Row[];
  waits: number;
  why: Why | null;
  read: "reading" | InFile | { why: unknown } | null;
}

/** After the last letter, so long. */
const DRAFT_AFTER = 400;
export const TOLD_FOR = 4000;
const TOLD_LONGER = 12_000;
export const UNDO_FOR = 10_000;

const byHour = (a: Item, b: Item) => (a.at < b.at ? 1 : a.at > b.at ? -1 : 0);

export class IdeasDesk {
  kept = $state.raw<Kept>({ ideas: [], files: {}, draft: { project: null, text: "" } });
  /** Why what is kept does not open. Nothing can be kept then. */
  fault = $state.raw<Fault | null>(null);
  /** By project, what stood in its file at the last look. */
  read = $state.raw<ReadonlyMap<number, NonNullable<Group["read"]>>>(new Map());
  /** What is in the field now. */
  typed = $state<Draft>({ project: null, text: "" });
  /** What was kept last, for the line that says so; `why` when the file did not take it. */
  told = $state.raw<{ project: number | null; why: Why | null } | null>(null);
  removed = $state.raw<{ project: number | null; item: Item } | null>(null);
  /** By the key of a row, the session that got it since the start. */
  given = $state.raw<ReadonlyMap<string, string>>(new Map());
  /** By number, those on their way into the file of their project. Its disk can take long. */
  #going = $state.raw<ReadonlySet<number>>(new Set());

  #bridge: Bridge;
  /** One after the other, or an old draft would come back after its idea was kept. */
  #line: Promise<unknown> = Promise.resolve();
  #draft: ReturnType<typeof setTimeout> | undefined;
  #telling: ReturnType<typeof setTimeout> | undefined;
  #undoing: ReturnType<typeof setTimeout> | undefined;

  constructor(bridge: Bridge) {
    this.#bridge = bridge;
  }

  #next<T>(does: () => Promise<T>): Promise<T> {
    const done = this.#line.then(does);
    this.#line = done.catch(() => {});
    return done;
  }

  load = async () => {
    try {
      this.kept = await this.#next(() => this.#bridge.kept());
      this.fault = null;
    } catch (fault) {
      this.fault = fault as Fault;
    }
  };

  /** The field opens: with what was typed there before, or empty for this project. */
  begin(project: number | null) {
    this.typed = this.kept.draft.text ? { ...this.kept.draft } : { project, text: "" };
  }

  /** After each letter; `now` when the field closes. */
  keepDraft(now = false) {
    clearTimeout(this.#draft);
    const draft = $state.snapshot(this.typed);
    // The next opening of the field takes it from here, also before the disk has it.
    this.kept = { ...this.kept, draft };
    const write = () => void this.#next(() => this.#bridge.keepDraft(draft)).catch(() => {});
    if (now) write();
    else this.#draft = setTimeout(write, DRAFT_AFTER);
  }

  /** Throws why it is not kept; the text stays in the field then. */
  async keep(now = new Date()) {
    clearTimeout(this.#draft);
    const { project, text } = $state.snapshot(this.typed);
    const number = await this.#next(() => this.#bridge.add(project, hourOf(now), text, true));
    this.typed = { project, text: "" };
    this.#tell({ project, why: null });
    await this.load();
    // The disk of the project can take long. The idea is kept already.
    if (project !== null && this.kept.files[project]) void this.#toFile(project, number);
  }

  #tell(what: NonNullable<typeof this.told>) {
    clearTimeout(this.#telling);
    this.told = what;
    this.#telling = setTimeout(() => (this.told = null), what.why ? TOLD_LONGER : TOLD_FOR);
  }
  hush = () => {
    clearTimeout(this.#telling);
    this.told = null;
  };

  async #toFile(project: number, only: number | null) {
    const went = this.kept.ideas.filter((idea) => idea.project === project && (only === null || idea.number === only));
    const numbers = new Set(went.map((idea) => idea.number));
    this.#going = this.#going.union(numbers);
    try {
      const { file, why } = await this.#bridge.toFile(project, only);
      if (why && only !== null) this.#tell({ project, why });
      if (file && !why) this.#stand(project, went);
      await this.load();
    } finally {
      this.#going = this.#going.difference(numbers);
    }
    await this.look(project);
  }
  /** They were read in the file. Until the page reads it too they would be nowhere, and the rows
   * would move under the mouse. */
  #stand(project: number, went: Item[]) {
    const read = this.read.get(project);
    if (!read || read === "reading" || !("items" in read)) return;
    const fresh = went.filter((idea) => !read.items.some((one) => one.at === idea.at && one.text === idea.text));
    this.#read(project, { ...read, items: [...read.items, ...fresh.map(({ at, text }) => ({ at, text }))] });
  }
  again = (project: number) => this.#toFile(project, null);

  /** What stands in the file now: he, a session or another program writes there too. */
  async look(project: number) {
    if (!this.kept.files[project]) return this.#read(project, null);
    if (!this.read.has(project)) this.#read(project, "reading");
    this.#read(project, await this.#bridge.inFile(project).catch((why: unknown) => ({ why })));
  }
  #read(project: number, what: Group["read"]) {
    const all = new Map(this.read);
    if (what) all.set(project, what);
    else all.delete(project);
    this.read = all;
  }

  open = async () => {
    await this.load();
    await Promise.all(Object.keys(this.kept.files).map((id) => this.look(Number(id))));
  };

  async keepIn(project: number, file: string, fresh: boolean) {
    await this.#bridge.keepIn(project, file, fresh);
    await this.load();
    await this.look(project);
  }
  choose = (project: number, title: string) => this.#bridge.choose(project, title);

  async keepHere(project: number) {
    await this.#bridge.keepHere(project);
    await this.load();
    await this.look(project);
  }

  /** On its way into the file it is in one place only when nothing else is done with it. */
  #stays(number: number) {
    if (this.#going.has(number)) throw { kind: "changed" } satisfies Fault;
  }

  async rewrite(number: number, text: string) {
    this.#stays(number);
    await this.#bridge.rewrite(number, text);
    await this.load();
  }

  async moveTo(number: number, project: number) {
    this.#stays(number);
    await this.#bridge.giveTo(number, project);
    await this.load();
    if (this.kept.files[project]) await this.#toFile(project, number);
  }

  async remove(row: Row) {
    const { number, project, at, text } = row;
    if (number !== null) this.#stays(number);
    if (number !== null) await this.#bridge.remove(number);
    else await this.#bridge.removeFromFile(project!, { at, text });
    clearTimeout(this.#undoing);
    this.removed = { project, item: { at, text } };
    this.#undoing = setTimeout(() => (this.removed = null), UNDO_FOR);
    await this.load();
    if (number === null) await this.look(project!);
  }

  /** At the end of the file, or in the program, with its own hour. */
  async undo() {
    const back = this.removed;
    if (!back) return;
    clearTimeout(this.#undoing);
    this.removed = null;
    const number = await this.#bridge.add(back.project, back.item.at, back.item.text, false);
    await this.load();
    if (back.project !== null && this.kept.files[back.project]) await this.#toFile(back.project, number);
  }

  gave(row: Row, session: string) {
    this.given = new Map(this.given).set(row.key, session);
  }

  async putAside() {
    await this.#bridge.putAside();
    await this.load();
  }

  /** What the page shows: the projects that have ideas or a file, in their order, and at the end
   * those for none. `only`: one project, also without an idea; null is „Без проект“. */
  groups(projects: Project[], only?: number | null): Group[] {
    const known = new Set(projects.map((p) => p.id));
    // One of a project that is off the list by now is still his.
    const of = (idea: Idea) => (idea.project !== null && known.has(idea.project) ? idea.project : null);
    const group = (project: Project | null): Group => {
      const id = project?.id ?? null;
      const ideas = this.kept.ideas.filter((idea) => of(idea) === id);
      const file = id === null ? null : (this.kept.files[id] ?? null);
      const read = id === null ? null : (this.read.get(id) ?? (file ? "reading" : null));
      const own = ideas.map(({ number, at, text }): Row => ({ key: `n${number}`, project: id, number, at, text, goes: this.#going.has(number) }));
      const seen = new Map<string, number>();
      const there = (read && typeof read === "object" && "items" in read ? read.items : []).map(({ at, text }): Row => {
        const name = `${id} ${at} ${text}`;
        const times = seen.get(name) ?? 0;
        seen.set(name, times + 1);
        return { key: `f${times} ${name}`, project: id, number: null, at, text, goes: false };
      });
      // What a sudden end left in both is one idea.
      const waits = file ? own.filter((one) => !there.some((other) => other.at === one.at && other.text === one.text)) : own;
      const why = ideas.find((idea) => idea.why)?.why ?? null;
      return { project, file, rows: [...waits.reverse(), ...there.reverse()].sort(byHour), waits: file ? waits.filter((one) => !one.goes).length : 0, why, read };
    };
    const wanted = only === undefined ? [...projects, null] : only === null ? [null] : projects.filter((p) => p.id === only);
    return wanted.map(group).filter((one) => only !== undefined || one.rows.length || one.file);
  }
}
