// The forms of the buttons come with the panel: it asks no window for them.
import "../../../theme/controls.css";
import { toBin } from "./bridge";
import { Docs } from "./docs.svelte";
import { beside, type Going } from "./going";
import { InsideSearch } from "./inside.svelte";
import type { Proposal } from "./proposal";
import { Tree } from "./tree.svelte";

export { default as Editor } from "./Editor.svelte";
export type { Passage, Proposal } from "./proposal";
export type { Recipient, Session } from "./recipient";
/** For „Дай на сесия…“ in the menu of the tree. */
export { forTerminal, type TreeFile } from "./giving";
export { default as FileTree } from "./FileTree.svelte";
/** For the keys of the window that make the letters larger and smaller. */
export { filesLetters } from "./letters";
export { default as QuickOpen } from "./QuickOpen.svelte";
/** For a window that keeps the drafts itself. One that uses `docs.keepDrafts()` needs none. */
export { listDrafts, readDraft, removeDraft, writeDraft } from "./bridge";
export type { Draft, DraftList } from "./bridge";

/** The files of one project: its tree and its tabs. The window keeps one for each root and
 * gives it to both components. The texts live here, not on the page. */
export class ProjectFiles {
  readonly tree: Tree;
  readonly docs: Docs;
  readonly inside: InsideSearch;
  /** Who got the last excerpt or file. The next one is offered to the same. */
  recipient: string | null = null;

  /** `root` is the number that `app.files().allow(&folder)` gave on the Rust side. */
  constructor(readonly root: number) {
    this.tree = new Tree(root);
    this.docs = new Docs(root);
    this.inside = new InsideSearch(root);
  }

  /** Shows a text that a session proposes for a file, or for a passage of it, beside the text of
   * now. Only on a press of the reader: it takes the place of the text on the screen. Nothing is
   * written: what is accepted becomes text that is not saved. */
  propose(proposal: Proposal) {
    return this.docs.propose(proposal);
  }

  /** Puts a file or a folder in the Recycle Bin of Windows, after the question that named `asked`.
   * When that fails, the tree shows what is on the disk. */
  async toBin(path: string, asked: Going) {
    const next = beside(this.tree.lines, path);
    try {
      await toBin(this.root, path, asked);
    } catch (e) {
      await this.tree.refresh();
      throw e;
    }
    this.docs.deleted(path);
    await this.tree.deleted(path, next);
  }
}
