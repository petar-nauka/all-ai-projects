<!-- Which files of a project differ from its last commit, and what was changed in one. It asks Git
     when it is put on the page, on „Обнови“ and on `again()`. It changes nothing. -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { number } from "../../../words/both.ts";
  import { inForce } from "../../keys/src/force.svelte";
  import { leave, look, readTexts, stop, unseen, type Changes, type File, type Texts, type Unseen } from "./bridge";
  import Both from "./Both.svelte";
  import { groups, opens, parted, shown } from "./shown";
  import { instead, W } from "./words";

  let {
    project,
    open,
  }: {
    /** The number that the Rust side gave to `set_projects`. */
    project: number;
    /** „Отвори“ was pressed on this file: its path from the folder of the project, with `/`. */
    open: (path: string) => void;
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
    if (chosen === path) return;
    chosen = path;
    texts = trouble = null;
    void read();
  }

  function shut() {
    reading++;
    chosen = texts = trouble = null;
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
    } else if (e.key === "Escape" && chosen) {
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
      seen = why = at = null;
      shut();
      void ask();
    });
  });
  onMount(() => () => {
    turn++;
    void leave();
  });
</script>

<svelte:window onkeydown={keys} />

<section class={["changes", { open: file }]} aria-label={W.panel} tabindex="-1" data-changes={asking ? "asks" : "still"} bind:this={panel}>
  <header>
    <p role="status">
      {#if seen}
        <b data-branch>{seen.branch ?? W.noBranch}</b>
        <span data-count={all}>{all ? W.differ(all) : instead("clean")[0]}{" "}{seen.commit ? (all ? W.from(seen.commit) : `(${seen.commit})`) : `(${W.noCommit})`}</span>
      {/if}
      {#if long}<span data-asking>{W.asking}</span>{/if}
    </p>
    {#if long}<button data-control="quiet" data-do="stop" onclick={() => void stop()}>{W.stop}</button>{/if}
    <button data-control="quiet" data-do="refresh" title={inForce.keys.title("changes.refresh", W.refresh)} onclick={() => asking || void ask()}>{W.refresh}</button>
  </header>

  {#if why || (seen && !all)}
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
        {#if file}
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
          {#if view}<Both texts={view.texts} />{/if}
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

{#snippet line(f: File)}
  {const [folder, name] = $derived(parted(f.path))}
  {const marks = $derived([f.was && W.was(f.was), f.secret && W.secret, f.folder && W.folder, f.taken !== "no" && W.taken[f.taken]].filter(Boolean))}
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
