import { isolateHistory } from "@codemirror/commands";
import { EditorState, type StateEffect, type Text } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import * as bridge from "./bridge";
import type { Draft, Encoding, Endings, Reading, Seen, Shown, TextFile, Version } from "./bridge";
import { Drafts } from "./drafts";
import { extensions } from "./look";
import { isDrawing, isPage, isPicture, join, moved, nameOf, parentOf, split, within } from "./paths";
import { received, type Proposal, type Waiting } from "./proposal";
import { W } from "./words";

/** Why a save did not go through and needs a choice. */
export type Conflict =
  | { why: "changed"; disk: TextFile }
  | { why: "gone" }
  /** The file on disk became something that is not opened for editing. */
  | { why: "unreadable" };

/** A place in a text: the line from 1, and what to select in it. */
export interface Place {
  number: number;
  column: number;
  length: number;
}

/** One tab. */
export class Doc {
  path = $state("");
  as = $state<"waiting" | "text" | "view" | "failed">("waiting");
  unsaved = $state(false);
  saving = $state(false);
  problem = $state<string | null>(null);
  conflict = $state.raw<Conflict | null>(null);
  /** What another program did while this text was not saved, or that the file is gone. */
  news = $state<"changed" | "gone" | null>(null);
  /** When the text of the disk was last taken by itself, until something is typed. */
  followed = $state<Date | null>(null);
  /** When another program last changed the file, while there is a difference to look at. */
  changed = $state<Date | null>(null);
  /** What stands in the place of the text: the text, or a comparison of it with the text from
   * before or with the first proposal. A conflict goes before all of them. */
  face = $state<"text" | "disk" | "proposal">("text");
  /** What sessions propose for it, the oldest first. */
  proposals = $state.raw<Waiting[]>([]);
  /** When the draft of this text was last written. */
  drafted = $state<Date | null>(null);
  /** The text came from a draft, and nothing newer was written since. */
  restored = $state(false);
  /** Why there is no draft of the text as it is now. */
  undrafted = $state<string | null>(null);
  /** Something is selected in the text. */
  marked = $state(false);
  /** Goes up when the editor must show the tab anew. */
  stamp = $state(0);
  /** Goes up with every change of the text. */
  edits = $state(0);

  bom = $state(false);
  endings = $state<Endings>("none");
  /** Only for viewing: the reason, and what is shown. */
  why = $state<"notUtf8" | "tooLarge">("notUtf8");
  encoding = $state<Encoding>("utf-8");
  size = $state(0);
  truncated = $state(false);
  /** It is a picture. Then `as` is "view", there is no text, and `edits` goes up when the file
   * changed. */
  picture = $state(false);
  /** It has the name of a picture and is none. */
  odd = $state(false);

  // Of the editor, always current, also while another tab is in front.
  state = EditorState.create();
  scroll: StateEffect<unknown> | null = null;
  /** What the file holds. Null when that is not known: then the text here counts as different. */
  saved: Text | null = this.state.doc;
  /** The text as the reader last had it: opened, saved, or seen in a comparison. In memory only.
   * It shares with `state.doc` all that is the same in both. */
  before: Text | null = null;
  version: Version | null = null;
  again = false;
  /** How the file looked when it was read, to know a change that is already here. */
  seen = "";
  /** A change that was told and not looked at yet. */
  told: string | null = null;
  looking = false;
  refused = 0;
  /** Ends when the file was read, or did not open. */
  ready: Promise<void> = Promise.resolve();
  /** It did not open because it is not there. */
  missing = false;

  constructor(path: string) {
    this.path = path;
  }

  /** The text and the selection as they are now. */
  take(state: EditorState) {
    this.state = state;
    this.marked = !state.selection.main.empty;
  }

  get name() {
    return nameOf(this.path);
  }

  /** The text is not that of the file. */
  get mine() {
    return !this.saved || !this.state.doc.eq(this.saved);
  }
}

