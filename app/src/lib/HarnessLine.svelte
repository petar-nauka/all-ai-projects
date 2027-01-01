<!-- Project Harness over the page of a project: the offer after „Добави проект“, the list of what would be
  written, and what comes after. Nothing is written before the press under the list. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { Session as Taker } from "../../../panels/files/src";
  import type { Project } from "./desk";
  import { faultWords, type Level, levelName, levelsFor, LEVELS, ownWords, planFor, type Row, type Seen, sorted, type Still, textFor, toWrite, unfinished, whyWords } from "./harness";
  import { harness } from "./harness.svelte";
  import { H } from "./harnessWords";
  import HarnessMessage from "./HarnessMessage.svelte";

  interface Props {
    project: Project;
    sessions: Taker[];
    /** Puts the text in the field of the session, and throws why not. */
    give: (to: Taker, text: string, waits: () => boolean) => Promise<void>;
  }
  let { project, sessions, give }: Props = $props();

  const id = untrack(() => project.id);
  let seen = $state.raw<Seen | null>(null);
  let level = $state<Level>(1);
  let owner = $state("");
  let runs = $state(true);
  let problem = $state("");
  /** What the way back would leave, before he presses for it. */
  let returning = $state.raw<Still | null>(null);
  let doing = $state<"write" | "back" | null>(null);
  /** The file whose text is shown. */
  let shown = $state.raw<{ path: string; text: string } | null>(null);
  let message = $state.raw<string | null>(null);
  let here = $state<HTMLElement>();

  const asked = $derived(harness.asks.includes(id));
  const open = $derived(harness.open.get(id));
  const after = $derived(harness.after.get(id));
  const has = $derived(seen ? ownWords(seen.stands, project.name) : "");
  const half = $derived(!!seen && unfinished(seen, asked && !open));
  const goes = $derived(seen?.made.goes.length ?? 0);
  const levels = $derived(seen ? levelsFor(seen.stands) : []);
  const parts = $derived(sorted(seen?.rows ?? []));
  const count = $derived(toWrite(seen?.rows ?? [], runs));
  const called = $derived(owner.trim());
  const names = { 1: "small", 2: "middle", 3: "large" } as const;

  let looks = 0;
  async function look(wanted: Level) {
    const mine = ++looks;
    shown = null;
    try {
      const now = await harness.look(id, wanted);
      if (mine !== looks) return;
      const first = levelsFor(now.stands)[0];
      // It is set up already: its own level and those below are no choice.
      if (first && !levelsFor(now.stands).includes(wanted)) {
        level = first;
        return look(first);
      }
      seen = now;
      // Somebody has set it up meanwhile: there is nothing to ask.
      if (now.stands.is === "set-up" && !now.made.goes.length && untrack(() => asked && !open)) await harness.answer(id, "never");
    } catch (e) {
      if (mine !== looks) return;
      seen = null;
      problem = faultWords(e);
    }
  }
  // Asked anew each time the line comes: between two looks the folder may have changed.
  const comes = $derived(open ? "open" : asked && !after ? "asked" : "");
  $effect(() => {
    if (!comes) return;
    [problem, returning] = ["", null];
    untrack(() => void look(level));
  });

  async function focus(what: string) {
    await tick();
    here?.querySelector<HTMLElement>(what)?.focus();
  }

  function begin() {
    harness.open.set(id, "offer");
    void focus("input:checked, [data-do=harness-off]");
  }

  function choose(one: Level) {
    level = one;
    problem = "";
    void look(one);
  }

  /** A second press while the first goes on does nothing. */
  async function does(what: "write" | "back", work: () => Promise<void>) {
    if (doing) return;
    doing = what;
    problem = "";
    try {
      await work();
      void focus("[data-control]");
    } catch (e) {
      problem = faultWords(e);
      await look(level);
    } finally {
      doing = null;
    }
  }
  const write = () => does("write", () => harness.write(id, level, called || H.ownerFirst, runs, seen!));
  /** All at once when all of it goes; what stays is said first. */
  const back = () =>
    does("back", async () => {
      const { made } = await harness.look(id, level);
      if (made.stays.length || !made.goes.length) returning = made;
      else await harness.back(id);
    });
  const backAnyway = () => does("back", () => harness.back(id).finally(() => (returning = null)));

  async function show(path: string) {
    if (shown?.path === path) return void (shown = null);
    try {
      shown = { path, text: await harness.text(id, level, called || H.ownerFirst, path) };
    } catch (e) {
      problem = faultWords(e);
    }
  }

  async function answer(what: "notNow" | "never" | "neverAny") {
    problem = "";
    try {
      await harness.answer(id, what);
      harness.close(id);
    } catch (e) {
      problem = faultWords(e);
    }
  }

  /** For a plan, and for a larger level, a session reads the whole of Project Harness. */
  async function forSession(text: (folder: string) => string, folder = false) {
    problem = "";
    try {
      message = text(folder ? await harness.copy() : "");
    } catch (e) {
      problem = faultWords(e);
    }
  }
  const askPlan = () => forSession((folder) => planFor(seen!.stands, folder), true);
  function fill() {
    if (after?.what !== "written") return;
    const done = after;
    void forSession((folder) => textFor(done, folder), done.grown);
  }
