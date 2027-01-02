<!-- „Друг модел“ in a session: one list with the models of all connected places, and under it what is chosen and from
  what it is paid. With nothing connected the card of Ollama stands here instead, and the list comes in its place.
  The button that starts it is in the view of the session. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Client, OtherModel, Project, Session } from "./desk";
  import { C } from "./modelChoiceWords";
  import { groups, modelOf } from "./modelList";
  import {
    CAN, canWork, type Chosen, CLOUD, type Connected, fitWords, type Fresh, HERE, isOfKey, isOnIn, isShut, keptModels, lastModel, type List, type Model, modelByName, type Place, priceWords, refreshPlace, titleOf, troublesOf, type Why,
  } from "./modelPlaces";
  import { O } from "./modelPlacesWords";
  import { isOfAFile } from "./otherModels";
  import { howPaid, paidFrom } from "./paidWords";
  import PlaceCard from "./PlaceCard.svelte";
  import { room } from "./room.svelte";

  interface Props {
    project: Project;
    session: Session;
    /** What the session would start with now; null while it has a login. */
    model: OtherModel | null;
    client: Client;
    disabled: boolean;
  }
  let { project, session, model, client, disabled }: Props = $props();

  /** A list from before is shown at once, and after this asked anew. */
  const OLD = 24 * 60 * 60 * 1000;

  let lists = $state.raw<ReadonlyMap<string, List>>(new Map());
  let asks = $state.raw<ReadonlySet<string>>(new Set());
  /** Why a list was not read, or its key not taken. */
  let troubles = $state.raw<ReadonlyMap<string, Fresh>>(new Map());
  let words = $state("");
  let open = $state.raw<ReadonlySet<string>>(new Set());
  /** The place for which he writes a name. */
  let names = $state("");
  let name = $state("");
  let problem = $state("");
  let choosing = $state(false);
  let last = $state.raw<Chosen | null>(null);

  const on = $derived(room.places.filter((one) => isOnIn(one, project.allowed)));
  const withKey = $derived(room.places.filter((one) => one.connected && one.id !== HERE));
  const cloud = $derived(room.places.find((one) => one.id === CLOUD));
  const here = $derived(on.find((one) => one.id === HERE));
  const own = $derived(room.placeOfAccount(session.profile));
  const chosen = $derived<Chosen | null>(model && own && !isOfAFile(model.model) ? { place: own.id, model: model.model } : null);
  const known = $derived(modelOf(lists, chosen));
  const curated = (place: string) => room.services.filter((one) => one.place === place && one.client === "opencode").flatMap((one) => one.models.map((each) => each.name));
  /** Over the groups, and not when it stands in its own, opened: one thing is marked once. */
  const above = $derived(last && !words.trim() && !open.has(last.place) ? last : null);
  const all = $derived(groups(on, lists, words, open, curated, above));
  const lastKnown = $derived(modelOf(lists, above));
  const lastPlace = $derived(on.find((one) => one.id === last?.place));
  const isOn = (place: Place, one: Model) => chosen?.place === place.id && chosen.model === one.name;

  const change = <T,>(set: ReadonlySet<T>, one: T, is: boolean) => new Set(is ? [...set, one] : [...set].filter((each) => each !== one));

  async function read(place: string) {
    const kept = place === HERE ? null : await keptModels(place).catch(() => null);
    if (kept && !lists.has(place)) lists = new Map(lists).set(place, kept);
    if (kept && Date.now() - kept.at < OLD) return;
    await ask(place);
  }
  async function ask(place: string) {
    if (asks.has(place)) return;
    asks = change(asks, place, true);
    const fresh = await refreshPlace(place).catch((why: Why): Fresh => ({ list: null, listTrouble: why, money: null, moneyTrouble: null }));
    if (fresh.list) lists = new Map(lists).set(place, fresh.list);
    // That it did not say how much is left is for „Други модели“, and a key that was not taken is for here too.
    const said = { ...fresh, moneyTrouble: isOfKey(fresh.moneyTrouble) ? fresh.moneyTrouble : null };
    const left = new Map(troubles);
    left.delete(place);
    troubles = said.listTrouble || said.moneyTrouble ? left.set(place, said) : left;
    asks = change(asks, place, false);
  }
  const read_ = new Set<string>();
  $effect(() => {
    for (const { id } of on) if (!read_.has(id)) untrack(() => (read_.add(id), void read(id)));
  });

  async function choose(place: string, wanted: string, program: Client = place === CLOUD && client === "claude-code" && model ? "claude-code" : "opencode") {
    if (disabled || choosing) return;
    choosing = true;
    problem = await room.chooseModel(session, place, wanted, program);
    choosing = false;
    if (!problem) [names, name] = ["", ""];
  }
  async function byName(place: Place, text: string) {
    const wanted = text.trim();
    const good = await modelByName(place.id, wanted).catch(() => undefined);
    if (!good) return void (problem = good === null ? C.badName(titleOf(place), wanted) : O.why.unknown);
    await choose(place.id, good.name);
  }

  /** In „Друг модел“ the one that he used last stands chosen. Not in a session from a file: there he chooses. */
  async function begin() {
    last = await lastModel(project.id).catch(() => null);
    if (last && !model && !chosen) await choose(last.place, last.model);
  }
  async function connected(said: Connected) {
    if (said.list) lists = new Map(lists).set(CLOUD, said.list);
    await room.readProfiles().catch((e) => (problem = String(e)));
    await begin();
  }
  onMount(() => void (async () => (await room.readPlaces(), await begin()))());

  const pays = $derived.by(() => {
    if (!chosen || !own) return "";
    const from = { place: own.address === null ? own.id : null, name: own.name };
    if (howPaid(from) === "account" && known?.price.kind === "free") return O.free(own.name);
    const asks = howPaid(from) === "account" && (!known || known.price.kind === "unknown");
    return `${paidFrom(from)}${asks ? ` ${C.notKnown(own.name)}` : ""}`;
  });
  const field = (node: HTMLElement) => node.focus();
