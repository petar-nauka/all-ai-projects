<!-- What a return will do, before it is done: what disappears stands first and is never folded. The press belongs to
  this list; with another one nothing happens. -->
<script lang="ts">
  import Both from "../../../../panels/changes/src/Both.svelte";
  import type { VersionsDesk } from "./desk.svelte";
  import { type Change, isSame, named, packagesIn, saidOf, type Texts, textsOf, troubleOf, whyNot } from "./versions";
  import { nameOf, V } from "./words";

  let { desk }: { desk: VersionsDesk } = $props();

  /** With more the button says how many disappear. */
  const FEW = 5;

  const to = $derived(desk.to!);
  const list = $derived(to.list);
  const name = $derived(nameOf(to.about));
  const packages = $derived(packagesIn(list));
  const same = $derived(isSame(list));
  /** First what the list itself does not allow, then what has to end first. */
  const inTheWay = $derived(whyNot(list) || (to.trouble ? saidOf(to.trouble) : ""));
  const otherBranch = $derived(!!list.git && !!(list.branch ?? list.git.branch) && list.branch !== list.git.branch);

  let open = $state<string | null>(null);
  let shown = $state.raw<{ texts: Texts | null; why: string } | null>(null);
  // A new list closes what belonged to the one before it.
  $effect(() => {
    void list.number;
    open = null;
  });
  async function show(path: string) {
    shown = null;
    open = open === path ? null : path;
    if (open !== path) return;
    const number = list.number;
    try {
      const texts = textsOf(await desk.file(path));
      if (open === path && list.number === number) shown = { texts, why: texts ? "" : V.notShown };
    } catch (e) {
      if (open === path && list.number === number) shown = { texts: null, why: saidOf(troubleOf(e)) };
    }
  }
</script>

{#snippet files(what: "gone" | "changed" | "come", title: string, all: Change[])}
  <section data-list={what}>
    <h3>{title}: {all.length || V.none}</h3>
    {#if what === "gone" && all.length}<p class="soft">{V.goneAbout}</p>{/if}
    <ul class={{ long: what !== "gone" }}>
      {#each all as one (one.path)}
        <li>
          <button type="button" data-row class="file" data-path={one.path} aria-expanded={open === one.path} onclick={() => show(one.path)}>{one.path}{#if one.was}{" "}<span class="soft">({V.onlyCase(one.was)})</span>{/if}</button>
          {#if open === one.path && shown}
            {#if shown.texts}<div class="texts"><Both texts={shown.texts} /></div>{:else}<p class="soft" data-what="not-shown">{shown.why}</p>{/if}
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/snippet}

<div class="list" data-what="before-back" data-list-number={list.number}>
  <h2 tabindex="-1">{V.to(name)}</h2>
  {#if to.isNew}<p class="warn" role="alert" data-what="changed-since">{V.changedSince}</p>{:else}<p>{V.readsFirst}</p>{/if}
  {#if otherBranch}<p class="warn" data-what="other-branch">{V.otherBranch(list.branch ?? V.noBranch, list.git?.branch ?? V.noBranch)}</p>{/if}
  {#if same}
    <p data-what="same">{V.nothing}</p>
  {:else}
    {@render files("gone", V.gone, list.gone)}
    {@render files("changed", V.changed, list.changed)}
    {@render files("come", V.come, list.come)}
    <p class="soft">{V.sameFiles(list.same)}</p>
    {#if packages.length}<p class="warn" data-what="packages">{V.packages(named(packages))}</p>{/if}
    {#if to.terminals.length}<p class="warn" data-what="terminals">{V.terminals(named(to.terminals))}</p>{/if}
    <div class="soft">
      {#if list.stays.length}<p data-what="stays">{V.stays}: {named(list.stays.map((one) => one.path))}</p>{/if}
      <p>{V.staysAll} {#if list.git}{V.commitsStay}{/if}</p>
      <p>{V.outside} {V.firstKept}</p>
    </div>
  {/if}
  {#if !same && inTheWay}<p class="bad" role="alert" data-what="in-the-way">{inTheWay}</p>{/if}
  <div class="row">
    {#if !same && !inTheWay}
      <button data-control="main" data-do="go-back" disabled={!!desk.doing || desk.unread.is} onclick={() => desk.goBack()}>{list.gone.length > FEW ? V.goBackGone(list.gone.length) : V.goBack}</button>
    {:else if !same}
      <button data-control="main" data-do="again" disabled={!!desk.doing} onclick={() => desk.compare(to.about)}>{V.again}</button>
    {/if}
    <button data-control="quiet" data-do="cancel" disabled={!!desk.doing} onclick={() => ((desk.to = null), (desk.said = null))}>{V.cancel}</button>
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
  }
  /* What disappears is never folded and never hidden behind a scroll bar. */
  .long {
    max-height: 320px;
    overflow: auto;
  }
  .file {
    display: block;
    width: 100%;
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
