<!-- One place with models that takes a key: how it is connected, and when it is, what is left and its models.
  The page „Други модели“ and a new session show the same one. The key is here until the place has taken it. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { keyNames, type KeyName } from "./otherModels";
  import { openAddress } from "./desk";
  import { W as Limits } from "./limits-words";
  import {
    CLOUD, codeOf, connectPlace, type Connected, type Fresh, goesTo, isOfKey, isShut, keptModels, keyHints, keysFor, type List, listDay, moneyLines, NEW, OLLAMA_COST, type Place, refreshPlace, removePlace, titleOf, troublesOf, type Why, whyWords,
  } from "./modelPlaces";
  import { O } from "./modelPlacesWords";
  import PlaceModels from "./PlaceModels.svelte";

  interface Props {
    place: Place;
    /** For the name of one whose address he typed. */
    places?: Place[];
    /** The place was connected, and this is what it said. */
    onconnected: (said: Connected) => void;
    onremoved?: () => void;
    /** Where there is a way back from the form. */
    oncancel?: () => void;
    /** To „Тайни“, when it is locked. */
    secrets?: () => void;
    /** What it said when it was connected on another card. It is not asked again for it. */
    just?: Connected;
    /** The keyboard begins in the first field. */
    begin?: boolean;
  }
  let { place, places = [], onconnected, onremoved, oncancel, secrets, just, begin = false }: Props = $props();

  let typed = $state("");
  let name = $state("");
  let address = $state("");
  /** All names in „Тайни“, without a value; null while they are not known. */
  let keys = $state.raw<KeyName[] | null>(null);
  let fresh = $state.raw<Fresh | null>(null);
  /** The last list that came, also when the newest question brought none. */
  let list = $state.raw<List | null>(null);
  /** What came of „Свържи“ here. */
  let got = $state.raw<Connected | null>(null);
  let oldKey = $state("");
  let asks = $state<"" | "connect" | "refresh" | "remove">("");
  let doing = $state<"" | "change" | "remove">("");
  let open = $state(false);
  let why = $state.raw<Why | null>(null);
  let notRemoved = $state("");
  let now = $state(Date.now());
  let card = $state<HTMLElement>();
  /** The newest question; the answer of an earlier one is not shown. */
  let asked = 0;

  const isNew = $derived(place.id === NEW);
  const form = $derived(!place.connected || doing === "change");
  const goes = $derived(goesTo(place));
  const service = $derived(place.name || O.own);
  const nameOf = (id: number | null | undefined) => keys?.find((one) => one.number === id)?.name;
  const keyName = $derived(nameOf(place.keyId) ?? (got && got.keyId === place.keyId ? got.keyName : null));
  const ready = $derived(place.connected || !keys ? [] : keysFor(place, keys));
  const troubles = $derived(fresh ? troublesOf(fresh, place, places, list, now) : []);
  const isLocked = $derived(why === "locked" || [fresh?.listTrouble, fresh?.moneyTrouble].includes("locked"));

  /** He is connected, and the key is refused since then or is gone: a green sign would say the opposite. */
  const keyFails = $derived(place.connected && [fresh?.moneyTrouble, fresh?.listTrouble].some((one) => isOfKey(one) && !isShut(one)));

  const stands = $derived.by(() => {
    const code = codeOf(why) ?? codeOf(fresh?.moneyTrouble) ?? codeOf(fresh?.listTrouble);
    if (asks === "connect" || asks === "refresh") return "checking";
    if (code === "locked") return "locked";
    if (code === "wrongKey" || code === "refused") return "refused";
    if (code === "noNet" || code === "late" || code === "broken") return "unreachable";
    return place.connected ? "connected" : "none";
  });

  function take(said: Fresh) {
    now = Date.now();
    fresh = said;
    if (said.list) list = said.list;
  }

  async function readKeys() {
    keys = await keyNames().catch(() => null);
  }

  async function look() {
    if (asks) return;
    const mine = ++asked;
    asks = "refresh";
    try {
      const said = await refreshPlace(place.id);
      if (mine === asked) take(said);
    } catch (e) {
      if (mine === asked) take({ list: null, listTrouble: e as Why, money: null, moneyTrouble: null });
    } finally {
      if (mine === asked) asks = "";
    }
  }

  async function connect(keyId?: number) {
    if (asks) return;
    const mine = ++asked;
    asks = "connect";
    why = null;
    const before = { id: place.keyId, name: keyName };
    try {
      const given = isNew ? { address: address.trim(), name: name.trim() } : {};
      const said = await connectPlace(place.id, { ...given, ...(keyId === undefined ? { key: typed } : { keyId }) });
      if (mine !== asked) return;
      typed = "";
      doing = "";
      oldKey = before.id !== null && before.id !== said.keyId ? (before.name ?? "") : "";
      got = said;
      take(said);
      void readKeys();
      onconnected(said);
      // The button that had the keyboard is gone.
      void tick().then(() => card?.focus());
    } catch (e) {
      if (mine === asked) why = e as Why;
    } finally {
      if (mine === asked) asks = "";
    }
  }

  async function remove() {
    if (asks) return;
    const mine = ++asked;
    asks = "remove";
    notRemoved = "";
    try {
      await removePlace(place.id);
      [doing, oldKey, got, fresh, list, open] = ["", "", null, null, null, false];
      onremoved?.();
      void tick().then(() => card?.focus());
    } catch (e) {
      notRemoved = typeof e === "string" && e ? e : O.removeFailed(service);
    } finally {
      if (mine === asked) asks = "";
    }
  }

  function cancel() {
    // The answer that comes after this is of no use, but what the place took is taken: then the page says it.
    typed = "";
    why = null;
    if (doing) doing = "";
    else oncancel?.();
  }

  onMount(async () => {
    void readKeys();
    if (just) {
      got = just;
      take(just);
    } else if (place.connected) {
      const kept = await keptModels(place.id).catch(() => null);
      list ??= kept;
      void look();
    }
  });

  const first = (wants: boolean) => (field: HTMLElement) => {
    if (wants) field.focus();
  };
