import * as bridge from "./bridge";
import type { Row, Seen } from "./bridge";
import { join, moved, parentOf } from "./paths";
import { W } from "./words";

interface Level {
  rows: Row[];
  /** How the folder looked when it was read. */
  stamp: string;
  problem?: string;
}

/** One line of the tree: something in a folder, or a word on why there is nothing. */
export type Line = { path: string; depth: number } & ({ row: Row; note?: undefined } | { row?: undefined; note: string });

/** The open folders of one root. It outlives the component that shows it. */
export class Tree {
  selected = $state<string | null>(null);
  /** How far the list is scrolled. */
  top = 0;
  // Replaced, never changed inside: ten thousand rows must not each be watched.
  #levels = $state.raw(new Map<string, Level>());
  #open = $state.raw(new Set<string>());
  #reading = new Map<string, symbol>();
  /** Changes that were told while the folder was being read. */
  #told = new Map<string, string>();

  constructor(readonly root: number) {}

  lines = $derived.by(() => {
    const out: Line[] = [];
    const walk = (folder: string, depth: number) => {
      const level = this.#levels.get(folder);
      const note = !level ? W.tree.reading : (level.problem ?? (level.rows.length ? null : W.tree.empty));
      if (note) out.push({ path: `${folder}/`, depth, note });
      for (const row of level?.rows ?? []) {
        const path = join(folder, row.name);
        out.push({ path, depth, row });
        if (row.kind === "folder" && this.#open.has(path)) walk(path, depth + 1);
      }
    };
    walk("", 0);
    return out;
  });

  /** The folders whose contents are on the screen. */
  shown = $derived(["", ...this.#open]);

  /** Follows what other programs do in these folders, until the function it gives is called. */
  watch(folders: string[]) {
    const items = folders.map((path) => ({ path, stamp: this.#levels.get(path)?.stamp ?? "" }));
    return bridge.watch(this.root, "folders", items, (changes) => changes.forEach((c) => this.#follow(c)));
  }

  #follow({ path, stamp }: Seen) {
    if (this.#reading.has(path)) this.#told.set(path, stamp);
    else if (!stamp && path) this.closeFolder(path);
    else if (!stamp || stamp !== this.#levels.get(path)?.stamp) void this.#read(path);
  }

  isOpen(path: string) {
    return this.#open.has(path);
  }

  /** Reads the root, if it was not read yet. */
  start() {
    if (!this.#levels.has("") && !this.#reading.has("")) void this.#read("");
  }

  async openFolder(path: string) {
    if (path) this.#open = new Set(this.#open).add(path);
    await this.#read(path);
  }

  closeFolder(path: string) {
    const inside = (p: string) => p === path || p.startsWith(`${path}/`);
    this.#open = new Set([...this.#open].filter((p) => !inside(p)));
    this.#levels = new Map([...this.#levels].filter(([p]) => !inside(p)));
    for (const map of [this.#reading, this.#told]) for (const p of map.keys()) if (inside(p)) map.delete(p);
    if (this.selected?.startsWith(`${path}/`)) this.selected = path;
  }

  /** Reads all open folders again. */
  async refresh() {
    await Promise.all(["", ...this.#open].map((p) => this.#read(p)));
  }

  /** The folder in which something new is made. */
  get target() {
    const line = this.lines.find((l) => l.path === this.selected);
    if (!line?.row) return "";
    return line.row.kind === "folder" ? line.path : parentOf(line.path);
  }

  async create(kind: "file" | "folder", folder: string, name: string) {
    const path = join(folder, name);
    await (kind === "file" ? bridge.createFile : bridge.createFolder)(this.root, path);
    await this.openFolder(folder);
    this.selected = path;
    return path;
  }

  async rename(from: string, name: string) {
    const folder = parentOf(from);
    const to = join(folder, name);
    if (to === from) return to;
    await bridge.rename(this.root, from, to);
    this.#open = new Set([...this.#open].map((p) => moved(p, from, to)));
    this.#levels = new Map([...this.#levels].map(([p, l]) => [moved(p, from, to), l]));
    await this.#read(folder);
    this.selected = to;
    return to;
  }

  /** It went to the Recycle Bin. `next` is chosen in its place. */
  async deleted(path: string, next: string | null) {
    this.closeFolder(path);
    this.selected = next;
    await this.#read(parentOf(path));
  }

  async #read(folder: string) {
    const turn = Symbol();
    this.#reading.set(folder, turn);
    const current = () => this.#reading.get(folder) === turn;
    const put = (level: Level) => (this.#levels = new Map(this.#levels).set(folder, level));
    let rows: Row[] = [];
    try {
      const { stamp, whole } = await bridge.list(this.root, folder, (part) => {
        const first = rows.length === 0;
        rows = rows.concat(part);
        // The first rows are shown at once, the rest together. An older list stays until then.
        if (first && current() && !this.#levels.get(folder)?.rows.length) put({ rows, stamp: "" });
      });
      if (!current()) return;
      // With no stamp the next word of the watch reads it again.
      if (!whole) return put({ rows, stamp: "", problem: W.tree.notWhole });
      put({ rows, stamp });
      // What was chosen and is gone is not chosen any more.
      const { selected } = this;
      if (selected && parentOf(selected) === folder && !rows.some((r) => join(folder, r.name) === selected)) this.selected = null;
    } catch (e) {
      if (!current()) return;
      const gone = bridge.isProblem(e) && ["notFound", "folderGone"].includes(e.code);
      if (gone && folder) this.closeFolder(folder);
      else put({ rows: [], stamp: "", problem: bridge.explain(e) });
    } finally {
      if (current()) {
        this.#reading.delete(folder);
        const stamp = this.#told.get(folder);
        this.#told.delete(folder);
        if (stamp !== undefined) this.#follow({ path: folder, stamp });
      }
    }
  }
}
