<!--
  In „Общ преглед“, below what waits for the person: once the question whether to look for a newer
  version, and later the notice of one. Nothing when there is neither. What is new was written by
  others: it is drawn as a text, never as a page.
-->
<script lang="ts">
  import { newsOf, type Newer } from "./newer.svelte";
  import { N } from "./newerWords";

  let { newer }: { newer: Pick<Newer, "stands" | "fault" | "choose" | "chooseNpm" | "open" | "hide"> } = $props();
  const found = $derived(newer.stands?.lets && newer.stands.newer && !newer.stands.newer.hidden ? newer.stands.newer : null);
  const news = $derived(newer.stands && newsOf(newer.stands));
</script>

{#if newer.stands?.lets === null}
  <section data-what="newer-ask" aria-labelledby="newer-ask">
    <h3 id="newer-ask">{N.ask}</h3>
    <p>{N.about} {N.later}</p>
    <div>
      <button data-control="quiet" data-do="newer-yes" onclick={() => newer.choose(true)}>{N.yes}</button>
      <button data-control="quiet" data-do="newer-no" onclick={() => newer.choose(false)}>{N.no}</button>
    </div>
    {@render fault()}
  </section>
{:else if newer.stands && found}
  <section data-what="newer" aria-labelledby="newer">
    <h3 id="newer">{N.newer(found.version, newer.stands.own)}</h3>
    {#if news}
      <p class="soft">{N.news}</p>
      <p class="news" data-what="newer-news">{news}</p>
    {/if}
    <div>
      <button data-control="quiet" data-do="newer-open" title={N.outside} onclick={newer.open}>{N.open}</button>
      <button data-control="quiet" data-do="newer-hide" onclick={newer.hide}>{N.hide}</button>
    </div>
    {@render fault()}
  </section>
{/if}

<!-- Who let GitHub be asked before npm was named. Until the answer npm is not asked. -->
{#if newer.stands?.lets && newer.stands.npm === null}
  <section data-what="newer-ask-npm" aria-labelledby="newer-ask-npm">
    <h3 id="newer-ask-npm">{N.askNpm}</h3>
    <p>{N.aboutNpm} {N.later}</p>
    <div>
      <button data-control="quiet" data-do="newer-npm-yes" onclick={() => newer.chooseNpm(true)}>{N.yesNpm}</button>
      <button data-control="quiet" data-do="newer-npm-no" onclick={() => newer.chooseNpm(false)}>{N.no}</button>
    </div>
    {@render fault()}
  </section>
{/if}

{#snippet fault()}
  {#if newer.fault}<p class="bad" role="alert">{N[newer.fault]}</p>{/if}
{/snippet}

<style>
  section {
    display: grid;
    gap: 8px;
    padding: 12px 14px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: 14px;
    font-weight: 600;
  }
  p {
    max-width: 75ch;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .news {
    white-space: pre-line;
    overflow-wrap: anywhere;
    overflow: hidden;
  }
  .bad {
    color: var(--bad);
  }
  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