</script>

{#snippet row(place: Place, one: Model)}
  {const fit = $derived(fitWords(one, place))}
  {const can = $derived(canWork(one))}
  <li>
    <button
      type="button"
      data-row
      class={["model", { chosen: isOn(place, one) }]}
      data-model={one.name}
      data-place={place.id}
      data-price={one.price.kind === "free" && place.id !== HERE ? "free-by-word" : one.price.kind}
      data-can={CAN[one.fits]}
      aria-pressed={isOn(place, one)}
      aria-disabled={!can || disabled || choosing}
      onclick={() => can && void choose(place.id, one.name)}
    >
      <span class="name">{one.name}</span> <span class="soft">{priceWords(one, place)}</span>
      {#if fit && fit.kind !== "good"}<span class="fit {fit.kind}">{fit.says}</span>{/if}
    </button>
  </li>
{/snippet}

<div class="choice" data-what="model-choice" aria-busy={asks.size > 0 || choosing}>
  {#if model && isOfAFile(model.model)}<p class="wait" data-what="of-a-file">{C.ofFile}</p>{/if}
  {#if !withKey.length && cloud}
    <p>{C.nothing}</p>
    <PlaceCard place={cloud} places={room.places} secrets={() => room.toSecrets()} onconnected={(said) => void connected(said)} begin />
  {:else if !on.some((one) => one.id !== HERE)}
    <p>{C.notHere} <button type="button" data-control="quiet" data-do="to-settings" onclick={() => room.toSettings(project.id)}>{C.settings}</button></p>
  {:else}
    <input type="search" data-field="find" placeholder={C.find} aria-label={C.find} bind:value={words} onkeydown={(e) => e.key === "Enter" && e.preventDefault()} />
  {/if}
  {#if on.length && (on.some((one) => one.id !== HERE) || all.some((one) => one.of))}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex: it is scrolled with the keyboard. -->
    <div class="list" data-what="models" role="group" aria-label={C.list} tabindex="0">
      {#if lastKnown && lastPlace}
        <section data-group="last"><h3>{C.last}</h3><ul>{@render row(lastPlace, lastKnown)}</ul></section>
      {/if}
      {#each all as { place, models, of } (place.id)}
        {const trouble = $derived(troubles.get(place.id))}
        {#if place !== here || of || words.trim() === ""}
          <section data-group={place.id} data-state={asks.has(place.id) ? "asks" : troubles.has(place.id) ? "silent" : "read"}>
            <h3>
              {place === here && !withKey.length ? C.hereToo : titleOf(place)}
              {#if !words.trim() && of > models.length + Number(above?.place === place.id && !!lastKnown)}
                <button type="button" data-control="quiet" data-do="all" aria-expanded="false" onclick={() => (open = change(open, place.id, true))}>{C.all(of)} ▾</button>
              {:else if open.has(place.id) && !words.trim()}
                <button type="button" data-control="quiet" data-do="fewer" aria-expanded="true" onclick={() => (open = change(open, place.id, false))}>{C.less} ▴</button>
              {/if}
            </h3>
            <ul>{#each models as one (one.name)}{@render row(place, one)}{/each}</ul>
            {#if asks.has(place.id) && !lists.has(place.id)}<p class="soft">{C.reading}</p>
            {:else if trouble}
              <p class="soft" data-what="trouble">
                {troublesOf(trouble, place, room.places, lists.get(place.id) ?? null, Date.now()).join(" ")}
                {#if [trouble.listTrouble, trouble.moneyTrouble].some((why) => isOfKey(why) && !isShut(why))}
                  <button type="button" data-control="quiet" data-do="to-models" onclick={() => room.toModels()}>{C.open}</button>
                {:else}
                  <button type="button" data-control="quiet" data-do="again" disabled={asks.has(place.id)} onclick={() => void ask(place.id)}>{O.again}</button>
                {/if}
              </p>
            {/if}
            {#if !words.trim() && place !== here}
              {#if names === place.id}
                <div class="by-name">
                  <input data-field="model-name" placeholder={C.name(titleOf(place))} aria-label={C.name(titleOf(place))} bind:value={name} {@attach field} onkeydown={(e) => e.key === "Enter" && (e.preventDefault(), name.trim() && void byName(place, name))} />
                  <button type="button" data-control="quiet" data-do="use-name" disabled={!name.trim() || disabled || choosing} onclick={() => void byName(place, name)}>{C.useIt}</button>
                </div>
              {:else}
                <button type="button" data-row class="model" data-do="by-name" aria-label={C.byNameOf(titleOf(place))} onclick={() => ([names, name] = [place.id, ""])}>{C.byName}</button>
              {/if}
            {/if}
          </section>
        {/if}
      {/each}
      {#if words.trim() && !all.length}
        <p data-what="none">{C.none(words.trim())}</p>
        <div class="by-name">
          {#each on.filter((one) => one.id !== HERE) as place (place.id)}
            <button type="button" data-control="quiet" data-do="use-name" data-place={place.id} disabled={disabled || choosing} onclick={() => void byName(place, words)}>{C.use(words.trim(), titleOf(place))}</button>
          {/each}
        </div>
      {/if}
    </div>
    {#if on.some((one) => one.id !== HERE)}<p class="soft" data-what="per-million">{O.perMillion}</p>{/if}
  {/if}
  {#if !withKey.length}
    <p class="soft">{C.others} <button type="button" data-control="quiet" data-do="to-models" onclick={() => room.toModels()}>{C.open}</button></p>
  {/if}
  {#if problem}<p class="bad" role="alert" data-what="problem">{problem}</p>{/if}
  {#if chosen && own}
    <div data-what="chosen" data-place={own.id} data-chosen={chosen.model}>
      <p class="big">{chosen.model} · {titleOf(own)}</p>
      <p data-what="pays-how">{pays}</p>
      {#if known && !canWork(known)}<p class="bad" role="alert">{fitWords(known, own)?.says}</p>{/if}
    </div>
  {:else if withKey.length}
    <p class="soft">{C.chooseOne}</p>
  {/if}
</div>

<style>
  .choice {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
  }
  p,
  h3,
  ul {
    margin: 0;
    padding: 0;
  }
  ul {
    list-style: none;
  }
  input {
    min-width: 0;
    padding: 7px 12px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  .list {
    /* „Пусни“ stands under it and has to be in sight. */
    max-height: clamp(180px, 34vh, 420px);
    overflow: auto;
    padding: 4px 0;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .list p {
    padding: 4px 14px;
  }
  h3 {
    min-height: 32px;
    padding: 2px 8px 2px 14px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
    font-weight: 600;
  }
  .model {
    width: 100%;
    padding: 6px 14px 6px 11px;
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 12px;
    border: 0;
    border-left: 3px solid transparent;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .model:hover:not([aria-disabled="true"]) {
    background: color-mix(in srgb, currentColor 7%, transparent);
  }
  .model.chosen {
    border-left-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }
  .model[aria-disabled="true"] {
    cursor: default;
  }
  .model[aria-disabled="true"] .name {
    color: var(--soft);
  }
  .name,
  .big {
    overflow-wrap: anywhere;
  }
  .big {
    font-weight: 600;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .fit {
    flex: 1 0 100%;
    font-size: 13px;
    color: var(--soft);
  }
  .by-name {
    padding: 4px 14px;
    display: flex;
    flex-wrap: wrap;
    gap: 6px var(--control-space);
  }
  .by-name input {
    flex: 1 1 220px;
  }
  .wait {
    padding: 8px 12px;
    border-left: 5px solid var(--wait);
  }
  .bad {
    color: var(--bad);
  }
</style>
