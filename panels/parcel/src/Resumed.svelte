<!-- At the start of the program, before the projects are shown: what became of a bringing that was
  cut by a sudden end. `ready` is called when the projects may be shown. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { forget, heard, resumeAgain, resumed, type Told as Result } from "./bridge";
  import Frame from "./Frame.svelte";
  import Told from "./Told.svelte";
  import { asTrouble, awayWords, finishedWords, undoneWords, W } from "./words";

  type Props = {
    /** With the project that came in, when he was told of one. */
    ready: (project?: number) => void;
    /** Asked from another page of the running program: it tries once more. */
    again?: boolean;
  };
  let { ready, again = false }: Props = $props();
  let told = $state.raw<Result>();
  let busy = $state(true);
  /** It goes by itself, whether the window takes it away or not. */
  let over = $state(false);
  let asks = $state(false);
  let problem = $state("");
  const waits = $derived(told?.kind === "away" || told?.kind === "refused");
  const step = $derived(asks ? "give-up" : busy ? "busy" : (told?.kind ?? "busy"));

  const end = () => {
    over = true;
    ready(told?.kind === "finished" ? told.project : undefined);
  };
  async function look(ask: () => Promise<Result>) {
    [busy, problem] = [true, ""];
    try {
      told = await ask();
      if (told.kind === "nothing") end();
    } catch (why) {
      told = { kind: "refused", words: asTrouble(why).words };
    }
    busy = false;
  }
  // svelte-ignore state_referenced_locally
  onMount(() => void look(again ? resumeAgain : resumed));

  /** One that still waits is told again at the next start. */
  const onward = () => {
    if (!waits) void heard();
    end();
  };
  const giveUp = () => forget().then(end, (why) => ([problem, asks] = [asTrouble(why).words, false]));
  const leave = () => {
    if (asks) asks = false;
    else if (!busy) onward();
  };
</script>

{#if over}
  <!-- The projects are shown. -->
{:else if busy && !told}
  <!-- It is nearly always over before anybody could read this. -->
  <p class="wait" role="status" data-resuming>{W.resuming}</p>
{:else if told && told.kind !== "nothing"}
  <Frame name="resumed" title={asks ? W.giveUpTitle : W.resumedTitle} {step} {problem} {leave}>
    {#if asks}
      <p>{W.giveUpText}</p>
    {:else if told.kind === "undone"}
      <p data-told>{undoneWords(told.name)}</p>
    {:else if told.kind === "finished"}
      <p data-told>{finishedWords(told.name)}</p>
      <Told {told} />
    {:else if told.kind === "away"}
      <p data-told>{awayWords(told.name, told.folder)}</p>
      <p>{W.away}</p>
    {:else}
      <p data-told>{told.words}</p>
    {/if}
    {#snippet ways()}
      {#if asks}
        <button type="button" data-control="main" data-tone="danger" data-do="forget" onclick={giveUp}>{W.giveUpDo}</button>
        <button type="button" data-control="quiet" data-do="cancel" onclick={() => (asks = false)}>{W.cancel}</button>
      {:else if waits}
        <button type="button" data-control="main" data-do="again" disabled={busy} onclick={() => look(resumeAgain)}>{W.again}</button>
        <button type="button" data-control="quiet" data-do="onward" disabled={busy} onclick={onward}>{W.onward}</button>
        {#if told?.kind === "away"}
          <button type="button" data-control="quiet" data-tone="danger" data-do="give-up" disabled={busy} onclick={() => (asks = true)}>{W.giveUp}</button>
        {/if}
      {:else}
        <button type="button" data-control="main" data-do="onward" disabled={busy} onclick={onward}>{W.onward}</button>
      {/if}
    {/snippet}
  </Frame>
{/if}

<style>
  p {
    margin: 0 0 8px;
    overflow-wrap: anywhere;
  }

  .wait {
    padding: 16px 20px;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    animation: comes 0s 0.6s both;
  }

  @keyframes comes {
    from {
      visibility: hidden;
    }
    to {
      visibility: visible;
    }
  }
</style>