</script>

{#snippet textButton(path: string)}
  <button data-control="quiet" data-do="harness-text" aria-expanded={shown?.path === path} aria-label={`${shown?.path === path ? H.hide : H.text}: ${path}`} onclick={() => show(path)}>{shown?.path === path ? H.hide : H.text}</button>
{/snippet}
{#snippet textOf(path: string)}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  {#if shown?.path === path}<pre tabindex="0" aria-label={H.textOf(path)}>{shown.text}</pre>{/if}
{/snippet}
{#snippet undo(quiet = true)}
  <button data-control={quiet ? "quiet" : "main"} data-do="harness-back" disabled={!!doing} onclick={back}>{doing === "back" ? H.backing : H.back}</button>
{/snippet}
{#snippet staying(all: Still["stays"])}
  <ul class="stayed">{#each all as one (one.path)}<li data-stayed={one.path}><code>{one.path}</code> {whyWords(one.why)}</li>{/each}</ul>
{/snippet}
{#snippet off(words: string)}
  <button data-control="quiet" data-do="harness-off" disabled={!!doing} onclick={() => harness.close(id)}>{words}</button>
{/snippet}
{#snippet answers(any: boolean)}
  <button data-control="quiet" data-do="harness-not-now" onclick={() => answer("notNow")}>{H.notNow}</button>
  <button data-control="quiet" data-do="harness-never" onclick={() => answer("never")}>{H.never}</button>
  {#if any}<button data-control="quiet" data-do="harness-never-any" onclick={() => answer("neverAny")}>{H.neverAny}</button>{/if}
{/snippet}

{#snippet file(row: Row)}
  <li data-file={row.path} data-there={row.there.is}>
    <code>{row.path}</code>
    <span class={["is", row.there.is]}>{row.runs && !runs && row.there.is === "new" ? H.is.without : H.is[row.there.is]}</span>
    <span class="about">
      {#if row.there.is === "blocked"}<span class="bad">{whyWords(row.there.why)}</span>
      {:else if row.lacksEnv}{H.lacksEnv}
      {:else if row.filters}{H.filters}
      {:else if row.there.is === "new" && row.runs}
        <b>{H.runs}</b> {H.runsWhat}
        <label><input type="checkbox" name="harness-runs" bind:checked={runs} disabled={!!doing} /> {H.withRuns}</label>
        {#if !runs}{H.holds}{/if}
      {:else if row.there.is === "new" && row.path === "AGENTS.md"}{H.entry}{#if row.places}; {H.places(row.places)}{/if}{/if}
    </span>
    <span>{#if row.there.is === "new"}{@render textButton(row.path)}{/if}</span>
    {@render textOf(row.path)}
  </li>
{/snippet}

{#if after || open || (asked && seen && (half || seen.stands.is !== "set-up"))}
  <section class="harness" data-what="harness" data-stage={returning ? "returning" : (after?.what ?? open ?? "asked")} aria-label={H.title} bind:this={here}>
    {#if returning}
      <p role="status">{H.wouldGo(returning.goes.length)}{#if returning.stays.length}{" "}{H.wouldStay}{/if}</p>
      {#if returning.stays.length}
        {@render staying(returning.stays)}
        {#if returning.goes.length}<p>{H.half}</p>{/if}
      {/if}
      <div class="ways">
        {#if returning.goes.length}<button data-control="main" data-do="harness-back-anyway" disabled={!!doing} onclick={backAnyway}>{doing === "back" ? H.backing : H.backAnyway(returning.goes.length)}</button>{/if}
        <button data-control="quiet" data-do="harness-stay" disabled={!!doing} onclick={() => (returning = null)}>{H.cancel}</button>
      </div>
    {:else if after?.what === "written"}
      <p role="status"><span class="good">{H.written(after.count)}</span> {after.grown ? H.grown : after.places ? H.wait(after.places) : ""}</p>
      <div class="ways">
        {#if after.places || after.grown}<button data-control="main" data-do="harness-fill" onclick={fill}>{after.grown ? H.giveGrown : H.give}</button>{/if}
        {@render undo()}
        {@render off(H.close)}
      </div>
    {:else if after?.what === "back"}
      <p role="status">{H.gone(after.back.gone)}</p>
      {#if after.back.stayed.length}
        <p>{H.stayed}</p>
        {@render staying(after.back.stayed)}
      {/if}
      <div class="ways">{@render off(H.close)}</div>
    {:else if open && !seen}
      {#if !problem}<p role="status">{H.reading}</p>{/if}
      <div class="ways">{@render off(H.close)}</div>
    {:else if seen && half}
      <p>{H.unfinished(project.name, goes)}</p>
      <div class="ways">
        {@render undo(false)}
        {#if asked && !open}{@render answers(false)}{:else}{@render off(H.close)}{/if}
      </div>
    {:else if seen && has}
      <p>{has}</p>
      {#if goes}<p>{H.made(goes)}</p>{/if}
      <div class="ways">
        <button data-control="main" data-do="harness-plan" onclick={askPlan}>{H.plan}</button>
        {#if goes}{@render undo()}{/if}
        {#if asked && !open}{@render answers(false)}{:else}{@render off(H.close)}{/if}
      </div>
    {:else if seen && open && !levels.length}
      <p>{seen.stands.is === "set-up" && seen.stands.level ? H.setUp(levelName(seen.stands.level)) : H.setUpOther}</p>
      {#if goes}<p>{H.made(goes)}</p>{/if}
      <div class="ways">{#if goes}{@render undo()}{/if}{@render off(H.close)}</div>
    {:else if seen && open}
      {#if seen.stands.is === "set-up" && seen.stands.level}<p>{H.grows(levelName(seen.stands.level))}</p>{/if}
      <fieldset disabled={!!doing}>
        <legend>{H.levels.name}</legend>
        {#each LEVELS.filter((one) => levels.includes(one)) as one (one)}
          <label><input type="radio" name="harness-level" value={one} checked={level === one} onchange={() => choose(one)} /> <span><b>{levelName(one)}</b>: {H.levels.files(seen.all[one - 1] ?? 0)}, {H.levels[names[one]].for}</span></label>
        {/each}
      </fieldset>
      <label class="owner">{H.owner} <input name="harness-owner" maxlength="80" placeholder={H.ownerFirst} bind:value={owner} oninput={() => (shown = null)} disabled={!!doing} /> <span class="soft">{H.ownerHint}</span></label>
      <ul class="files" aria-label={H.list}>
        {#each parts.alone as row (row.path)}{@render file(row)}{/each}
        {#if parts.rest.length}
          <li class="rest">
            <details>
              <summary><code>{parts.rest[0]!.path}</code> {H.more(parts.rest.length - 1)} <span class="is new">{H.is.new}</span></summary>
              <ul>{#each parts.rest as row (row.path)}{@render file(row)}{/each}</ul>
            </details>
          </li>
        {/if}
      </ul>
      <p class="soft">{H.source(seen.version)} {seen.python ? H.python : H.noPython}</p>
      {#if seen.also.length}<p>{H.also(seen.also.join(", "))}</p>{/if}
      {#if goes}<p>{H.made(goes)} {H.lastOnly}</p>{/if}
      <div class="ways">
        {#if count}<button data-control="main" data-do="harness-write" disabled={!!doing} onclick={write}>{doing === "write" ? H.writing : H.write(count)}</button>{:else if !seen.rows.some((row) => row.there.is === "blocked")}<p>{H.nothing}</p>{/if}
        {#if goes}{@render undo()}{/if}
        {@render off(H.cancel)}
      </div>
    {:else}
      <p><b>{H.ask(project.name)}</b> {H.what}</p>
      <div class="ways">
        <button data-control="main" data-do="harness-see" onclick={begin}>{H.see}</button>
        {@render answers(true)}
      </div>
    {/if}
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  </section>
{/if}

{#if message !== null}
  <HarnessMessage text={message} {sessions} {give} close={() => (message = null)} />
{/if}

<style>
  .harness {
    display: grid;
    gap: 8px;
    max-height: 60vh;
    padding: 10px 14px;
    overflow: auto;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .ways,
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  fieldset {
    gap: 4px 18px;
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    padding: 0 0 4px;
    color: var(--soft);
  }
  input[type="radio"],
  input[type="checkbox"] {
    accent-color: var(--accent);
  }
  .owner input {
    width: 16em;
    max-width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li[data-file] {
    display: grid;
    grid-template-columns: minmax(10em, 15em) minmax(4em, 8em) minmax(0, 1fr) auto;
    align-items: baseline;
    gap: 2px 12px;
    padding: 4px 0;
    border-top: 1px solid var(--line);
  }
  .rest {
    padding: 6px 0;
    border-top: 1px solid var(--line);
  }
  .rest ul {
    margin: 6px 0 0 16px;
  }
  summary {
    cursor: pointer;
  }
  code {
    overflow-wrap: anywhere;
  }
  .is.new,
  .good {
    color: var(--good);
  }
  .is.kept,
  .soft {
    color: var(--soft);
  }
  .is.blocked,
  .bad {
    color: var(--bad);
  }
  .about label {
    display: block;
    margin-top: 2px;
  }
  pre {
    grid-column: 1 / -1;
    max-height: 30vh;
    margin: 4px 0;
    padding: 8px 10px;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
