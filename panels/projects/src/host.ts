/** What the window does with each wish of the person. Nothing changes in the list until the window
 * gives a new one. When something cannot be done, the call throws a sentence for the person. */
export interface Host {
  open(project: number): void | Promise<void>;
  add(): void | Promise<void>;
  setFavourite(project: number, favourite: boolean): void | Promise<void>;
  /** Puts a favourite at this place among the favourites, the first being 0. It may be left out:
   * then the favourites cannot be put in order. */
  moveFavourite?(project: number, to: number): void | Promise<void>;
  /** `null` takes it out. A name that no project has yet is a new group. */
  setGroup(project: number, group: string | null): void | Promise<void>;
  renameGroup(from: string, to: string): void | Promise<void>;
  foldGroup(group: string, folded: boolean): void | Promise<void>;
  /** What was kept of its files, and the way back. It may be left out. */
  versions?(project: number): void | Promise<void>;
  /** The copies of it in which sessions work, and the way to take from them. It may be left out. */
  copies?(project: number): void | Promise<void>;
  /** All of the project into one file. It may be left out: then the menu has no such row. */
  save?(project: number): void | Promise<void>;
  /** Shows what Project Harness would write in the project; writes nothing. It may be left out too. */
  harness?(project: number): void | Promise<void>;
  /** Its settings, its helpers, its ideas; and its tab is closed. Each may be left out too. */
  settings?(project: number): void | Promise<void>;
  helpers?(project: number): void | Promise<void>;
  ideas?(project: number): void | Promise<void>;
  close?(project: number): void | Promise<void>;
  /** What goes with this project and what stays, in sentences, before it is asked. */
  goesWith(project: number): string | Promise<string>;
  /** Called only after a „yes“ to that question. */
  remove(project: number): void | Promise<void>;
}
