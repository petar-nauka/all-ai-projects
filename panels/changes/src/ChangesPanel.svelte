<!-- Which files of a project differ from its last commit, and what was changed in one. It asks Git
     when it is put on the page, on „Обнови“ and on `again()`. It changes nothing in the project: the
     notes on its lines are kept by the window. -->
<script lang="ts">
  import { mount, onMount, tick, unmount, untrack } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { number } from "../../../words/both.ts";
  import { inForce } from "../../keys/src/force.svelte";
  import { leave, look, readTexts, stop, unseen, type Changes, type File, type Texts, type Unseen } from "./bridge";
  import { holdsKeys } from "../../files/src/holdsKeys";
  import type { Recipient } from "../../files/src/recipient";
  import SendExcerpt from "../../files/src/SendExcerpt.svelte";
  import Both from "./Both.svelte";
  import type { Beside } from "./lines";
  import NoteCard from "./NoteCard.svelte";
  import { startWriting } from "./NoteField.svelte";
  import { fits, MOST_LINES, type Note, type Place, textFor, wentWith, type Where, whereNow } from "./notes";
  import type { ChangeNotes } from "./notes.svelte";
  import NotesList from "./NotesList.svelte";
  import { groups, opens, parted, shown } from "./shown";
  import { instead, W } from "./words";

  let {
    project,
    open,
    notes,
    recipients = [],
    send,
    putNotesAside,
    versions,
  }: {
    /** The number that the Rust side gave to `set_projects`. */
    project: number;
    /** „Отвори“ was pressed on this file: its path from the folder of the project, with `/`. */
    open: (path: string) => void;
    /** The notes of all projects. Without them no lines are chosen here. */
    notes?: ChangeNotes;
    /** Who can get them, the one to offer first at the top. */
    recipients?: Recipient[];
    /** Puts the text where he writes in that session, and sends nothing. Throws the words for him when it is
     * not taken. `waits`: whether he still waits for it. */
    send?: (to: Recipient, text: string, waits: () => boolean) => Promise<void>;
    /** Gives the file of the notes that does not open another name. */
    putNotesAside?: () => Promise<void>;
    /** To the page where the files are kept as they are, and put back. */
    versions?: () => void;
  } = $props();

  let panel: HTMLElement;
  let list = $state<HTMLElement>();
  let seen = $state.raw<Changes | null>(null);
  let why = $state.raw<Unseen | null>(null);
  let asking = $state(false);
  /** Only a question that takes long is spoken of. */
  let long = $state(false);
  /** Something changed while Git was answering. */
  let onceMore = false;
  /** The number of the last question. The answer to an older one is not taken. */
  let turn = 0;

  /** Where the keys are in the list, and the file whose text is shown. Both are paths. */
  let at = $state<string | null>(null);
  let chosen = $state<string | null>(null);
  let texts = $state.raw<Texts | null>(null);
  let trouble = $state.raw<string | null>(null);

  const parts = $derived(seen ? groups(seen.files, seen.counts) : []);
  /** As they are seen, from top to bottom. */
  const rows = $derived(parts.flatMap((p) => p.files));
  const file = $derived(rows.find((f) => f.path === chosen) ?? null);
  const all = $derived(seen ? seen.files.length + seen.more : 0);
  const view = $derived(file && texts ? shown(file, texts) : null);

  const ofProject = $derived(notes?.of(project) ?? []);
  const waiting = $derived(ofProject.filter((one) => !one.sent).length);
  const draft = $derived(notes?.drafts.get(project));
  /** The list of the notes stands in the place of a file. */
  let listing = $state(false);
  let both = $state<ReturnType<typeof Both>>();
  let aim = $state.raw<{ side: Note["side"]; line: number } | null>(null);
  /** The texts of the files that have notes, as they are now, or why there are none. */
  let known = $state.raw(new Map<string, Texts | "gone" | "unread">());
  let offering = false;
  /** The one that leads is offered first, whoever got the last text. */
  const last = { recipient: null };
  let part = $state.raw<(ReturnType<typeof textFor> & { keys: string[] }) | null>(null);
  let wentWrong = $state("");

  /** Those of the file that is shown, and the one that is being written for it: `null`. */
  const here = $derived.by(() => {
    const now = texts;
    if (!now || !chosen) return [];
    const shownSides = view?.texts.map(({ side }) => side) ?? [];
    return [...ofProject.map((one) => ({ number: one.number as number | null, place: one as Place })), ...(draft?.number === null ? [{ number: null, place: draft as Place }] : [])]
      .filter(({ place }) => place.path === chosen)
      // Where only one of two same texts is shown, the other has the same lines.
      .map(({ number, place }) => ({ number, place, where: whereNow(place, now), side: shownSides.includes(place.side) ? place.side : shownSides[0] }));
  });
  const closed = () => void tick().then(() => (both ? both.back() : panel.focus()));
  const put = (number: number | null) => (place: HTMLElement) => {
    const card = mount(NoteCard, { target: place, props: { notes: notes!, project, number, closed } });
    return () => void unmount(card);
  };
  const beside = $derived<Beside[]>(
    here
      .filter(({ where, side }) => where.is === "here" && side)
      .map(({ number, place, side }) => ({ key: `${project} ${number ?? `new ${place.side} ${place.from} ${place.lines.length}`}`, side: side!, line: place.from + place.lines.length - 1, put: put(number) })),
  );
  /** Their lines are not where they were: they stand over the text, and say so. */
  const loose = $derived(here.filter(({ where, side }) => where.is !== "here" || !side));

  function begin(place: Omit<Place, "path">): string {
    if (!fits(place.lines)) return W.notes.tooMany(MOST_LINES);
    startWriting();
    wentWrong = "";
    notes!.begin(project, { ...place, path: chosen!, number: null, text: "" }).catch((e) => (wentWrong = W.notes.keptNot(words(e))));
    return "";
  }
  const words = (e: unknown) => (e instanceof Error ? e.message : String(e));

  let checking = 0;
  /** Reads the files that have notes, one after the other: a question for a text gives up the one before it. */
  async function check() {
    const [mine, of] = [++checking, project];
    const next: typeof known = new Map();
    for (const path of new Set(ofProject.map((one) => one.path))) {
      const listed = rows.some((f) => f.path === path);
      // The list may be cut, or not be there at all: then nobody knows.
      let now: Texts | "gone" | "unread" = listed || !seen || seen.more ? "unread" : "gone";
      if (listed)
        for (let tries = 0; tries < 3; tries++)
          try {
            now = await readTexts(of, path);
            break;
          } catch (e) {
            if (unseen(e).state !== "stopped") break;
          }
      if (mine !== checking || of !== project) return false;
      next.set(path, now);
    }
    known = next;
    return true;
  }
  const whereIs = (note: Note): Where | null => (known.has(note.path) ? whereNow(note, known.get(note.path)!) : null);

  function toNotes() {
    shut();
    wentWrong = "";
    listing = true;
    known = new Map();
    void check();
  }
  function fromNotes() {
    checking++;
    listing = false;
    void tick().then(() => panel.querySelector<HTMLElement>("[data-do=notes]")?.focus());
  }
  async function toLine(note: Note, where: Where | null) {
    if (!rows.some((f) => f.path === note.path)) return open(note.path);
    checking++;
    listing = false;
    choose(note.path);
    await tick();
    list?.querySelector(`#${row(note.path)}`)?.scrollIntoView({ block: "nearest" });
    aim = where?.is === "here" ? { side: note.side, line: note.from } : null;
  }
  async function offer() {
    if (offering) return;
    offering = true;
    wentWrong = "";
    const of = project;
    try {
      // One that he was writing goes with the others.
      if (draft?.text.trim()) await notes!.save(of);
      // As the files are at the press, and not when the list was opened.
      await ask();
      // A question that came between, as when a session has ended its turn, gives up this one.
      while (of === project && listing && !(await check()));
    } catch (e) {
      wentWrong = W.notes.keptNot(words(e));
      return;
    } finally {
      offering = false;
    }
    const all = ofProject.filter((one) => !one.sent);
    if (of !== project || !listing || !all.length) return;
    part = { ...textFor(all, (note) => whereIs(note) ?? { is: "unread" }), keys: [...new Set(all.map((one) => one.path))].filter(holdsKeys) };
  }
  async function hand(to: Recipient, text: string): Promise<string | null> {
    const mine = part!;
    try {
      await send!(to, text, () => part === mine);
    } catch (e) {
      return words(e);
    }
    await notes!.went(wentWith(mine.parts, text), to.name, Date.now()).catch((e) => (wentWrong = W.notes.markedNot(words(e))));
    return null;
  }

  const row = (path: string | null) => `change-${rows.findIndex((f) => f.path === path)}`;

  async function ask() {
    const mine = ++turn;
    asking = true;
    onceMore = false;
    const late = setTimeout(() => mine === turn && (long = true), 400);
    let next: Changes | null = null;
    let not: Unseen | null = null;
    try {
      next = await look(project);
    } catch (e) {
      not = unseen(e);
    }
    clearTimeout(late);
    if (mine !== turn) return;
    asking = long = false;
    // A question that was stopped takes nothing off the page.
    if (not?.state === "stopped" && seen) return;
    const place = rows.findIndex((f) => f.path === at);
    // The list that had the keyboard may be drawn anew, or be gone.
    const held = panel.contains(document.activeElement);
    seen = next;
    why = not;
    if (!rows.some((f) => f.path === at)) at = rows[Math.min(Math.max(place, 0), rows.length - 1)]?.path ?? null;
    if (!rows.some((f) => f.path === chosen)) shut();
    else void read();
    if (listing) void check();
    await tick();
    if (held && !panel.contains(document.activeElement)) (list ?? panel).focus();
    if (onceMore) void ask();
  }

  /** The caller knows that a file of the project changed. Many calls during one question are one. */
  export function again() {
    if (asking) onceMore = true;
    else void ask();
  }

  let reading = 0;
  async function read() {
    const [mine, path] = [++reading, chosen!];
    try {
      const next = await readTexts(project, path);
      if (mine !== reading) return;
      trouble = null;
      // The same texts are not drawn again: the reader stays where they were.
      if (JSON.stringify(next) !== JSON.stringify(texts)) texts = next;
    } catch (e) {
      const not = unseen(e);
      if (mine !== reading || not.state === "stopped") return;
      texts = null;
      trouble = not.state === "refused" ? not.why : instead(not)[0];
    }
  }

  function choose(path: string) {
    at = path;
    if (listing) [listing, checking] = [false, checking + 1];
    if (chosen === path) return;
    chosen = path;
    texts = trouble = null;
    void read();
  }

  function shut() {
    reading++;
    chosen = texts = trouble = aim = null;
  }

  async function go(path: string | undefined) {
    if (!path) return;
    at = path;
    await tick();
    document.getElementById(row(path))?.scrollIntoView({ block: "nearest" });
  }

  function keys(e: KeyboardEvent) {
    if (e.defaultPrevented || !panel.contains(e.target as Node)) return;
    const again = inForce.find(e, "changes") === "changes.refresh";
    if (!again && (e.ctrlKey || e.altKey || e.shiftKey || e.metaKey)) return;
    const here = rows.findIndex((f) => f.path === at);
    if (again) {
      if (!asking) void ask();
    } else if (e.key === "Escape" && listing) fromNotes();
    else if (e.key === "Escape" && chosen) {
      shut();
      list?.focus();
    } else if (e.target !== list) return;
    else if (e.key === "ArrowDown") void go((rows[here + 1] ?? rows[here])?.path);
    else if (e.key === "ArrowUp") void go(rows[Math.max(here - 1, 0)]?.path);
    else if (e.key === "Home") void go(rows[0]?.path);
    else if (e.key === "End") void go(rows.at(-1)?.path);
    else if (e.key === "Enter" && at) choose(at);
    else return;
    e.preventDefault();
  }

  function press(e: MouseEvent) {
    const path = (e.target as Element).closest<HTMLElement>("[data-change]")?.dataset.change;
    if (path) choose(path);
  }

  // Another project: nothing of the first one stays on the page.
  $effect(() => {
    void project;
    untrack(() => {
      seen = why = at = part = null;
      listing = false;
      checking++;
      wentWrong = "";
      shut();
      void ask();
    });
  });
  onMount(() => () => {
    turn++;
    checking++;
    void leave();
  });
