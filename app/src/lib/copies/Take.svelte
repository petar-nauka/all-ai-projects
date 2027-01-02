<!-- What comes from a copy into the project, before it is done: what disappears stands first and is never folded, and a
  file that both changed has no tick by itself. The press belongs to this list; with another one nothing happens. -->
<script lang="ts">
  import Both from "../../../../panels/changes/src/Both.svelte";
  import LeftOut from "../versions/LeftOut.svelte";
  import { named, packagesAmong, saidOf, type Texts, troubleOf } from "../versions/versions";
  import { V } from "../versions/words";
  import { chosen, inTheWay, type Line, nothingIn, shutUntilSeen, textsOf } from "./copies";
  import type { CopiesDesk } from "./desk.svelte";
  import { K } from "./words";

  /** `give`: into the field of the session that works in this copy. He sends it. */
  let { desk, give }: { desk: CopiesDesk; give: (session: string, text: string) => unknown } = $props();

  const from = $derived(desk.from!);
  const list = $derived(from.list);
  const paths = $derived(chosen(list, desk.ticked));
  const packages = $derived(packagesAmong(paths));
  const nothing = $derived(nothingIn(list));
  const trouble = $derived(from.trouble ? saidOf(from.trouble) : "");

  let open = $state<string | null>(null);
  let shown = $state.raw<{ texts: Texts | null; why: string } | null>(null);
  let seen = $state.raw<ReadonlySet<string>>(new Set());
  let notGiven = $state.raw<string | null>(null);
  // A new list closes what belonged to the one before it.
  $effect(() => {
    void list.number;
    open = notGiven = null;
    seen = new Set();
  });
  async function show(path: string) {
    shown = null;
    open = open === path ? null : path;
    if (open !== path) return;
    const number = list.number;
    try {
      const texts = textsOf(await desk.file(path));
      if (open !== path || list.number !== number) return;
      shown = { texts, why: texts ? "" : K.notShown };
      seen = new Set(seen).add(path);
    } catch (e) {
      if (open === path && list.number === number) shown = { texts: null, why: saidOf(troubleOf(e)) };
    }
  }
  const askedOf = (path: string) => list.asked.find((one) => one.path === path);
  async function gather(path: string) {
    notGiven = null;
    const [session, laid] = [from.copy.session, await desk.gather(path)];
    if (!laid || session === null) return;
    // After it the file was looked at before the session did anything.
    seen = new Set([...seen].filter((one) => one !== path));
    try {
      await give(`${session}`, K.gatherText(laid.path, laid.beside));
    } catch {
      // It does not run now: the sentence stands under the file, and he can copy it.
      notGiven = path;
    }
  }
</script>

