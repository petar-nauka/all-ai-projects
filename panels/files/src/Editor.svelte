<script lang="ts">
  import { EditorView } from "@codemirror/view";
  import { onMount, tick, untrack } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { inForce } from "../../keys/src/force.svelte";
  import { fromHere } from "../../keys/src/late";
  import type { Endings } from "./bridge";
  import Compare from "./Compare.svelte";
  import Difference from "./Difference.svelte";
  import Elsewhere from "./Elsewhere.svelte";
  import type { Doc } from "./docs.svelte";
  import { excerpt } from "./excerpt";
  import { excerptPut } from "./giving";
  import type { ProjectFiles, Recipient } from "./index";
  import Page from "./Page.svelte";
  import { isDrawing, isPage, size } from "./paths";
  import Picture from "./Picture.svelte";
  import Preview from "./Preview.svelte";
  import { passage, type Passage } from "./proposal";
  import QuickOpen from "./QuickOpen.svelte";
  import { holdsKeys } from "./holdsKeys";
  import SendExcerpt from "./SendExcerpt.svelte";
  import { clock, W, when } from "./words";

  interface Given {
    files: ProjectFiles;
    /** The sessions that can get an excerpt, the one to offer first at the top. */
    recipients?: Recipient[];
    /** Takes an excerpt for a session. When it does not, it throws an `Error` with the words
     * for the reader. Nothing else in this panel sends anything. Without it there is no
     * button to send. `from` is the marked part as it stood in the file, for a proposal that may
     * come back: it goes into `files.propose(…)` as `instead`, with its path. `waits` says, when the
     * session has it, whether the reader still waits for it: only then it comes to the front. */
    send?: (to: Recipient, text: string, from: Passage & { path: string }, waits: () => boolean) => Promise<void>;
  }
  let { files, recipients = [], send }: Given = $props();

  const docs = $derived(files.docs);
  const doc = $derived(docs.front);
  const written = $derived(doc && (doc.as === "text" || doc.as === "view") && !doc.picture && !doc.conflict && doc.face === "text" ? doc : null);
  /** A comparison stands in the place of the text. */
  const comparing = $derived(!!doc && doc.as !== "waiting" && !doc.conflict && doc.face !== "text");

  const markdown = $derived(!!written && /\.(md|markdown)$/i.test(written.name));
  const preview = $derived(markdown && docs.preview);
  /** What can be shown in place of its text. */
  const drawable = $derived(!written ? null : isPage(written.name) ? "page" : isDrawing(written.name) ? "drawing" : null);
  const drawn = $derived(docs.drawn ? drawable : null);

  /** A tab is never narrower; when all have shrunk to it and do not fit, the row can be moved. */
  const TAB = 96;
  let row: HTMLElement;
  let width = $state(0);
  const many = $derived(docs.all.length * TAB > width);

  // The tab in front is in sight, whoever opened it and however wide the window is.
  $effect(() => {
    void [docs.all.length, width, many, doc?.name, doc?.unsaved];
    void tick().then(() => {
      const tab = row?.querySelector<HTMLElement>(".front");
      if (!tab) return;
      const from = tab.offsetLeft - row.offsetLeft;
      const to = from + tab.offsetWidth;
      if (from < row.scrollLeft) row.scrollLeft = from;
      else if (to > row.scrollLeft + row.clientWidth) row.scrollLeft = to - row.clientWidth;
    });
  });

  const along = (way: 1 | -1) => row.scrollBy({ left: way * Math.max(TAB, row.clientWidth - TAB) });

  let editor: HTMLElement;
  let place: HTMLElement;
  let view: EditorView;
  let stamp = -1;
  let choosing = $state(false);
  let part = $state.raw<{ doc: Doc; text: string; dropped: number; from: Passage & { path: string } } | null>(null);
  /** What became of the last excerpt. */
  let handed = $state.raw<{ taken: boolean; says: string } | null>(null);
  /** The tabs whose text this editor shows now. */
  let holder: typeof docs | null = null;
  /** The file that was asked for and is still being read, and whether it may take the keyboard when
   * it comes. */
  let asked: { doc: Doc; may: ReturnType<typeof fromHere> } | null = null;

  onMount(() => {
    view = new EditorView({ parent: place });
    // Kept while it is scrolled: when the panel leaves the page it is too late to ask.
    view.scrollDOM.addEventListener("scroll", () => {
      const shown = holder?.shown;
      if (shown?.view === view) shown.doc.scroll = view.scrollSnapshot();
    });
    return () => {
      if (holder?.shown?.view === view) holder.shown = null;
      view.destroy();
    };
  });

  $effect(() => {
    if (doc?.as === "waiting") asked = { doc, may: fromHere() };
  });

  $effect(() => {
    const now = written;
    const newest = now?.stamp ?? -1;
    const of = docs;
    untrack(() => show(of, now, newest));
  });

  // Only while the editor is on the page. What changes meanwhile is noticed when it comes back.
  $effect(() => {
    const now = docs;
    const { paths } = docs;
    return untrack(() => now.watch(paths));
  });

  // The editor leaves the page, or shows another project.
  $effect(() => {
    const now = docs;
    return () => void now.keepNow();
  });

  function show(of: typeof docs, now: Doc | null, newest: number) {
    if (holder?.shown?.doc === now && holder === of && stamp === newest) return;
    if (holder) holder.shown = null;
    holder = of;
    stamp = newest;
    if (!now) return;
    view.setState(now.state);
    of.shown = { view, doc: now };
    if (now.scroll) view.dispatch({ effects: now.scroll });
    if (asked?.doc !== now || asked.may(editor)) view.focus();
    asked = null;
  }

  /** A question stands over the page. It cannot hold a key back from here: this listener is on the window too, and was there first. */
  const boxed = () => document.querySelector("dialog[open]") !== null;
  /** Before the text sees the key: one that was given to a command is no longer of the text. */
  function keys(e: KeyboardEvent) {
    if (e.defaultPrevented || part) return;
    const command = inForce.find(e);
    if (command?.startsWith("files.") && boxed()) {
      e.preventDefault();
    } else if (command === "files.send") {
      e.preventDefault();
      if (!choosing && !docs.asking) offer();
    } else if (command === "files.preview") {
      if (!(markdown || drawable)) return;
      e.preventDefault();
      look();
    } else if (command === "files.save") {
      e.preventDefault();
      // What a comparison shows is not what a save would write.
      if (doc && !docs.asking && !comparing) void docs.save(doc);
    } else if (command === "files.open") {
      e.preventDefault();
      choosing = true;
    }
  }

  function look() {
    if (markdown) docs.preview = !docs.preview;
    else docs.drawn = !docs.drawn;
  }

  function offer() {
    const found = send && written && !drawn && excerpt(written.path, written.state);
    if (!found) return;
    handed = null;
    part = { doc: written, ...found, from: { path: written.path, ...passage(written.state) } };
  }

  /** From the dialog back to the text, with the same marking. */
  async function back() {
    await tick(); // while the dialog is there, nothing behind it takes the focus
    const { anchor, head } = view.state.selection.main;
    const [from, to] = [view.domAtPos(anchor), view.domAtPos(head)];
    // Without this the browser puts its caret at the beginning, and the editor believes it.
    getSelection()?.setBaseAndExtent(from.node, from.offset, to.node, to.offset);
    view.focus();
  }

  async function hand(to: Recipient, text: string) {
    const mine = part!;
    try {
      await send!(to, text, mine.from, () => part === mine);
      handed = { taken: true, says: excerptPut(to.name, new Date()) };
      return null;
    } catch (e) {
      const why = e instanceof Error ? e.message : String(e);
      handed = { taken: false, says: W.excerpt.notPut(to.name, why) };
      return why;
    }
  }

  /** When the tab stays, the keyboard goes back to its text: the button that was pressed is gone with the question. */
  async function answer(what: "save" | "drop" | "stay") {
    const was = docs.asking;
    await docs.answer(what);
    await tick();
    if (was && docs.front === was && document.activeElement === document.body) void back();
  }

  function modal(dialog: HTMLDialogElement) {
    dialog.showModal();
  }

  const endings: Record<Exclude<Endings, "mixed">, string> = {
    none: "",
    lf: "LF",
    crLf: "CRLF",
    cr: "CR",
  };

  const facts = $derived.by(() => {
    if (!doc) return "";
    if (doc.picture) return "";
    if (doc.as === "view") return `${doc.encoding}, ${size(doc.size)}`;
    if (doc.as !== "text") return "";
    return ["UTF-8", doc.bom && "BOM", doc.endings === "mixed" ? W.editor.mixed : endings[doc.endings]].filter(Boolean).join(" · ");
  });
  const saying = $derived.by(() => {
    if (!doc) return "";
    if (doc.as === "waiting") return W.editor.opening;
    if (doc.as === "view") return W.editor.onlyView;
    if (doc.as === "failed") return W.editor.notOpened;
    if (doc.saving) return W.editor.saving;
    return doc.unsaved ? W.editor.stateNotSaved : W.editor.stateSaved;
  });