</script>

<svelte:window onkeydown={keys} />

<section class={["changes", { open: file || listing }]} aria-label={W.panel} tabindex="-1" data-changes={asking ? "asks" : "still"} bind:this={panel}>
  <header>
    <p role="status">
      {#if seen}
        <b data-branch>{seen.branch ?? W.noBranch}</b>
        <span data-count={all}>{all ? W.differ(all) : instead("clean")[0]}{" "}{seen.commit ? (all ? W.from(seen.commit) : `(${seen.commit})`) : `(${W.noCommit})`}</span>
      {/if}
      {#if long}<span data-asking>{W.asking}</span>{/if}
    </p>
    {#if long}<button data-control="quiet" data-do="stop" onclick={() => void stop()}>{W.stop}</button>{/if}
    {#if notes && (ofProject.length || notes.broken)}
      <button data-control="quiet" data-do="notes" title={W.notes.countTitle} aria-expanded={listing} onclick={() => (listing ? fromNotes() : toNotes())}>{W.notes.count(waiting || ofProject.length)}</button>
    {/if}
    {#if versions}<button data-control="quiet" data-do="versions" title={W.versionsTitle} onclick={versions}>{W.versions}</button>{/if}
    <button data-control="quiet" data-do="refresh" title={inForce.keys.title("changes.refresh", W.refresh)} onclick={() => asking || void ask()}>{W.refresh}</button>
  </header>

  {#if listing && notes && (why || (seen && !all))}{@render ofNotes(notes)}
  {:else if why || (seen && !all)}
    {const [head, body] = $derived(instead(why ?? "clean"))}
    <div class="instead" data-state={why?.state ?? "clean"}>
      <strong>{head}</strong>
      <span>{body}</span>
    </div>
  {:else if seen}
    <div class="places">
      <div class="left">
        {#if seen.above}<p class="note">{W.above}</p>{/if}
        <!-- svelte-ignore a11y_click_events_have_key_events (the keys are heard by the window) -->
        <div class="list" role="listbox" tabindex="0" aria-label={W.list} aria-activedescendant={at ? row(at) : undefined} bind:this={list} onclick={press} onfocus={() => (at ??= rows[0]?.path ?? null)}>
          {#each parts as part (part.kind)}
            <div role="group" aria-labelledby="changes-{part.kind}">
              <h3 id="changes-{part.kind}" data-kind={part.kind}>{part.title} <span>{number(part.count)}</span></h3>
              {#each part.files as f (f.path)}
                {@render line(f)}
              {/each}
            </div>
          {/each}
          {#if seen.more}<p class="note" data-more>{W.more(seen.files.length, seen.more)}</p>{/if}
        </div>
      </div>
      <div class="right">
        {#if listing && notes}{@render ofNotes(notes)}
        {:else if file}
          <div class="head">
            <div class="name">
              <strong data-chosen>{file.path}</strong>
              {#if file.was}<span>{W.was(file.was)}</span>{/if}
            </div>
            {#if opens(file, texts)}<button data-control="quiet" data-do="open" title={W.openTitle} onclick={() => open(file.path)}>{W.open}</button>{/if}
            <button data-control="sign" data-do="close" aria-label={W.close} title={W.close} onclick={() => (shut(), list?.focus())}><Sign name="close" /></button>
          </div>
          <div class="notes" role="status">
            {#if trouble}<span class="bad" data-trouble>{trouble}</span>
            {:else if view}{#each view.notes as note (note)}<span data-note>{note}</span>{/each}
            {:else}<span class="wait">{W.reading}</span>{/if}
          </div>
          {#if wentWrong}<p class="note bad" role="alert">{wentWrong}</p>{/if}
          {#if loose.length && notes}
            <div class="loose" data-loose>
              {#each loose as { number, where } (number)}<NoteCard {notes} {project} {number} {where} whole {closed} />{/each}
            </div>
          {/if}
          {#if view}<Both bind:this={both} texts={view.texts} {beside} begin={notes && begin} bind:aim />{/if}
        {:else}
          <div class="instead">
            <span>{W.choose}</span>
            <span>{W.keys(inForce.keys.shown("changes.refresh"))}</span>
          </div>
        {/if}
      </div>
    </div>
  {/if}
</section>

{#if part}
  <SendExcerpt files={last} {recipients} part={{ doc: { unsaved: false }, text: part.text, dropped: part.dropped }} title={W.notes.sendTitle} keys={part.keys} {hand} close={() => ((part = null), void tick().then(() => listing && panel.querySelector<HTMLElement>("[data-notes]")?.focus()))} />
{/if}

{#snippet ofNotes(all: ChangeNotes)}
  <NotesList notes={all} {project} where={whereIs} go={toLine} send={send && offer} problem={wentWrong} putAside={putNotesAside} close={fromNotes} />
{/snippet}

{#snippet line(f: File)}
  {const [folder, name] = $derived(parted(f.path))}
  {const mine = $derived(ofProject.filter((one) => one.path === f.path && !one.sent).length)}
  {const marks = $derived([mine > 0 && W.notes.count(mine), f.was && W.was(f.was), f.secret && W.secret, f.folder && W.folder, f.taken !== "no" && W.taken[f.taken]].filter(Boolean))}
  <div class={["row", { here: f.path === at }]} role="option" id={row(f.path)} aria-selected={f.path === chosen} data-change={f.path} title={f.path}>
    <span class="path"><b>{name}</b> <span>{folder.slice(0, -1)}</span></span>
    {#if marks.length}<small>{marks.join(" · ")}</small>{/if}
  </div>
{/snippet}

<style>
  .changes {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    container-type: inline-size;
    color: var(--text);
    background: var(--page);
  }
  .changes:focus {
    outline: none;
  }
  p,
  h3 {
    margin: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--control-space);
    padding: 6px 8px 6px 14px;
    border-bottom: 1px solid var(--line);
  }
  header p {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0 10px;
    font-size: 13px;
  }
  header b {
    overflow-wrap: anywhere;
  }
  header span {
    color: var(--soft);
  }
  .instead {
    display: grid;
    gap: 4px;
    padding: 24px 20px;
    overflow-wrap: anywhere;
  }
  .instead span {
    max-width: 70ch;
    font-size: 13px;
    color: var(--soft);
  }
  .places {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(240px, 32%) 1fr;
  }
  .left {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    color: var(--on-side);
    background: var(--side);
    border-right: 1px solid var(--line);
  }
  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 4px 0 12px;
    cursor: default;
  }
  .list:focus {
    outline: none;
  }
  .note {
    padding: 8px 14px;
    font-size: 12px;
    color: var(--soft);
  }
  .loose {
    flex: none;
    max-height: 40%;
    overflow: auto;
  }
  h3 {
    padding: 10px 14px 4px;
    font-size: 12px;
    font-weight: 600;
  }
  h3 span {
    font-weight: 400;
    color: var(--soft);
  }
  .row {
    padding: 3px 14px;
    font-size: 13px;
    border: 1px solid transparent;
  }
  .row:hover {
    background: var(--hover);
  }
  .row[aria-selected="true"] {
    color: var(--on-chosen);
    background: var(--chosen);
  }
  .list:focus .here {
    border-color: var(--focus);
  }
  .path {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .path b {
    font-weight: 400;
  }
  .path span,
  small {
    font-size: 12px;
    color: var(--soft);
  }
  small {
    display: block;
    overflow-wrap: anywhere;
  }
  .right {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .head {
    display: flex;
    align-items: start;
    gap: var(--control-space);
    padding: 8px 8px 0 14px;
  }
  .name {
    flex: 1;
    min-width: 0;
    display: grid;
    overflow-wrap: anywhere;
  }
  .name span,
  .notes {
    font-size: 13px;
    color: var(--soft);
  }
  .notes {
    display: grid;
    gap: 2px;
    padding: 2px 14px 8px;
  }
  .bad {
    color: var(--bad);
  }
  /* What is read at once is not spoken of. */
  .wait {
    animation: late 0s 400ms both;
  }
  @keyframes late {
    from {
      visibility: hidden;
    }
  }
  /* Too narrow for the list beside two texts: it stands over them. */
  @container (max-width: 720px) {
    .places {
      grid-template-columns: 1fr;
      grid-template-rows: 1fr auto;
    }
    .open .places {
      grid-template-rows: minmax(90px, 32%) 1fr;
    }
    .left {
      border-right: 0;
      border-bottom: 1px solid var(--line);
    }
  }
</style>
