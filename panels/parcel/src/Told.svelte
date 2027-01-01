<!-- How a bringing ended: what came, where what was replaced is, and what stayed. -->
<script lang="ts">
  import { show, type Finished } from "./bridge";
  import { asTrouble, broughtWords, cameWords, replacedWords, stayedWords, textsWords, W, withoutWords } from "./words";

  let { told }: { told: Finished } = $props();
  let problem = $state("");
  const open = (what: "replaced" | "texts") => show(what).catch((why) => (problem = asTrouble(why).words));
</script>

<p data-brought><strong>{broughtWords(told)}</strong></p>
{#if told.records}<p data-records>{cameWords(told.records)}</p>{/if}
{#if told.without.length}<p data-without>{withoutWords(told.without)}</p>{/if}
{#if told.replaced}
  <p class="kept" data-replaced>
    <span>{replacedWords(told.replaced)}</span>
    <button type="button" data-control="quiet" data-do="show" onclick={() => open("replaced")}>{W.show}</button>
  </p>
  <p class="soft" data-way-back>{W.wayBack}</p>
{/if}
{#if told.texts}
  <p class="kept" data-texts>
    <span>{textsWords(told.texts)}</span>
    <button type="button" data-control="quiet" data-do="show-texts" onclick={() => open("texts")}>{W.show}</button>
  </p>
  <p class="soft">{W.textsHint}</p>
{/if}
{#if problem}<p class="bad" role="alert">{problem}</p>{/if}
{#if told.stayed.length}
  <div data-stayed>
    <p>{stayedWords(told.stayed.length)}</p>
    <ul>
      {#each told.stayed as name (name)}<li>{name}</li>{/each}
    </ul>
    <p class="soft">{W.stayedHint}</p>
  </div>
{/if}

<style>
  p {
    margin: 0 0 8px;
    overflow-wrap: anywhere;
  }

  .kept {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 8px;
  }

  ul {
    max-height: 180px;
    margin: 0 0 8px;
    padding-left: 18px;
    overflow: auto;
    overflow-wrap: anywhere;
  }

  .soft {
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