</script>

<svelte:window onkeydowncapture={keys} onblur={() => void docs.keepNow()} />

<div class="editor" data-letters="files" bind:this={editor}>
  <div class="top">
    <div class="line" bind:clientWidth={width}>
      {#if many}
        <button data-control="sign" data-do="tabs-left" aria-label={W.editor.tabsBefore} title={W.editor.tabsBefore} onclick={() => along(-1)}><Sign name="left" /></button>
      {/if}
      <div class="tabs" role="tablist" aria-label={W.editor.tabs} bind:this={row} onwheel={(e) => (row.scrollLeft += e.deltaY)}>
        {#each docs.all as tab (tab)}
          <div class={["tab", { front: tab === doc }]} data-doc={tab.path}>
            <button class="pick" role="tab" aria-selected={tab === doc} title={tab.path} onclick={() => (docs.front = tab)}>
              {#if tab.unsaved}<span class="dot" title={W.editor.notSaved}>●</span>{/if}<span class="name">{tab.name}</span>
            </button>
            <span class="end"
              ><button class="close" data-control="sign" data-do="close" aria-label={W.editor.close(tab.name)} title={W.editor.close(tab.name)} onclick={() => docs.close(tab)}
                ><Sign name="close" /></button
              ></span
            >
          </div>
        {/each}
      </div>
      {#if many}
        <button data-control="sign" data-do="tabs-right" aria-label={W.editor.tabsAfter} title={W.editor.tabsAfter} onclick={() => along(1)}><Sign name="right" /></button>
      {/if}
    </div>
    {#if doc}
      <div class="line">
        <span class="where" title={doc.path}><bdi>{doc.path}</bdi></span>
        {#if written && send && !drawn}
          <span class="send"
            ><button
              data-control="quiet"
              data-do="send"
              disabled={!written.marked}
              title={written.marked ? inForce.keys.title("files.send", W.editor.sendTitle) : W.editor.markFirst}
              onclick={offer}>{W.editor.send}</button
            ></span
          >
        {/if}
        {#if markdown || drawable}
          <button
            data-control="sign"
            data-do="preview"
            aria-label={W.editor.preview}
            aria-pressed={preview || !!drawn}
            title={inForce.keys.title("files.preview", W.editor.previewOf[drawable ?? "none"])}
            onclick={look}><Sign name="preview" /></button
          >
        {/if}
      </div>
    {/if}
  </div>

  {#if docs.lost}
    <div class="band" data-damaged role="alert">
      <span>
        {#if docs.lost.problem}{docs.lost.problem}{/if}
        {#if docs.lost.damaged}
          {W.editor.damaged(docs.lost.damaged)}
        {/if}
        {#if docs.lost.unreadable}
          {W.editor.unreadable(docs.lost.unreadable)}
        {/if}
      </span>
      <button data-control="quiet" onclick={() => (docs.lost = null)}>{W.editor.understood}</button>
    </div>
  {/if}

  {#if doc?.news && written && doc.as === "text"}
    <div class="band" data-news={doc.news} role="alert">
      {#if doc.news === "changed"}
        <span>{W.editor.changedUnsaved}</span>
        <button data-control="quiet" data-do="choose" disabled={doc.saving} onclick={() => docs.choose(doc)}>{W.editor.choose}</button>
      {:else}
        <span>{W.editor.goneUnsaved}</span>
        <button data-control="quiet" data-do="again" disabled={doc.saving} onclick={() => docs.makeAgain(doc)}>{W.editor.makeAgain}</button>
      {/if}
    </div>
  {:else if doc?.news === "gone" && doc.as === "view"}
    <div class="band" data-news="gone" role="alert"><span>{W.editor.gone}</span></div>
  {/if}

  {#if doc?.changed && !doc.news && !doc.conflict && doc.face === "text" && !doc.picture}
    <div class="band" data-changed role="status">
      <span>
        {W.editor.changed(when(doc.changed))}
        {#if doc.as === "view"}
          {doc.why === "tooLarge" ? W.editor.noCompareLarge : W.editor.noCompareCoding}
        {:else if !doc.before}
          {W.editor.noCompareBefore}
        {/if}
      </span>
      {#if doc.as === "text" && doc.before}
        <button data-control="quiet" data-do="compare" onclick={() => (doc.face = "disk")}>{W.editor.compare}</button>
      {/if}
      <button data-control="quiet" data-do="heard" onclick={() => (docs.heard(doc), view.focus())}>{W.editor.hide}</button>
    </div>
  {/if}
  {#if doc?.proposals.length && !doc.conflict && doc.face === "text"}
    <div class="band" data-waiting role="status">
      <span>{W.editor.proposed(doc.proposals[0]!.by)}</span>
      <button data-control="quiet" data-do="proposal" onclick={() => (doc.face = "proposal")}>{W.editor.seeProposal}</button>
    </div>
  {/if}

  {#if written?.odd}
    <div class="band" data-odd><span>{W.editor.odd}</span></div>
  {/if}
  {#if doc?.as === "view" && !doc.picture}
    <div class="band">
      <span>
        {#if doc.why === "notUtf8"}
          {W.editor.notUtf8}
        {:else}
          {W.editor.large(size(doc.size))}
        {/if}
        {#if doc.truncated}{W.editor.truncated}{/if}
      </span>
      {#if doc.encoding === "utf-8"}
        <button data-control="quiet" data-do="1251" onclick={() => docs.viewAs(doc, "windows-1251")}>{W.editor.as1251}</button>
      {:else}
        <button data-control="quiet" data-do="utf8" onclick={() => docs.viewAs(doc, "utf-8")}>{W.editor.asUtf8}</button>
      {/if}
      <Elsewhere root={docs.root} path={doc.path} />
    </div>
  {:else if doc?.as === "failed" && !doc.missing && !doc.unsaved}
    <div class="band" data-elsewhere>
      <span>{W.editor.notHere}</span>
      <Elsewhere root={docs.root} path={doc.path} />
    </div>
  {/if}

  <div class={["body", { two: preview }]}>
    <div class="text" hidden={!written || !!drawn} bind:this={place}></div>
    {#if written && preview}<Preview {docs} doc={written} />{/if}
    {#if written && drawn === "page"}<Page {docs} doc={written} />{/if}
    {#if doc && ((doc.picture && doc.as === "view") || drawn === "drawing")}<Picture {docs} {doc} />{/if}
    {#if !doc}
      {const key = $derived(inForce.keys.shown("files.open"))}
      <p class="empty">{key ? W.editor.emptyKey(key) : W.editor.empty}</p>
    {:else if doc.conflict}
      <Difference {docs} {doc} conflict={doc.conflict} />
    {:else if comparing}
      {#key doc.face === "proposal" ? doc.proposals[0] : doc}<Compare {docs} {doc} />{/key}
    {/if}
  </div>

  <footer>
    <span class="state" role="status" data-unsaved={doc?.unsaved ?? false}>{saying}</span>
    {#if doc?.unsaved && doc.drafted}
      <span data-draft>{doc.restored ? W.editor.restored(when(doc.drafted)) : W.editor.draft(when(doc.drafted))}</span>
    {/if}
    {#if doc?.unsaved && doc.undrafted}
      <span class="bad" data-undrafted role="alert">
        {doc.drafted ? W.editor.draftOlder : W.editor.draftNone}
        {doc.undrafted}
      </span>
    {/if}
    {#if doc?.followed}
      <span data-followed role="status">{W.editor.followed(clock(doc.followed))}</span>
    {/if}
    {#if handed}<span class={{ bad: !handed.taken }} data-handed={handed.taken} role="status">{handed.says}</span>{/if}
    {#if doc?.problem}<span class="bad" role="alert">{doc.problem}{doc.unsaved ? ` ${W.editor.stillHere}` : ""}</span>{/if}
    <span class="facts">{facts}</span>
  </footer>
</div>

{#if choosing}
  <QuickOpen {files} close={() => (choosing = false)} />
{/if}

{#if part}
  <SendExcerpt
    {files}
    {recipients}
    {part}
    keys={holdsKeys(part.doc.path) ? [part.doc.path] : []}
    {hand}
    close={() => {
      part = null;
      void back();
    }}
  />
{/if}

{#if docs.asking}
  <dialog {@attach modal} oncancel={() => answer("stay")} aria-label={W.editor.askTitle}>
    <p>{W.editor.ask(docs.asking.name)}</p>
    <div>
      <button data-control="main" data-answer="save" onclick={() => answer("save")}>{W.editor.saveClose}</button>
      <button data-control="quiet" data-answer="drop" onclick={() => answer("drop")}>{W.editor.drop}</button>
      <button data-control="quiet" data-answer="stay" onclick={() => answer("stay")}>{W.editor.stay}</button>
    </div>
  </dialog>
{/if}

<!-- The names --f-files-… are given by a look of 2027: theme/looks/panels/files/README.md. The second
  value of each is what the two older looks draw. -->
<style>
  /* It has no `position` of its own, and neither has the row of the tabs: beside a conversation each
     would take from the letters the coloured edges by which Windows sharpens them. */
  .editor {
    anchor-scope: --editor-foot;
    height: 100%;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--editor, var(--card));
  }
  /* A look can put its two lines in one, or the second above the first. */
  .top {
    display: var(--f-files-head, block);
    flex-direction: var(--f-files-head-way, row);
    padding: var(--f-files-head-pad, 0);
    background: var(--f-files-ground, var(--tab, var(--page)));
    border-bottom: var(--f-files-line, 1px solid var(--bar-line, var(--line)));
  }
  .line {
    display: flex;
    align-items: center;
    flex: 1 1 0%;
    min-width: 0;
  }
  .line + .line {
    flex: 0 1 auto;
    justify-content: flex-end;
    gap: var(--control-space);
    min-height: var(--f-files-tools, 34px);
    padding: var(--f-files-tools-pad, 0 8px 0 0);
    border-top: var(--f-files-tools-line, 1px solid var(--tab-line, var(--line)));
  }
  .tabs {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: var(--f-files-tabs-place, stretch);
    gap: var(--f-files-tabs-gap, 0);
    min-height: var(--f-files-tabs, 34px);
    padding: var(--f-files-tabs-pad, 0);
    overflow-x: auto;
    scrollbar-width: none;
  }
  /* The end of the path is what tells two files apart. */
  .where {
    display: var(--f-files-path, block);
    flex: 1;
    min-width: 0;
    padding: 0 8px 0 12px;
    overflow: hidden;
    direction: rtl;
    text-align: left;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
    color: var(--soft);
  }
  /* What is around the button. A look can show it only while something is marked, and then in the
     corner of the text: in one row with the tabs it would push them at each marking. */
  .send {
    display: var(--f-files-send, contents);
    position: var(--f-files-send-place, static);
    right: calc(anchor(--editor-foot right, 0px) + 18px);
    bottom: calc(anchor(--editor-foot top, 0px) + 10px);
    z-index: 2;
    min-width: 0;
    overflow: clip;
    overflow-clip-margin: 4px;
    border-radius: var(--control-radius);
    background: var(--f-files-send-ground, none);
    box-shadow: var(--f-files-send-shadow, none);
  }
  .send:has(:disabled) {
    display: var(--f-files-send-off, contents);
  }
  .tab {
    flex: 0 1 auto;
    min-width: 96px;
    height: var(--f-files-tab, auto);
    display: flex;
    align-items: center;
    max-width: 260px;
    border-right: var(--f-files-tab-line, 1px solid var(--tab-line, var(--line)));
    border-radius: var(--f-files-tab-corner, 0);
    corner-shape: var(--f-files-tab-curve, round);
  }
  .tab:hover {
    background: var(--f-files-tab-over, var(--tab-hover, transparent));
  }
  .tab.front {
    flex-shrink: var(--f-files-front-shrinks, 1);
    max-width: min(260px, 100%);
    background: var(--f-files-front, var(--tab-front, var(--card)));
    box-shadow: var(--f-files-front-mark, inset 0 2px var(--accent));
  }
  .pick {
    border: 0;
    background: none;
    color: var(--f-files-tab-ink, var(--text));
    cursor: pointer;
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    text-align: left;
    padding: var(--f-files-tab-pad, 6px 4px 6px 12px);
    overflow: hidden;
    font-size: var(--f-files-tab-letters, 14px);
    white-space: nowrap;
  }
  .front .pick {
    color: var(--f-files-front-ink, var(--text));
    font-weight: var(--f-files-front-weight, 400);
  }
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .close {
    margin-right: 5px;
  }
  /* What is around the cross. On a tab behind it can lie over the end of the name, seen only while
     the mouse is on the tab or the keyboard on the cross. */
  .end {
    display: var(--f-files-end, contents);
  }
  .tab:not(.front) .end {
    margin-left: var(--f-files-end-over, 0);
    border-radius: var(--control-radius);
    background: var(--f-files-end-ground, none);
  }
  .tab:not(.front, :hover) .end:not(:focus-within) {
    opacity: var(--f-files-end-rest, 1);
  }
  /* Room for the ring of the keyboard: one of the two stands at the edge of the window. */
  [data-do^="tabs-"] {
    margin: 0 4px;
  }
  .dot {
    flex: none;
    order: var(--f-files-dot-place, 0);
    margin: var(--f-files-dot-space, 0 5px 0 0);
    color: var(--f-files-dot-ink, var(--accent));
    font: var(--f-files-dot-letters, inherit);
  }
  /* In place of the letter ●, whose size is that of the font. */
  .dot::before {
    content: "";
    display: var(--f-files-dot, none);
    width: var(--f-files-dot-size, 8px);
    height: var(--f-files-dot-size, 8px);
    border-radius: var(--f-files-dot-corner, 0);
    background: currentColor;
  }
  .band {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
    padding: 6px 14px;
    background: var(--chosen);
  }
  .band > span {
    margin-right: 10px;
  }
  [data-do="heard"] {
    --control-ink: var(--soft);
    --control-edge: transparent;
  }
  .body {
    position: relative;
    flex: 1;
    min-height: 0;
  }
  .body.two {
    display: grid;
    grid-template: minmax(0, 1fr) / minmax(0, 1fr) minmax(0, 1fr);
  }
  .text {
    height: 100%;
    min-width: 0;
  }
  .text[hidden] {
    display: none;
  }
  .empty {
    margin: 0;
    padding: 30px;
    color: var(--soft);
  }
  footer {
    anchor-name: --editor-foot;
    display: flex;
    align-items: var(--f-files-foot-place, normal);
    gap: var(--f-files-foot-gap, 18px);
    min-height: var(--f-files-foot, auto);
    padding: var(--f-files-foot-pad, 4px 14px);
    border-top: var(--f-files-foot-line, 1px solid var(--status-line, var(--line)));
    font-size: var(--f-files-foot-letters, 13px);
    font-family: var(--f-files-foot-family, inherit);
    color: var(--f-files-foot-ink, var(--on-status, var(--soft)));
    background: var(--f-files-foot-ground, var(--status, transparent));
  }
  .state {
    white-space: nowrap;
  }
  .state[data-unsaved="true"] {
    color: var(--accent);
    font-weight: 600;
  }
  .facts {
    margin-left: auto;
    white-space: nowrap;
  }
  .bad {
    color: var(--bad);
  }
  dialog {
    max-width: 480px;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 10px;
    color: var(--text);
    background: var(--float, var(--card));
    box-shadow: 0 4px 16px var(--shadow, transparent);
  }
  dialog::backdrop {
    background: var(--shadow, #0003);
  }
  dialog div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
