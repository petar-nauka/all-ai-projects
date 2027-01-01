import type { Text } from "@codemirror/state";
import * as bridge from "./bridge";
import type { Version } from "./bridge";
import type { Doc } from "./docs.svelte";

/** From the last change of a text to its draft, in milliseconds. */
const PAUSE = 1000;
/** From the first change that is in no draft, when the typing does not stop. */
const LONGEST = 10_000;
/** A letter is at least one byte, so a longer text is not sent only to be refused. The Rust side
 * counts the bytes: `DRAFT_LIMITS` in bridge/src/files.rs. */
const MOST = 5 * 1024 * 1024;

/** What the draft of a tab holds. */
interface Kept {
  path: string;
  text: Text;
  version: Version | null;
}

/** Keeps one draft for each tab whose text is not saved, and none for the others. */
export class Drafts {
  #kept = new Map<Doc, Kept>();
  #waits = new Map<Doc, { timer: number; since: number }>();
  #coming = new Set<Doc>();
  /** One thing after another for the whole project: after a rename, a name can pass from one
   * tab to another. */
  #line: Promise<void> = Promise.resolve();
  /** Some drafts of the last time were not read. A tab may then have one that nobody saw. */
  missed = false;

  /** `open` answers whether a tab is still there. */
  constructor(
    readonly root: number,
    readonly open: (doc: Doc) => boolean,
  ) {}

  /** The draft of a tab is on its way from the disk. Until it is here, nothing replaces it. */
  expects(doc: Doc) {
    this.#coming.add(doc);
  }

  /** It is here, and the tab shows it; or `path` is null and there is none. */
  came(doc: Doc, path: string | null) {
    this.#coming.delete(doc);
    if (path !== null) this.#kept.set(doc, { path, text: doc.state.doc, version: doc.version });
  }

  /** The draft on the disk is the text of the tab as it is now. */
  holds(doc: Doc) {
    const kept = this.#kept.get(doc);
    return kept?.text === doc.state.doc && kept.version === doc.version && kept.path === doc.path;
  }

  /** Called after everything that can change a text or what it is compared with. */
  changed(doc: Doc) {
    if (this.#coming.has(doc)) return;
    if (!doc.unsaved) {
      if (this.#kept.has(doc) || this.#waits.has(doc) || doc.undrafted) this.now(doc);
      return;
    }
    if (this.holds(doc)) return;
    const waits = this.#waits.get(doc);
    clearTimeout(waits?.timer);
    const since = waits?.since ?? Date.now();
    const wait = Math.max(0, Math.min(PAUSE, since + LONGEST - Date.now()));
    this.#waits.set(doc, { since, timer: setTimeout(() => this.now(doc), wait) });
  }

  now(doc: Doc) {
    if (this.#coming.has(doc)) return;
    clearTimeout(this.#waits.get(doc)?.timer);
    this.#waits.delete(doc);
    this.#line = this.#line.then(() => this.#meet(doc));
  }

  /** Ends when all that was asked for until now is done. */
  settled() {
    return this.#line;
  }

  /** Whether there is a draft for this path. When that cannot be told, it throws why. */
  async #lies(path: string) {
    try {
      await bridge.readDraft(this.root, path);
      return true;
    } catch (e) {
      if (bridge.isProblem(e) && e.code === "notFound") return false;
      throw e;
    }
  }

  /** Makes the draft on the disk what it should be now. */
  async #meet(doc: Doc) {
    const had = this.#kept.get(doc);
    const wanted = doc.unsaved && this.open(doc);
    if (wanted) {
      if (this.holds(doc)) return;
      const { path, version, bom, endings } = doc;
      const text = doc.state.doc;
      try {
        if (text.length > MOST) throw { code: "draftTooLarge" };
        if (this.missed && had?.path !== path && (await this.#lies(path))) throw { code: "draftOlder" };
        await bridge.writeDraft(this.root, { path, text: text.toString(), bom, endings, version: version! });
      } catch (e) {
        doc.undrafted = bridge.explain(e);
        return; // an earlier draft stays
      }
      this.#kept.set(doc, { path, text, version });
      doc.drafted = new Date();
      doc.restored = false;
      doc.undrafted = null;
      if (!had || had.path === path) return;
    } else {
      doc.undrafted = null;
      if (!had) return;
    }
    try {
      await bridge.removeDraft(this.root, had.path);
    } catch (e) {
      // It comes back at the next start, at worst.
      if (!bridge.isProblem(e) || e.code !== "unknownRoot") console.error("removeDraft", e);
      return;
    }
    if (wanted) return;
    this.#kept.delete(doc);
    doc.drafted = null;
    doc.restored = false;
  }
}