{#snippet files(what: "gone" | "changed" | "come" | "both", title: string, all: Line[])}
  <section data-list={what}>
    <h3>{title}: {all.length || K.no}</h3>
    {#if what === "both" && all.length}<p class="soft">{K.bothAbout}</p>{/if}
    <ul class={{ long: what === "changed" || what === "come" }}>
      {#each all as one (one.path)}
        <li>
          <div class="one">
            <input type="checkbox" aria-label={K.takeOne(one.path)} data-take={one.path} checked={desk.ticked.has(one.path)} disabled={!!desk.doing || shutUntilSeen(list, one.path, seen)} onchange={(e) => desk.tick(one.path, e.currentTarget.checked)} />
            <button type="button" data-row class="file" data-path={one.path} aria-expanded={open === one.path} onclick={() => show(one.path)}>{one.path}{#if one.was}{" "}<span class="soft">({V.onlyCase(one.was)})</span>{/if}</button>
          </div>
          {#if one.needs.length}<p class="warn" data-what="needs">{K.needs(named(one.needs))}</p>{/if}
          {#if what === "both"}
            {const asked = $derived(askedOf(one.path))}
            {#if asked}
              <p class={asked.changed ? "soft" : "warn"} data-what="asked" data-changed={asked.changed}>{asked.changed ? K.gathered : K.notGathered}{shutUntilSeen(list, one.path, seen) ? ` ${K.lookFirst}` : ""}</p>
              {#if !asked.changed}<p class="soft" data-what="gather-text">{notGiven === one.path ? K.gatherNotGiven : K.gatherSaid} <q>{K.gatherText(asked.path, asked.beside)}</q></p>{/if}
            {/if}
            {#if from.copy.folder !== null && from.copy.session !== null && one.copy && one.project}
              <button data-control="quiet" data-do="gather" data-gather={one.path} disabled={!!desk.doing} onclick={() => gather(one.path)}>{asked ? K.gatherAgain : K.gather}</button>
            {/if}
          {/if}
          {#if open === one.path && shown}
            {#if shown.texts}<div class="texts"><Both texts={shown.texts} /></div>{:else}<p class="soft" data-what="not-shown">{shown.why}</p>{/if}
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/snippet}

<div class="list" data-what="before-taking" data-list-number={list.number}>
  <h2 tabindex="-1">{K.from(from.copy.sessionName ?? from.copy.name)}</h2>
  {#if from.isNew}<p class="warn" role="alert" data-what="changed-since">{K.changedSince}</p>{:else if !nothing}<p>{K.readsFirst}</p>{/if}
  {#if nothing}
    <p data-what="nothing">{K.nothing}</p>
  {:else}
    {@render files("gone", K.willGo, list.gone)}
    {@render files("changed", K.willChange, list.changed)}
    {@render files("come", K.willCome, list.come)}
    {#if list.both.length}{@render files("both", K.both, list.both)}{/if}
    {#if list.blocked.length}
      <section data-list="blocked">
        <h3>{K.blocked}: {list.blocked.length}</h3>
        <ul>{#each list.blocked as one (one.path)}<li>{one.path} <span class="soft">{inTheWay(one.way)}</span></li>{/each}</ul>
      </section>
    {/if}
  {/if}
  {#if list.named.length}
    <section data-list="named">
      <h3>{K.named}</h3>
      <p class="soft">{K.namedAbout}</p>
      <LeftOut left={list.named} />
    </section>
  {/if}
  {#if packages.length}<p class="warn" data-what="packages">{K.packages(named(packages))}</p>{/if}
  {#if !nothing}<p class="soft">{K.firstKept} {V.outside}</p>{/if}
  {#if !nothing && trouble}<p class="bad" role="alert" data-what="in-the-way">{trouble}</p>{/if}
  <div class="row">
    {#if !nothing && !trouble}
      <button data-control="main" data-do="take-now" disabled={!!desk.doing || desk.unread.is || !paths.length} onclick={() => desk.take(paths)}>{K.takeNow(paths.length)}</button>
    {:else if !nothing}
      <button data-control="main" data-do="again" disabled={!!desk.doing} onclick={() => desk.compare(from.copy)}>{K.again}</button>
    {/if}
    <button data-control="quiet" data-do="cancel" disabled={!!desk.doing} onclick={() => ((desk.from = null), (desk.said = null))}>{K.cancel}</button>
  </div>
</div>

<style>
  .list {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
  }
  h2,
  h3,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: 18px;
    font-weight: 600;
    outline: none;
  }
  h3 {
    font-size: 14px;
    font-weight: 600;
  }
  section {
    padding: 10px 14px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  ul {
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
    overflow-wrap: anywhere;
  }
  /* What disappears, and what both changed, is never hidden behind a scroll bar. */
  .long {
    max-height: 320px;
    overflow: auto;
  }
  .one {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .file {
    flex: 1;
    min-width: 0;
    padding: 2px 0;
    border: 0;
    border-radius: var(--f-small-corner);
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  .file:hover {
    text-decoration: underline;
  }
  /* The names stand over the two texts; lower than `.long`, so that one scroll bar is enough. */
  .texts {
    display: flex;
    flex-direction: column;
    height: 260px;
    margin-block: 4px 8px;
    border: 1px solid var(--line);
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
  .warn {
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--wait);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
</style>
