<!-- Ollama on this computer: whether it answers and which of its models are for a session. It is asked when the
  page is opened and by „Провери пак“; nothing is started, and no model is fetched. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { openAddress } from "./desk";
  import { byFit, CAN, codeOf, connectPlace, fitWords, type Fresh, HERE, type Place, refreshPlace, removePlace, type Why, whyWords } from "./modelPlaces";
  import { O } from "./modelPlacesWords";

  interface Props {
    place: Place;
    places: Place[];
    /** It was taken away from every project, or given back. */
    changed: () => void;
  }
  let { place, places, changed }: Props = $props();

  const SITE = "https://ollama.com/";
  let fresh = $state.raw<Fresh | null>(null);
  let asks = $state(false);
  let removes = $state(false);
  let problem = $state("");

  const list = $derived(fresh?.list ?? null);
  const models = $derived(byFit(list?.models ?? []));
  const isGood = $derived(models.some((one) => one.fits === "yes" || one.fits === "unknown"));

  async function look() {
    if (asks) return;
    asks = true;
    fresh = await refreshPlace(HERE).catch((e) => ({ list: null, listTrouble: e as Why, money: null, moneyTrouble: null }));
    asks = false;
  }
  async function change(work: () => Promise<unknown>, failed: () => string) {
    if (asks) return;
    asks = true;
    problem = "";
    try {
      await work();
      removes = false;
      changed();
    } catch (e) {
      problem = typeof e === "string" && place.connected && e ? e : failed();
    } finally {
      asks = false;
    }
  }
  const remove = () => change(() => removePlace(HERE), () => O.removeFailed(O.here));
  async function connect() {
    await change(() => connectPlace(HERE, {}), () => O.why.unknown);
    if (!problem) void look();
  }
  // What he took away is not asked either.
  onMount(() => void (place.connected && look()));
</script>

<section data-place={HERE} data-state={asks ? "checking" : !place.connected ? "none" : list ? "connected" : "unreachable"} aria-busy={asks} aria-label={O.here}>
  <div class="head">
    <h2>{O.here}</h2>
    <span class={place.connected && list ? "good" : "soft"} role="status" data-what="state">{asks ? O.checking : !place.connected ? O.no : list ? `✓ ${O.runs}` : ""}</span>
  </div>
  {#if !place.connected}
    <p data-what="removed">{O.removed}</p>
  {:else if fresh?.listTrouble}
    <p data-what="problem" data-why={codeOf(fresh.listTrouble)}>{whyWords(fresh.listTrouble, place, places, false)}</p>
  {:else if list && !models.length}
    <p data-what="no-models">{list.away ? O.onlyAway : O.noModels}</p>
  {:else if list}
    <p>{O.freeNoKey}</p>
    <ul>
      {#each models as model (model.name)}
        {const fit = $derived(fitWords(model, place))}
        <li data-model={model.name} data-can={CAN[model.fits]}><span class="name">{model.name}</span> {#if fit}<span class="fit {fit.kind}">{fit.says}</span>{/if}</li>
      {/each}
    </ul>
    {#if list.away}<p class="soft" data-what="away">{O.away(list.away)}</p>{/if}
  {/if}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if !place.connected}
    <div class="actions"><button data-control="main" data-do="connect" disabled={asks} onclick={connect}>{O.connect}</button></div>
  {:else if removes}
    <div class="ask" data-what="remove">
      <p>{O.removesNoKey(O.here)}</p>
      <div class="actions">
        <button data-control="main" data-do="remove-yes" disabled={asks} onclick={remove}>{O.remove}</button>
        <button data-control="quiet" data-do="remove-no" disabled={asks} onclick={() => ([removes, problem] = [false, ""])}>{O.cancel}</button>
      </div>
    </div>
  {:else if fresh}
    <div class="actions">
      <button data-control={list && isGood ? "quiet" : "main"} data-do="again" disabled={asks} onclick={look}>{O.again}</button>
      {#if !list || !isGood}<button data-control="quiet" data-do="ollama-page" title={SITE} onclick={() => openAddress(SITE)}>{O.ollamaPage} <span aria-hidden="true">↗</span></button>{/if}
      <button data-control="quiet" data-do="remove" disabled={asks} onclick={() => (removes = true)}>{O.remove}</button>
    </div>
  {/if}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .head span {
    flex: none;
    font-size: 13px;
  }
  h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }
  p,
  ul {
    margin: 0;
    padding: 0;
  }
  li {
    padding: 6px 0;
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 2px 12px;
    border-top: 1px solid var(--line);
  }
  .name {
    overflow-wrap: anywhere;
  }
  .fit:not(.good) {
    flex-basis: 100%;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .good {
    font-size: 13px;
    color: var(--good);
  }
  .wait,
  .bad {
    color: var(--wait);
  }
  .problem {
    color: var(--bad);
  }
  .ask {
    display: grid;
    gap: 8px;
    padding: 10px 14px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    box-shadow: inset 4px 0 var(--wait);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--control-space);
  }
  .actions [data-control="quiet"]:first-child {
    margin-inline-start: -11px;
  }
</style>