/** The tabs of one root. They outlive the component that shows them, with the texts in them. */
export class Docs {
  all = $state.raw<Doc[]>([]);
  front = $state.raw<Doc | null>(null);
  /** The last text that was saved here, a new object each time. */
  saved = $state.raw<{ path: string } | null>(null);
  /** The tab that is being closed with text that is not saved. */
  asking = $state.raw<Doc | null>(null);
  /** The editor on the page, if there is one, and the tab it shows. */
  shown: { view: EditorView; doc: Doc } | null = null;

  /** The drafts of the last time that did not come back, or why none did. */
  lost = $state.raw<{ damaged: number; unreadable: number; problem: string | null } | null>(null);
  #drafts: Drafts | null = null;

  constructor(readonly root: number) {}

  /** The tabs whose text is not saved. The window asks before it closes. */
  unsaved = $derived.by(() => this.all.filter((d) => d.unsaved));

  /** A Markdown text is shown as it will look, beside the text. */
  preview = $state(false);
  /** An HTML file is shown as the page, an SVG as the picture, in place of the text. It is not
   * kept from one start to the next: a page that brings the window to a stop would do it again. */
  drawn = $state(false);

  /** Opens a file, or brings its tab to the front, and goes to a place in it. */
  async open(path: string, place?: Place) {
    if (place && (isPage(path) || isDrawing(path))) this.drawn = false; // the place is in the text
    const known = this.all.find((d) => d.path === path);
    if (known) {
      this.front = known;
      if (place) this.#go(known, place);
      return;
    }
    const doc = this.#add(path);
    this.front = doc;
    await doc.ready;
    if (place && doc.as !== "failed") this.#go(doc, place, false);
    void this.#catchUp(doc);
  }

