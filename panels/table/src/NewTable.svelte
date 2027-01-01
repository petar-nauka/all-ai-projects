<script lang="ts">
  import { begin, type Project, rename } from "./bridge";
  import Makers from "./Makers.svelte";
  import { type Host, placeOf } from "./tables.svelte";
  import { makersOf, seatWords, sessionName, troubleWords, W } from "./words";

  /** `titled`: nothing stands over it that says what it is. */
  let { project, about, host, titled = true }: { project: number; about: Project; host: Host; titled?: boolean } = $props();
  const place = $derived(placeOf(project));
  /** In the order in which they were chosen: so they stand in the file. */
  const chosen = $derived(place.chosen.map((n) => about.sessions.find((s) => s.number === n)).filter((s) => s !== undefined));
  const makers = $derived(makersOf(chosen));
  let asks = $state(false);
  let busy = $state(false);
  let problem = $state("");
  /** By itself, so that news of the project do not take away what he is typing. */
  const kept = $derived(about.owner);
  let name = $derived(kept);
  /** Gives whether the name is kept. The table waits for it. */
  let naming = Promise.resolve(true);

  function call() {
    problem = "";
    naming = rename(name).then(() => true, (why) => ((problem = troubleWords(why)), false));
  }

  function choose(number: number, yes: boolean) {
    place.chosen = [...place.chosen.filter((n) => n !== number), ...(yes ? [number] : [])];
  }

  async function make() {
    busy = true;
    if (!(await naming)) {
      busy = false;
      return;
    }
    problem = "";
    try {
      const file = await begin(project, place.question, chosen.map((s) => s.number));
      Object.assign(place, { file, making: false, question: "", chosen: [] });
    } catch (why) {
      problem = troubleWords(why);
    }
    busy = false;
  }
  function press() {
    // A maker that is not known may be any other.
    if ((makers.length > 1 || chosen.some((s) => !s.maker)) && !about.allowed) asks = true;
    else void make();
  }
</script>

<form onsubmit={(e) => (e.preventDefault(), press())}>
  {#if titled}<h2>{W.make}</h2>{/if}
  <label>{W.question}
    <!-- svelte-ignore a11y_autofocus -->
    <textarea autofocus rows="6" data-field="question" readonly={busy} bind:value={place.question}></textarea>
  </label>
  <p class="soft">{W.questionHint}</p>
  <fieldset>
    <legend>{W.who}</legend>
    {#each about.sessions as one (one.number)}
      {const at = $derived(chosen.indexOf(one))}
      <label class="seat">
        <input type="checkbox" data-seat={one.number} checked={at >= 0} onchange={(e) => choose(one.number, e.currentTarget.checked)} />
        <span><b>{sessionName(one)}</b> <span class="soft">{seatWords(one)}{one.writes ? "" : ` · ${W.readOnly}`}</span>{#if host.mark}<br /><span class="stands">{@render host.mark(one.number)}</span>{/if}</span>
        {#if at >= 0}<span class="soft">{at + 1}</span>{/if}
      </label>
    {/each}
    <p class="soft">{about.sessions.length < 2 ? W.fewSessions : W.whoHint}</p>
  </fieldset>
  <label>{W.name}
    <input class="name" data-field="name" maxlength="40" readonly={busy} bind:value={name} onchange={call} />
  </label>
  <p class="soft">{W.nameHint}</p>
  <div class="actions">
    {#if problem}<p role="alert">{problem}</p>{/if}
    <button data-control="main" data-do="begin" disabled={busy || chosen.length < 2 || !place.question.trim()}>{W.begin}</button>
    <button type="button" data-control="quiet" data-do="cancel" disabled={busy} onclick={() => (place.making = false)}>{W.cancel}</button>
  </div>
</form>
{#if asks}<Makers {project} {makers} close={() => (asks = false)} then={make} />{/if}

<style>
  h2 {
    margin: 0 0 8px;
    font-family: var(--f-table-title-family, inherit);
    font-size: 1.2em;
    font-weight: var(--f-table-title-weight, bold);
  }

  fieldset {
    margin: 12px 0;
    padding: 4px 12px 8px;
    border: 1px solid var(--l);
    border-radius: var(--f-table-note, 8px);
    corner-shape: var(--f-table-curve, round);
  }

  .seat {
    display: flex;
    align-items: baseline;
    gap: 8px;
    cursor: pointer;
  }

  .seat > :nth-child(2) {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .name {
    display: block;
    width: min(100%, 280px);
    padding: 4px 8px;
  }

  .stands {
    font-size: 0.93em;
  }
</style>
