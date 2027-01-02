<!-- Before the first start of a session: whether it works in the project or in a separate copy. The copy is made by a
  press of its own; until it is there, „Пусни“ is not on the page, so nothing starts in the project by mistake. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Sessions } from "../desk";
  import { named, saidOf, sizeOf, type Step, troubleOf } from "../versions/versions";
  import { bridge, type Chosen, lacks, type Made } from "./copies";
  import { K } from "./words";

  interface Given {
    project: number;
    session: { id: number; copy: string | null; lead: boolean };
    disabled: boolean;
    /** He has chosen a copy and it is not there yet. */
    waits: boolean;
    came: (sessions: Sessions) => void;
    toPage: () => void;
  }
  let { project, session, disabled, waits = $bindable(), came, toPage }: Given = $props();

  let chosen = $state.raw<Chosen | null>(null);
  let making = $state(false);
  let step = $state.raw<Step | null>(null);
  let wrong = $state("");
  let much = $state(false);
  let made = $state.raw<Made | null>(null);

  // The session comes anew with each thing that is heard of it; only another one counts here.
  const shown = $derived(session.id);
  const leads = $derived(session.lead);
  // Another session, or another project, begins anew: always with the project.
  $effect(() => {
    const [of, , lead] = [project, shown, leads];
    [chosen, waits, wrong, much, made] = [null, false, "", false, null];
    if (lead || untrack(() => session.copy)) return;
    let last = true;
    void bridge.choice(of).then((now) => last && (chosen = now), () => {});
    return () => ((last = false), (waits = false));
  });

  const missing = $derived(chosen ? lacks(chosen) : []);
  const progress = $derived(step ? K.making(sizeOf(step.done), sizeOf(step.all)) : K.begins);

  async function make() {
    if (making) return;
    [making, step, wrong] = [true, null, ""];
    const id = session.id;
    try {
      const done = await bridge.give(id, much, (now) => (step = now));
      came(done.sessions);
      if (session.id === id) [made, waits] = [done.made, false];
    } catch (e) {
      const trouble = troubleOf(e);
      if (session.id !== id) return;
      much ||= trouble.state === "refused" && trouble.why.state === "much";
      wrong = saidOf(trouble) || K.stoppedByHim;
    } finally {
      making = false;
    }
  }
</script>

{#if session.copy}
  <p class="note" data-what="works-in-copy">
    {K.worksIn}
    {#if made}{K.made(made.files)} {#if made.without.length}{K.without(named(made.without))}{/if}{/if}
    <button type="button" data-control="quiet" data-do="to-copies" onclick={toPage}>{K.toPage}</button>
  </p>
{:else if chosen?.on && !session.lead}
  <fieldset disabled={disabled || making} data-what="works-in">
    <legend>{K.where}</legend>
    <label class={{ chosen: !waits }}>
      <input type="radio" name="works-in" value="project" checked={!waits} onchange={() => ((waits = false), (wrong = ""))} />
      <span><strong>{K.project}</strong> <span class="soft">{K.projectAbout}</span></span>
    </label>
    <label class={{ chosen: waits }}>
      <input type="radio" name="works-in" value="copy" checked={waits} onchange={() => (waits = true)} />
      <span><strong>{K.copy}</strong> <span class="soft">{K.copyAbout}</span></span>
    </label>
  </fieldset>
  {#if waits}
    <div class="says" data-what="before-copy">
      {#if chosen.size}<p>{K.gets(chosen.size.files, sizeOf(chosen.size.bytes))}</p>{/if}
      {#if missing.length}<p>{K.lacks} {named(missing)}. {K.lacksAbout}</p>{/if}
      {#if chosen.with.length}<p class="warn" data-what="same-data">{named(chosen.with)}: {K.sameData}</p>{/if}
      {#if chosen.points.length}<p class="warn" data-what="points">{K.points(named(chosen.points))}</p>{/if}
      {#if chosen.long}<p class="warn" data-what="long">{K.long}</p>{/if}
      <p class="soft">{K.trust}</p>
      {#if chosen.trouble}<p class="bad" role="alert">{saidOf(chosen.trouble)}</p>{/if}
      {#if wrong}<p class="bad" role="alert" data-what="not-made">{wrong}</p>{/if}
      <div class="row">
        {#if making}
          <p role="status">{progress}</p>
          <button type="button" data-control="quiet" data-do="stop-copy" onclick={() => bridge.stop(project)}>{K.stop}</button>
        {:else}
          <button type="button" data-control="main" data-do="make-copy" {disabled} onclick={make}>{much ? K.makeMuch : K.make}</button>
        {/if}
      </div>
    </div>
  {/if}
{/if}

<style>
  .says {
    display: grid;
    gap: 6px;
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  .soft {
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
  .warn {
    padding-inline-start: 10px;
    border-inline-start: 3px solid var(--wait);
  }
</style>