  #add(path: string) {
    const doc = new Doc(path);
    this.all = [...this.all, doc];
    doc.ready = this.#read(doc);
    return doc;
  }

  async #read(doc: Doc) {
    try {
      if (await this.#picture(doc)) return;
      const reading = await bridge.read(this.root, doc.path);
      if (reading.as === "text") {
        this.#fill(doc, reading);
        this.#had(doc);
      } else await this.#fillView(doc, reading, "utf-8");
    } catch (e) {
      doc.as = "failed";
      doc.problem = bridge.explain(e);
      doc.missing = bridge.isProblem(e) && ["notFound", "folderGone"].includes(e.code);
    }
  }

  /** Whether the file is a picture now. Then the tab shows it. */
  async #picture(doc: Doc) {
    if (!isPicture(doc.path)) return false;
    const { path } = doc;
    const about = await bridge.about(this.root, path);
    // Renamed or typed in meanwhile: the text here is not thrown away.
    if (doc.path !== path || doc.unsaved || doc.saving) return false;
    doc.odd = !about.picture;
    if (!about.picture) {
      doc.picture = false;
      return false;
    }
    if (!doc.picture) this.#start(doc, "", true);
    doc.picture = true;
    doc.size = about.size;
    doc.seen = about.stamp;
    doc.truncated = false;
    doc.news = null;
    doc.problem = null;
    doc.edits++;
    doc.as = "view";
    this.#compare(doc);
    return true;
  }

  /** From here on every text that is not saved has a draft, and those of the last time are open
   * again. The window calls it once, after it has opened its own tabs. Without it there are no
   * drafts. */
  async keepDrafts() {
    if (this.#drafts) return;
    const drafts = (this.#drafts = new Drafts(this.root, (doc) => this.all.includes(doc)));
    try {
      const { drafts: list, damaged, unreadable } = await bridge.listDrafts(this.root);
      const old = list.sort((a, b) => a.written - b.written).map(({ path, written }) => {
        const known = this.all.find((d) => d.path === path);
        const doc = known ?? this.#add(path);
        drafts.expects(doc);
        return { doc, known: !!known, written };
      });
      this.front ??= old.at(-1)?.doc ?? null;
      const back = await Promise.all(old.map((one) => this.#restore(drafts, one)));
      const failed = unreadable + back.filter((came) => !came).length;
      drafts.missed = failed > 0;
      if (damaged || failed) this.lost = { damaged, unreadable: failed, problem: null };
    } catch (e) {
      drafts.missed = true;
      const none = bridge.isProblem(e) && e.code === "noDrafts";
      const what = none ? W.editor.noDrafts : W.editor.draftsFailed;
      this.lost = { damaged: 0, unreadable: 0, problem: `${what} ${bridge.explain(e)}` };
    }
    for (const doc of this.all) drafts.changed(doc);
  }

  /** Writes the drafts that are still to be written, and answers with the tabs whose text is
   * neither saved nor in a draft. Before the window or the project closes. */
  async keepNow(): Promise<Doc[]> {
    const drafts = this.#drafts;
    if (!drafts) return this.unsaved;
    for (const doc of this.all) if (doc.unsaved) drafts.now(doc);
    await drafts.settled();
    return this.unsaved.filter((d) => !drafts.holds(d));
  }

  async #restore(drafts: Drafts, { doc, known, written }: { doc: Doc; known: boolean; written: number }) {
    let draft: Draft;
    try {
      [draft] = await Promise.all([bridge.readDraft(this.root, doc.path), doc.ready]);
    } catch {
      drafts.came(doc, null);
      if (!known) this.#remove(doc);
      return false;
    }
    if (!this.all.includes(doc)) return true; // closed meanwhile: it comes the next time
    if (doc.as === "text") {
      const changed = doc.version?.sha256 !== draft.version.sha256;
      const same = doc.state.doc.toString() === draft.text;
      this.#put(doc, draft.text);
      if (changed && !same) {
        // A save goes over the version that the draft was taken from, so it meets the other one.
        doc.version = draft.version;
        doc.seen = "";
        doc.news = "changed";
      }
    } else {
      const { as, missing } = doc;
      this.#start(doc, draft.text, false);
      doc.as = "text";
      doc.saved = null;
      doc.version = draft.version;
      doc.seen = "";
      doc.bom = draft.bom;
      doc.endings = draft.endings;
      if (as === "view") doc.news = "changed";
      else if (missing) doc.news = "gone";
      // It is there and did not open: it is looked at until it does.
      else doc.told = " ";
      if (missing) doc.problem = null;
      else if (as === "failed") doc.refused = 1;
    }
    doc.restored = true;
    doc.drafted = new Date(written);
    drafts.came(doc, draft.path);
    this.#compare(doc);
    void this.#catchUp(doc);
    return true;
  }

  /** The editor itself takes the keyboard for a file that has just been read, if it may. */
  #go(doc: Doc, { number, column, length }: Place, keyboard = true) {
    const line = doc.state.doc.line(Math.min(number, doc.state.doc.lines));
    const anchor = Math.min(line.from + column, line.to);
    const head = Math.min(anchor + length, line.to);
    const scroll = EditorView.scrollIntoView(anchor, { y: "center" });
    const go = { selection: { anchor, head }, effects: scroll };
    if (this.shown?.doc === doc) {
      this.shown.view.dispatch(go);
      if (keyboard) this.shown.view.focus();
    } else {
      doc.take(doc.state.update(go).state);
      doc.scroll = scroll;
    }
  }

  paths = $derived(this.all.map((d) => d.path));

  /** Follows what other programs do with these files, until the function it gives is called. Of
   * one that was gone the first look tells what is there: it may have come back as it was. */
  watch(paths: string[]) {
    const items = this.all.filter((d) => paths.includes(d.path)).map((d) => ({ path: d.path, stamp: d.news === "gone" ? "" : d.seen }));
    return bridge.watch(this.root, "files", items, (changes) => changes.forEach((c) => this.#tell(c)));
  }

  #tell({ path, stamp }: Seen) {
    const doc = this.all.find((d) => d.path === path);
    if (!doc) return;
    doc.told = stamp;
    void this.#catchUp(doc);
  }

  /** Looks at the last change that was told, when nothing else is being done with the tab. */
  async #catchUp(doc: Doc) {
    const busy = () => doc.as === "waiting" || doc.saving || doc.looking || doc.conflict !== null;
    while (doc.told !== null && !busy() && this.all.includes(doc)) {
      const { told } = doc;
      doc.told = null;
      if (told && told === doc.seen) {
        if (doc.news) this.#settle(doc); // it is back as it was
        continue;
      }
      doc.looking = true;
      try {
        if (told) await this.#look(doc, told);
        else this.#gone(doc);
      } finally {
        doc.looking = false;
      }
    }
  }

  #gone(doc: Doc) {
    doc.news = "gone";
    this.#compare(doc);
  }

  /** The file on disk is not what this tab was read from. */
  async #look(doc: Doc, told: string) {
    const { version, edits, path } = doc;
    let disk: Reading;
    let view: Shown | null = null;
    try {
      if (!(doc.as === "text" && doc.mine) && (await this.#picture(doc))) {
        doc.refused = 0;
        doc.followed = new Date();
        return;
      }
      disk = await bridge.read(this.root, path);
      if (disk.as !== "text") view = await bridge.view(this.root, path, doc.encoding);
    } catch (e) {
      // A program that is still writing can keep the file for itself. Gone is told by itself.
      const code = bridge.isProblem(e) ? e.code : "";
      if (code === "locked") {
        if (++doc.refused === 3 && doc.as !== "failed") doc.problem = W.editor.held;
        setTimeout(() => {
          doc.told ??= told;
          void this.#catchUp(doc);
        }, 1000);
      } else if (doc.as !== "failed" && !["notFound", "folderGone", "unknownRoot"].includes(code)) {
        doc.problem = W.editor.notRead(bridge.explain(e));
      }
      return;
    }
    if (doc.refused) doc.problem = null;
    doc.refused = 0;
    // Saved, typed in or renamed while the disk was read: what was read is compared anew.
    if (doc.saving || doc.version !== version || doc.edits !== edits || doc.path !== path) {
      doc.told ??= told;
      return;
    }
    if (disk.as === "text") this.#meetText(doc, disk);
    else if (doc.as === "text" && doc.mine) doc.news = "changed";
    else if (doc.as === "view" && doc.why === disk.as) this.#follow(doc, view!);
    else {
      if (doc.as !== "failed") this.#changed(doc, true);
      doc.news = null;
      doc.why = disk.as;
      this.#showView(doc, view!, doc.encoding);
      doc.followed = new Date();
      this.#compare(doc);
    }
  }

  #meetText(doc: Doc, disk: TextFile) {
    if (doc.as !== "text") {
      const { as } = doc;
      doc.problem = null;
      doc.news = null;
      this.#fill(doc, disk);
      doc.followed = new Date();
      if (as === "failed") this.#had(doc);
      else this.#changed(doc);
    } else if (disk.version.sha256 === doc.version?.sha256) {
      doc.version = disk.version;
      if (!doc.saved || doc.news) doc.saved = doc.state.toText(disk.text);
      this.#settle(doc);
      doc.seen = disk.version.stamp;
    } else if (disk.text === doc.state.doc.toString()) {
      const { mine } = doc;
      this.#adopt(doc, disk, doc.state.doc);
      if (mine) this.#had(doc);
    } else if (!doc.mine) {
      doc.before ??= doc.state.doc;
      this.#put(doc, disk.text);
      this.#adopt(doc, disk, doc.state.doc);
      doc.followed = new Date();
      this.#changed(doc);
    } else {
      doc.saved ??= doc.state.toText(disk.text);
      doc.news = "changed";
    }
  }

  /** Takes a new beginning of a file that is only for viewing. */
  #follow(doc: Doc, view: Shown) {
    this.#facts(doc, view);
    doc.news = null;
    const same = view.text === doc.state.doc.toString();
    if (!same || view.truncated) this.#changed(doc, true);
    if (same) return;
    this.#put(doc, view.text);
    doc.followed = new Date();
  }

  /** The reader has this text now: the next change is compared with it. */
  #had(doc: Doc, text = doc.state.doc) {
    doc.before = text;
    this.#same(doc);
  }

  #same(doc: Doc) {
    doc.changed = null;
    if (doc.face === "disk") doc.face = "text";
  }

  /** The text of the disk came in. With `view` it is only for viewing and is not compared. */
  #changed(doc: Doc, view = false) {
    if (!view && doc.before?.eq(doc.state.doc)) return this.#same(doc);
    doc.changed = new Date();
    if (view && doc.face === "disk") doc.face = "text";
  }

  /** The reader has heard that the file was changed, and keeps what is here. */
  heard(doc: Doc) {
    if (doc.as === "text") this.#had(doc);
    else this.#same(doc);
  }

  /** Shows a proposal of a session beside the text of its file, which is opened if it is not.
   * Nothing is written and the text stays as it is until the reader accepts. */
  async propose(proposal: Proposal) {
    const path = proposal.path.replaceAll("\\", "/");
    await this.open(path);
    const doc = this.all.find((d) => d.path === path);
    if (!doc) return; // closed while it was opened
    doc.proposals = [...doc.proposals, received(proposal)];
    doc.face = "proposal";
  }

  /** The end of a comparison: `text` comes in place of `now`, as text that is not saved, and
   * Ctrl+Z brings `now` back. When the text is no longer `now`, nothing is done. */
  take(doc: Doc, now: Text, text: Text) {
    if (doc.as !== "text" || doc.state.doc !== now) return;
    if (!text.eq(now)) {
      this.#put(doc, text.toString());
      doc.followed = null;
      this.#compare(doc);
    }
    if (doc.face === "proposal") this.refuse(doc);
    else this.#had(doc);
  }

  /** The first proposal goes, and the next one comes in its place. */
  refuse(doc: Doc) {
    doc.proposals = doc.proposals.slice(1);
    doc.face = doc.proposals.length ? "proposal" : "text";
  }

  /** Nothing on the disk differs from what this tab knows. */
  #settle(doc: Doc) {
    doc.news = null;
    this.#compare(doc);
  }

  /** Puts a text in place of the one that is here. Only what differs is touched, so the place
   * in the text stays. It is a step of its own: Ctrl+Z brings back what was here, and not
   * with it what was typed just before. */
  #put(doc: Doc, text: string) {
    const old = doc.state.doc.toString();
    const most = Math.min(old.length, text.length);
    let from = 0;
    while (from < most && old[from] === text[from]) from++;
    let same = 0;
    while (same < most - from && old[old.length - 1 - same] === text[text.length - 1 - same]) same++;
    const change = {
      changes: { from, to: old.length - same, insert: text.slice(from, text.length - same) },
      annotations: isolateHistory.of("full"),
    };
    if (this.shown?.doc === doc) this.shown.view.dispatch(change);
    else {
      doc.take(doc.state.update(change).state);
      doc.edits++; // the editor counts its own
    }
  }

  #fill(doc: Doc, file: TextFile) {
    this.#start(doc, file.text, false);
    doc.as = "text";
    this.#adopt(doc, file, doc.state.doc);
  }

  async #fillView(doc: Doc, reading: Exclude<Reading, { as: "text" }>, encoding: Encoding) {
    const view = await bridge.view(this.root, doc.path, encoding);
    doc.why = reading.as;
    this.#showView(doc, view, encoding);
  }

  #facts(doc: Doc, view: Shown) {
    doc.size = view.size;
    doc.truncated = view.truncated;
    doc.seen = view.stamp;
  }

  #showView(doc: Doc, view: Shown, encoding: Encoding) {
    doc.encoding = encoding;
    this.#facts(doc, view);
    this.#start(doc, view.text, true);
    doc.as = "view";
  }

  async viewAs(doc: Doc, encoding: Encoding) {
    doc.problem = null;
    try {
      this.#showView(doc, await bridge.view(this.root, doc.path, encoding), encoding);
    } catch (e) {
      doc.problem = bridge.explain(e);
    }
  }

  #start(doc: Doc, text: string, readOnly: boolean) {
    const follow = EditorView.updateListener.of((u) => {
      doc.take(u.state);
      if (!u.docChanged) return;
      doc.edits++;
      this.#compare(doc);
      if (doc.unsaved) doc.followed = null;
      if (doc.changed && doc.before?.eq(u.state.doc)) this.#same(doc); // back with Ctrl+Z
      if (doc.unsaved || doc.news !== "changed") return;
      // Mine was taken back with Ctrl+Z: now the text of the disk can come in.
      doc.told ??= " ";
      void this.#catchUp(doc);
    });
    doc.take(EditorState.create({ doc: text, extensions: [extensions(doc.name, readOnly), follow] }));
    doc.scroll = null;
    doc.stamp++;
  }

  #compare(doc: Doc) {
    doc.unsaved = doc.as === "text" && (doc.news === "gone" || doc.mine);
    this.#drafts?.changed(doc);
  }

  /** The file on disk now holds `text`, in this version. */
  #adopt(doc: Doc, file: Pick<TextFile, "bom" | "endings" | "version">, text: Text) {
    doc.version = file.version;
    doc.seen = file.version.stamp;
    doc.news = null;
    doc.bom = file.bom;
    doc.endings = file.endings;
    doc.saved = text;
    this.#compare(doc);
  }

  /** Answers whether the text is on the disk now. */
  async save(doc: Doc): Promise<boolean> {
    if (doc.as !== "text" || doc.conflict) return false;
    if (doc.saving) {
      doc.again = true;
      return false;
    }
    if (!doc.unsaved) return true;
    await this.#write(doc, doc.version!);
    if (doc.again) {
      doc.again = false;
      return this.save(doc);
    }
    return !doc.unsaved;
  }

  async #write(doc: Doc, over: Version) {
    const text = doc.state.doc;
    await this.#work(doc, async () => {
      try {
        const version = await bridge.save(this.root, doc.path, over, text.toString());
        this.saved = { path: doc.path };
        this.#adopt(doc, { version, bom: doc.bom, endings: doc.endings }, text);
        this.#had(doc, text);
        doc.conflict = null;
      } catch (e) {
        const code = bridge.isProblem(e) ? e.code : "";
        if (!["conflict", "notFound", "folderGone", "notUtf8"].includes(code)) throw e;
        await this.#meet(doc);
      }
    });
  }

  /** Looks at what is on the disk in place of the version that was read. */
  async #meet(doc: Doc) {
    doc.news = "changed";
    try {
      const disk = await bridge.read(this.root, doc.path);
      if (disk.as !== "text") {
        doc.conflict = { why: "unreadable" };
      } else if (disk.text === doc.state.doc.toString()) {
        // The other program wrote the same text: there is nothing to choose.
        this.#adopt(doc, disk, doc.state.doc);
        this.#had(doc);
        doc.conflict = null;
      } else {
        doc.conflict = { why: "changed", disk };
      }
    } catch (e) {
      if (!bridge.isProblem(e) || !["notFound", "folderGone"].includes(e.code)) throw e;
      doc.conflict = { why: "gone" };
      this.#gone(doc);
    }
  }

  /** Shows the difference and the ways out, without a save. */
  async choose(doc: Doc) {
    await this.#work(doc, () => this.#meet(doc));
  }

  async #work(doc: Doc, work: () => Promise<void>) {
    if (doc.saving) return;
    doc.saving = true;
    doc.problem = null;
    try {
      await work();
    } catch (e) {
      doc.problem = bridge.explain(e);
    } finally {
      doc.saving = false;
    }
    void this.#catchUp(doc);
  }

  /** Writes my text over the version whose difference was shown, and over no other. */
  async writeMine(doc: Doc) {
    const { conflict } = doc;
    if (conflict?.why !== "changed") return;
    const { bom, endings, version } = conflict.disk;
    doc.bom = bom;
    doc.endings = endings;
    await this.#write(doc, version);
  }

  /** Makes a file that is gone again, with my text. */
  async makeAgain(doc: Doc) {
    await this.#work(doc, async () => {
      const text = doc.state.doc;
      try {
        const version = await this.#create(doc, doc.path, text);
        this.#adopt(doc, { version, bom: doc.bom, endings: doc.endings }, text);
        this.#had(doc, text);
        doc.conflict = null;
      } catch (e) {
        if (!bridge.isProblem(e) || e.code !== "alreadyExists") throw e;
        await this.#meet(doc);
      }
    });
  }

  /** Puts my text in a new file beside this one. This tab then shows what is on the disk. */
  async saveCopy(doc: Doc) {
    const { conflict } = doc;
    if (!conflict) return;
    let copy = "";
    await this.#work(doc, async () => {
      copy = await this.#newCopy(doc);
    });
    if (!copy) return;
    if (conflict.why === "changed") {
      this.takeDisk(doc);
    } else {
      this.#remove(doc);
      if (conflict.why === "unreadable") await this.open(doc.path);
    }
    await this.open(copy);
  }

  /** Writes a new file. The folders that went away with the old one are made again. */
  async #create(doc: Doc, path: string, text: Text) {
    const create = () => bridge.createText(this.root, path, text.toString(), doc.bom, doc.endings);
    try {
      return await create();
    } catch (e) {
      if (!bridge.isProblem(e) || e.code !== "folderGone") throw e;
    }
    const names = parentOf(path).split("/");
    for (let n = 1; n <= names.length; n++) {
      try {
        await bridge.createFolder(this.root, names.slice(0, n).join("/"));
      } catch (e) {
        if (!bridge.isProblem(e) || e.code !== "alreadyExists") throw e;
      }
    }
    return create();
  }

  async #newCopy(doc: Doc) {
    const [stem, extension] = split(doc.name);
    for (let n = 1; ; n++) {
      const path = join(parentOf(doc.path), `${n > 1 ? W.editor.copyNumber(stem, n) : W.editor.copy(stem)}${extension}`);
      try {
        await this.#create(doc, path, doc.state.doc);
        return path;
      } catch (e) {
        if (!bridge.isProblem(e) || e.code !== "alreadyExists") throw e;
      }
    }
  }

  /** Takes the text from the disk. Ctrl+Z brings mine back. */
  takeDisk(doc: Doc) {
    if (doc.conflict?.why !== "changed") return;
    const { disk } = doc.conflict;
    this.#put(doc, disk.text);
    this.#adopt(doc, disk, doc.state.doc);
    this.#had(doc);
    doc.conflict = null;
    void this.#catchUp(doc);
  }

  /** Back to the editor. Nothing is written and the text stays unsaved. */
  notNow(doc: Doc) {
    doc.conflict = null;
    doc.problem = null;
    void this.#catchUp(doc);
  }

  /** Closes a tab, or asks first. */
  close(doc: Doc) {
    if (doc.unsaved) {
      this.front = doc;
      this.asking = doc;
    } else {
      this.#remove(doc);
    }
  }

  async answer(what: "save" | "drop" | "stay") {
    const doc = this.asking;
    this.asking = null;
    if (!doc || what === "stay") return;
    if (what === "drop" || (await this.save(doc))) this.#remove(doc);
  }

  #remove(doc: Doc) {
    const at = this.all.indexOf(doc);
    this.all = this.all.filter((d) => d !== doc);
    if (this.front === doc) this.front = this.all[at] ?? this.all[at - 1] ?? null;
    this.#drafts?.now(doc);
  }

  /** Something was renamed: the tabs follow. */
  moved(from: string, to: string) {
    for (const doc of this.all) {
      const path = moved(doc.path, from, to);
      if (path === doc.path) continue;
      doc.path = path;
      this.#drafts?.now(doc);
    }
  }

  /** Something went to the Recycle Bin: its tabs close. One with text that is not saved stays
   * and says that the file is gone. */
  deleted(path: string) {
    for (const doc of this.all.filter((d) => within(d.path, path))) {
      if (doc.unsaved) this.#gone(doc);
      else this.#remove(doc);
    }
  }

  async saveAll() {
    for (const doc of this.unsaved) {
      if (await this.save(doc)) continue;
      this.front = doc;
      return false;
    }
    return true;
  }
}