</script>

<section bind:this={card} tabindex="-1" data-place={place.id} data-state={stands} data-checked={fresh?.money?.at} aria-busy={!!asks} aria-label={titleOf(place)}>
  <div class="head">
    <h2>{titleOf(place)}</h2>
    <span class={keyFails && !asks ? "bad" : place.connected ? "good" : "soft"} role="status" data-what="state">
      {asks === "connect" ? O.asks : asks === "refresh" ? O.checking : keyFails ? O.keyFails : place.connected ? `✓ ${O.yes}` : O.no}
    </span>
  </div>

  {#if place.connected}{@render connected()}{/if}

  {#if form}
    <form
      data-what="key-form"
      onsubmit={(e) => {
        e.preventDefault();
        void connect();
      }}
    >
      {#if isNew}
        <p class="soft">{O.ownAbout}</p>
        <label>{O.name}<input data-field="name" maxlength="60" autocomplete="off" bind:value={name} {@attach first(begin)} /></label>
        <label>{O.address}<input data-field="address" required spellcheck="false" autocomplete="off" placeholder="https://" bind:value={address} /></label>
        <p class="soft">{O.addressHint}</p>
      {/if}
      {#if place.takesKey}
        <!-- Not a password for the browser under the window, which would offer to keep it. -->
        <label>{place.name ? O.keyFrom(place.name) : O.key}<input class="key" data-field="key" required={!isNew} spellcheck="false" autocomplete="off" placeholder={O.paste} bind:value={typed} {@attach first(doing === "change" || (begin && !isNew))} /></label>
        {#each keyHints(place) as hint (hint)}<p class="soft">{hint}</p>{/each}
      {/if}
      {#if !place.connected}
        <p data-what="to-whom" data-host={place.hosts.join(" ") || address}>{goes.goes}</p>
        {#each goes.more as line (line)}<p>{line}</p>{/each}
      {/if}
      {#if why}
        <p class="bad" role="alert" data-what="problem" data-why={codeOf(why)}>
          {whyWords(why, place, places, true)}
          {#if why === "locked" && secrets}<button type="button" data-control="quiet" data-do="secrets" onclick={secrets}>{O.toSecrets}</button>{/if}
        </p>
      {/if}
      <div class="actions">
        <button data-control="main" data-do="connect" disabled={!!asks}>{O.connect}</button>
        {#each ready as key (key.number)}
          <button type="button" data-control="quiet" data-do="take-key" data-key={key.number} disabled={!!asks} onclick={() => connect(key.number)}>{O.take(key.name)}</button>
        {/each}
        {#if place.keysPage}{@render link(O.getKey(place.name), place.keysPage, "get-key")}{/if}
        {#if place.textPage && !place.connected}{@render link(O.textPage(place.name), place.textPage, "text-page")}{/if}
        {#if doing === "change" || oncancel}<button type="button" data-control="quiet" data-do="cancel" disabled={asks === "connect"} onclick={cancel}>{O.cancel}</button>{/if}
      </div>
    </form>
  {/if}
</section>

{#snippet link(words: string, page: string, what: string)}
  <button type="button" data-control="quiet" data-do={what} title={page} onclick={() => openAddress(page)}>{words} <span aria-hidden="true">↗</span></button>
{/snippet}

{#snippet connected()}
  {#if fresh?.money}
    <div>
      {#each moneyLines(place, fresh.money, now) as line (line.what)}
        <p class="line" data-what="left"><span>{line.what}</span> {#if line.sum}<b>{line.sum}</b>{/if}</p>
      {/each}
    </div>
  {/if}
  <!-- What is left says it better, and a place without a key knows nobody. -->
  {#if got && got.keyId !== null && !(got.sure && fresh?.money)}<p data-what="sure">{got.sure ? O.sure(service) : O.unsure(service)}</p>{/if}
  {#each troubles as line (line)}<p class="wait" role="alert" data-what="problem" data-why={codeOf(fresh?.moneyTrouble) ?? codeOf(fresh?.listTrouble)}>{line}</p>{/each}
  {#if isLocked && !why && secrets}<p><button data-control="quiet" data-do="secrets" onclick={secrets}>{O.toSecrets}</button></p>{/if}
  {#if oldKey}<p data-what="old-key">{O.oldKey(oldKey)}</p>{/if}
  <p class="soft">{O.everywhere}</p>
  <p class="soft" data-what="key-and-list">
    {#if place.keyId === null}{O.noKey}{:else if keyName}{O.keyIn(keyName)}{/if}
    {#if list}{O.listFrom(listDay(list.at, now))}{/if}
  </p>
  {#if place.address}<p class="soft address">{place.address}</p>{/if}
  <div class="actions tight">
    {#if list}<button data-control="quiet" data-do="models" aria-expanded={open} onclick={() => (open = !open)}>{O.models(list.models.length)} <span aria-hidden="true">{open ? "▾" : "▸"}</span></button>{/if}
    <button data-control="quiet" data-do="refresh" disabled={!!asks} onclick={look}>{O.refresh}</button>
    {#if place.id === CLOUD}<button data-control="quiet" data-do="money" title={OLLAMA_COST} onclick={() => openAddress(OLLAMA_COST)}>{Limits.spending}</button>{/if}
    {#if place.takesKey}<button data-control="quiet" data-do="change-key" disabled={!!asks} aria-expanded={doing === "change"} onclick={() => ([doing, why] = ["change", null])}>{O.change}</button>{/if}
    <button data-control="quiet" data-do="remove" disabled={!!asks} aria-expanded={doing === "remove"} onclick={() => ([doing, notRemoved] = ["remove", ""])}>{O.remove}</button>
  </div>
  {#if doing === "remove"}
    <div class="ask" data-what="remove">
      <p>{place.keyId === null ? O.removesNoKey(service) : O.removes(service)}</p>
      {#if notRemoved}<p class="bad" role="alert" data-what="not-removed">{notRemoved}</p>{/if}
      <div class="actions">
        <button data-control="main" data-do="remove-yes" disabled={!!asks} onclick={remove}>{O.remove}</button>
        <button data-control="quiet" data-do="remove-no" disabled={!!asks} onclick={() => (doing = "")} {@attach first(true)}>{O.cancel}</button>
      </div>
    </div>
  {/if}
  {#if open && list}<PlaceModels {place} {list} />{/if}
{/snippet}

<style>
  section,
  form,
  .ask {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }
  section {
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  section:focus {
    outline: none;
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
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
  }
  label {
    display: grid;
    gap: 4px;
  }
  label,
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  input {
    min-width: 0;
    padding: 6px 12px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font-size: 15px;
  }
  .key:not(:placeholder-shown) {
    -webkit-text-security: disc;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space);
  }
  /* The words stand under the words above, and not the edge of the button. */
  .tight {
    margin-inline-start: -11px;
  }
  .line {
    padding: 5px 0;
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 12px;
  }
  .line + .line {
    border-top: 1px solid var(--line);
  }
  .line b {
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .address {
    overflow-wrap: anywhere;
  }
  .ask {
    padding: 10px 14px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    box-shadow: inset 4px 0 var(--wait);
  }
  .good {
    color: var(--good);
  }
  .wait {
    color: var(--wait);
  }
  .bad {
    color: var(--bad);
  }
</style>
