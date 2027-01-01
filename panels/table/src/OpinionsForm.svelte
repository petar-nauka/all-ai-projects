<!-- One question to several at once. Nobody is told that there are others. -->
<script lang="ts">
  import type { Project } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import { O } from "./opinionWords";
  import { asksOf, modelOf, namesIn, type Prices, textOf, type Who } from "./opinions";
  import { type Host, type OpinionsHost, placeOf } from "./tables.svelte";
  import { seatWords, sessionName, troubleWords, W } from "./words";

  type Props = { project: number; about: Project; host: Host; opinions: OpinionsHost };
  let { project, about, host, opinions }: Props = $props();
  const place = $derived(placeOf(project));
  const rows = $derived(about.sessions.map((one) => ({ one, way: opinions.way(one.number) })));
  /** A tick from before holds only while the session can be asked. */
  const chosen = $derived(place.chosen.filter((n) => rows.some(({ one, way }) => one.number === n && !way.no)));
  /** Those that can be asked. Nothing until it is known. */
  let models = $state.raw<string[]>();
  let prices = $state.raw<Prices>({ of: "", all: {} });
  $effect(() => {
    let here = true;
    void opinions.models(project).then((all) => here && (models = all), () => here && (models = []));
    return () => (here = false);
  });
  const own = $derived(asksOf(place.models, models, prices, place.question));
  const whom = $derived<Who[]>([...chosen.map((session) => ({ session })), ...own.asks.map((name) => ({ model: modelOf(name) }))]);
  // The most that each can cost, for the text that would go.
  $effect(() => {
    const [question, all] = [place.question, models];
    if (!question.trim() || !all?.length) return;
    let here = true;
    const timer = setTimeout(async () => {
      const text = await textOf(question).catch(() => null);
      if (text === null) return;
      const found = await Promise.all(all.map(async (name) => [name, await opinions.price(project, name, text)] as const));
      if (here) prices = { of: question, all: Object.fromEntries(found) };
    }, 300);
    return () => ((here = false), clearTimeout(timer));
  });
  let busy = $state(false);
  let problem = $state("");
  let text = $state<string | null>(null);
  let names = $state.raw<string[]>([]);

  // What will not be covered, before he presses.
  $effect(() => {
    const [question, all] = [place.question, whom];
    if (!question.trim() || !all.length) return void (names = []);
    let here = true;
    const timer = setTimeout(() => void namesIn(project, question, all).then((found) => here && (names = found), () => {}), 300);
    return () => ((here = false), clearTimeout(timer));
  });

  const choose = (number: number, yes: boolean) => (place.chosen = [...place.chosen.filter((n) => n !== number), ...(yes ? [number] : [])]);

  const chooseModel = (name: string, yes: boolean) => (place.models = [...place.models.filter((n) => n !== name), ...(yes ? [name] : [])]);

  async function ask() {
    busy = true;
    problem = "";
    try {
      const asked = await opinions.begin(project, place.question, whom);
      Object.assign(place, { asked, making: false, question: "", chosen: [], models: [] });
    } catch (why) {
      problem = troubleWords(why);
    }
    busy = false;
  }
  const see = () => textOf(place.question).then((it) => ([text, problem] = [it, ""]), (why) => (problem = troubleWords(why)));
</script>

<form onsubmit={(e) => (e.preventDefault(), void ask())} data-is="opinions-form">
  <p class="soft">{O.aloneHint}</p>
  <label>{W.question}
    <textarea rows="6" data-field="question" readonly={busy} bind:value={place.question}></textarea>
  </label>
  <p class="soft">{W.questionHint}</p>
  {#if names.length}<p class="notice" data-is="names">{O.inQuestion(names.join(", "))}</p>{/if}
  <fieldset>
    <legend>{O.who}</legend>
    {#each rows as { one, way } (one.number)}
      <label class="seat">
        <input type="checkbox" data-seat={one.number} disabled={busy || !!way.no} checked={chosen.includes(one.number)} onchange={(e) => choose(one.number, e.currentTarget.checked)} />
        <span><b>{sessionName(one)}</b> <span class="soft">{seatWords(one)}</span>{#if host.mark}<br /><span class="stands">{@render host.mark(one.number)}</span>{/if}</span>
        <span class={{ soft: !way.pays }} data-is="way">{way.no ?? [way.pays ? O.pays : O.message, way.himself && O.himself].filter(Boolean).join(" · ")}</span>
      </label>
    {/each}
    {#each models ?? [] as name (name)}
      {const price = $derived(own.price(name))}
      <label class="seat">
        <input type="checkbox" data-model={name} disabled={busy || (price && "no" in price)} checked={place.models.includes(name) && !(price && "no" in price)} onchange={(e) => chooseModel(name, e.currentTarget.checked)} />
        <span><b>{name}</b> <span class="soft">{seatWords(modelOf(name))}</span></span>
        <span data-is="way">{!price ? O.pays : "no" in price ? price.no : [O.pays, O.most(price.most), price.more].filter(Boolean).join(" · ")}</span>
      </label>
    {/each}
    <p class="soft">{rows.filter(({ way }) => !way.no).length + (models?.length ?? 0) < 2 ? O.fewSessions : O.whoHint} {models?.length ? O.onlyQuestion : O.addModels}</p>
  </fieldset>
  <p class="soft">{O.remembers} {O.noWall}</p>
  <div class="actions">
    {#if problem}<p role="alert">{problem}</p>{/if}
    <button data-control="main" data-do="ask" disabled={busy || own.waits || whom.length < 2 || !place.question.trim()}>{O.ask}</button>
    <button type="button" data-control="quiet" data-do="text" disabled={busy || !place.question.trim()} onclick={see}>{O.exact}</button>
    <button type="button" data-control="quiet" data-do="cancel" disabled={busy} onclick={() => (place.making = false)}>{W.cancel}</button>
  </div>
</form>
{#if text !== null}
  <Dialog name="text" title={O.exactTitle} action={O.ask} ready={whom.length > 1 && !own.waits && !busy} act={() => ask()} close={() => (text = null)}>
    <pre data-is="text">{text}</pre>
  </Dialog>
{/if}

<style>
  fieldset {
    margin: 12px 0;
    padding: 4px 12px 8px;
    border: 1px solid var(--l);
    border-radius: var(--f-table-note, 8px);
    corner-shape: var(--f-table-curve, round);
  }

  .seat {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 8px;
    cursor: pointer;
  }

  .seat > :nth-child(2) {
    flex: 1;
    min-width: min(100%, 200px);
    overflow-wrap: anywhere;
  }

  .stands,
  .seat > :last-child {
    font-size: 0.93em;
  }

  .notice {
    padding: 6px 10px;
    border: 1px solid var(--wait, light-dark(#855f00, #cca700));
    border-radius: var(--f-table-note, 8px);
    corner-shape: var(--f-table-curve, round);
    overflow-wrap: anywhere;
  }

  pre {
    margin: 4px 0;
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
