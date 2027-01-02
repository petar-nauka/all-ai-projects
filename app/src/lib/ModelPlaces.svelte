<!-- „Други модели“: one card for each place with models that is connected, Ollama first, and under them the
  platforms that can be. Opening the page asks only the connected ones and Ollama on this computer. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { CLOUD, type Connected, HERE, inRow, modelPlaces, NEW, newPlace, type Place, placesTurnedOn } from "./modelPlaces";
  import { O } from "./modelPlacesWords";
  import OwnOpenCode from "./OwnOpenCode.svelte";
  import PlaceCard from "./PlaceCard.svelte";
  import PlaceHere from "./PlaceHere.svelte";

  interface Props {
    back: { words: string; go: () => void };
    secrets: () => void;
    /** A place was connected or removed: the accounts are others now. */
    changed: () => void;
  }
  let { back, secrets, changed }: Props = $props();

  let places = $state.raw<Place[] | null>(null);
  let failed = $state(false);
  /** The platform whose form is open below. */
  let adds = $state("");
  /** What a new platform said on the card for a new one. */
  let just = $state.raw<ReadonlyMap<string, Connected>>(new Map());
  /** The accounts that work everywhere since the new version, until he has read it. */
  let turnedOn = $state.raw<string[]>([]);
  let page = $state<HTMLElement>();

  const all = $derived(places ?? []);
  const cards = $derived([...all.filter((one) => one.id !== HERE && one.id !== CLOUD && (one.connected || one.id === adds)), ...(adds === NEW ? [newPlace()] : [])]);
  const rest = $derived(all.filter((one) => one.id !== HERE && one.id !== CLOUD && !one.connected && one.id !== adds && one.address === null));
  const cloud = $derived(all.find((one) => one.id === CLOUD));
  const here = $derived(all.find((one) => one.id === HERE));

  async function read() {
    try {
      places = await modelPlaces();
      failed = false;
    } catch {
      failed = true;
    }
  }

  async function connected(id: string, said: Connected) {
    if (id === NEW) just = new Map(just).set(said.place, said);
    await read();
    if (adds === id) adds = "";
    changed();
  }
  async function removed(id: string) {
    just = new Map([...just].filter(([one]) => one !== id));
    await read();
    changed();
  }

  async function cancel() {
    const id = adds;
    adds = "";
    await tick();
    page?.querySelector<HTMLElement>(`[data-adds="${id}"]`)?.focus();
  }

  function understood() {
    turnedOn = [];
    void placesTurnedOn(true).catch(() => {});
  }

  onMount(async () => {
    void read();
    turnedOn = await placesTurnedOn(false).catch(() => []);
  });
</script>

<div class="page model-places" data-what="other-models" bind:this={page}>
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{O.title}</h1>
    <p class="soft">{O.about}</p>
  </header>
  {#if failed}<p class="bad" role="alert" data-what="failed">{O.failed}</p>{/if}
  {#if turnedOn.length}
    <p class="note" data-what="turned-on">{O.turnedOn(inRow(turnedOn), turnedOn.length)} <button data-control="quiet" data-do="understood" onclick={understood}>{O.understood}</button></p>
  {/if}
  {#if cloud}<PlaceCard place={cloud} places={all} {secrets} onconnected={(said) => connected(CLOUD, said)} onremoved={() => removed(CLOUD)} />{/if}
  {#if here}<PlaceHere place={here} places={all} changed={() => removed(HERE)} />{/if}
  {#each cards as place (place.id)}
    <PlaceCard {place} places={all} {secrets} just={just.get(place.id)} begin={place.id === adds} oncancel={place.id === adds ? cancel : undefined} onconnected={(said) => connected(place.id, said)} onremoved={() => removed(place.id)} />
  {/each}
  <OwnOpenCode />
  {#if places}
    <section class="rest" aria-label={O.ready}>
      <h2>{O.ready}</h2>
      <ul>
        {#each rest as place (place.id)}
          <li><span>{place.name}</span> <button data-control="quiet" data-adds={place.id} aria-label={`${O.connect}: ${place.name}`} onclick={() => (adds = place.id)}>{O.connect}</button></li>
        {/each}
      </ul>
      {#if adds !== NEW}<button data-control="quiet" data-adds={NEW} onclick={() => (adds = NEW)}>{O.addOwn}</button>{/if}
    </section>
  {/if}
</div>

<style>
  .page {
    max-width: 820px;
    margin: 0 auto;
    padding: 24px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 14px;
  }
  /* Its words begin where the title does. */
  header button {
    margin-inline-start: -11px;
  }
  h1 {
    margin: 14px 0 4px;
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    margin: 0 0 6px;
    font-size: 16px;
    font-weight: 600;
  }
  p,
  ul {
    margin: 0;
    padding: 0;
  }
  .note {
    padding: 10px 14px;
    border-radius: var(--f-note-corner);
    background: var(--card);
    box-shadow: inset 4px 0 var(--accent);
  }
  .rest {
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  li {
    padding: 4px 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    border-top: 1px solid var(--line);
  }
  li:last-child {
    border-bottom: 1px solid var(--line);
    margin-bottom: 6px;
  }
  .rest > button {
    margin-inline-start: -11px;
  }
  .soft {
    color: var(--soft);
    font-size: 13px;
  }
  .bad {
    color: var(--bad);
  }
</style>
