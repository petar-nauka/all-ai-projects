<!-- The models of one place, to be read: what each costs and whether it is for a session. One is chosen in a
  new session, not here. -->
<script lang="ts">
  import { CAN, fitWords, found, type List, type Place, priceWords, underList } from "./modelPlaces";
  import { O } from "./modelPlacesWords";

  let { place, list }: { place: Place; list: List } = $props();

  let words = $state("");
  const shown = $derived(found(list.models, words));
</script>

<div class="models" data-what="models">
  {#if list.models.length > 12}<input type="search" data-field="find" placeholder={O.find} aria-label={O.find} bind:value={words} />{/if}
  <!-- svelte-ignore a11y_no_noninteractive_tabindex: it is scrolled with the keyboard. -->
  <ul tabindex="0" aria-label={O.models(list.models.length)}>
    {#each shown as model (model.name)}
      {const fit = $derived(fitWords(model, place))}
      <li data-model={model.name} data-price={model.price.kind === "free" ? "free-by-word" : model.price.kind} data-can={CAN[model.fits]}>
        <span class="name">{model.name}</span> <span class="soft">{priceWords(model, place)}</span>
        {#if fit}<span class="fit {fit.kind}">{fit.says}</span>{/if}
      </li>
    {:else}
      <li class="soft">{O.noneFound(words.trim())}</li>
    {/each}
  </ul>
  {#each underList(list, place) as line (line)}<p class="soft">{line}</p>{/each}
</div>

<style>
  .models {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }
  input {
    padding: 6px 12px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  ul {
    margin: 0;
    padding: 0;
    max-height: 420px;
    overflow: auto;
    list-style: none;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
  }
  li {
    padding: 6px 12px;
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 12px;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  .name {
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
  .soft,
  .fit {
    font-size: 13px;
  }
  .soft {
    color: var(--soft);
    font-variant-numeric: tabular-nums;
  }
  .fit {
    flex-basis: 100%;
    color: var(--wait);
  }
</style>
