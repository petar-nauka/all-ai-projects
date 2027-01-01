// The files of a project, from the panel in project-desk/panels/files.
import { ProjectFiles } from "../../../panels/files/src";
import type { OpenFiles } from "./desk";
import { W } from "./words";

type Docs = ProjectFiles["docs"];
export type Doc = Docs["all"][number];

/** The files of one project while its tab is open. The texts that are not saved are in it,
 * and it is there also when another project is in front. */
export class Opened {
  readonly files: ProjectFiles;
  /** What stands in the tree in place of what is in the folder: that it is empty, or not there. */
  #instead = $derived.by(() => this.files.tree.lines[0]?.note);
  #settled = $state(false);
  /** Ends when all that was open the last time is open again, or did not open. */
  readonly restored: Promise<void>;
  #before: Doc[] = [];
  #end: () => void;

  /** `root` and `before` are the answer of the Rust side. `reveal` is called when a file is
   * opened, `keep` when something else is open than before, `folder` when the folder itself may
   * have gone or come back. */
  constructor(root: number, before: OpenFiles, reveal: () => void, keep: (now: OpenFiles) => void, folder: () => void) {
    this.files = new ProjectFiles(root);
    const { tree, docs } = this.files;
    const reading = ["", ...before.folders].map((folder) => tree.openFolder(folder));
    reading.push(...before.files.map((path) => docs.open(path)));
    this.#before = docs.all;
    docs.front = docs.all.find((d) => d.path === before.front) ?? docs.front;
    // After the tabs of the last time: a text that was not saved comes back into its own tab.
    reading.push(docs.keepDrafts());
    this.restored = Promise.all(reading).then(() => void (this.#settled = true));

    // The tree, Ctrl+P, the search and a link of the preview all open a file through this.
    const open = docs.open.bind(docs);
    docs.open = (path, place) => {
      reveal();
      return open(path, place);
    };

    let last = JSON.stringify(before);
    this.#end = $effect.root(() => {
      $effect(() => {
        const now: OpenFiles = {
          folders: tree.shown.filter(Boolean),
          files: docs.paths,
          front: docs.front?.path ?? null,
        };
        const text = JSON.stringify(now);
        if (text === last) return;
        last = text;
        keep(now);
      });
      let first = true;
      $effect(() => {
        void this.#instead;
        if (!this.#settled) return;
        if (!first) folder();
        first = false;
      });
    });
  }

  /** Those of the last time that did not open. */
  lost = $derived.by(() => this.files.docs.all.filter((d) => d.as === "failed" && this.#before.includes(d)));

  end() {
    this.#end();
  }
}

/** The state of the record of a file, for the bar at the bottom. */
export function record(doc: Doc): [kind: string, words: string] {
  const R = W.record;
  if (doc.as === "waiting") return ["waiting", R.waiting];
  if (doc.as === "failed") return ["failed", R.failed];
  if (doc.as === "view") return ["view", R.view];
  if (doc.saving) return ["saving", R.saving];
  if (doc.news === "changed") return ["changed", R.changed];
  if (doc.news === "gone") return ["gone", R.gone];
  return doc.unsaved ? ["unsaved", R.unsaved] : ["saved", R.saved];
}
