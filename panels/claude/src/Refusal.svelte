<!-- In the row of the buttons of what waits, under what is asked: the words for a refusal, and the
  answers that the common cards have no button for. -->
<script lang="ts">
  import type { Waiting } from "desk-talk/talk";
  import type { ClaudeTalk } from "./talk.svelte";
  import { W } from "./words";

  let { one, talk, then }: { one: Waiting; talk: ClaudeTalk; then: (what: () => void) => void } = $props();
  const stops = $derived(talk.top?.turn === "stops");
</script>

<div class="refusal" data-refusal={one.number}>
  {#if one.kind === "cannot"}
    <p>{W.refusal.cannotWhat}</p>
    <button type="button" data-control="quiet" data-do="cannot" disabled={stops} onclick={() => then(() => talk.cannot(one.number))}>{W.refusal.cannot}</button>
  {:else}
    {#if one.kind === "question"}
      <button type="button" data-control="quiet" data-do="refuse-question" disabled={stops} onclick={() => then(() => talk.decide(one.number, "decline"))}>{W.refusal.question}</button>
    {/if}
    <label>
      {W.refusal.ifYou}
      <input
        type="text"
        data-do="words"
        aria-label={one.kind === "question" ? W.refusal.whyQuestion : W.refusal.whyRequest}
        placeholder={W.refusal.hint}
        onkeydown={(e) => e.key === "Enter" && e.preventDefault()}
        bind:value={() => talk.words[one.number] ?? "", (text) => (talk.words[one.number] = text)}
      />
    </label>
  {/if}
</div>

<style>
  /* Its parts stand in the row themselves. */
  .refusal {
    display: contents;
  }

  p {
    flex: 1 1 100%;
    margin: 0;
  }

  label {
    display: flex;
    flex: 1 1 300px;
    align-items: center;
    gap: 6px;
    min-width: 0;
    margin-left: 6px;
    white-space: nowrap;
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 3px 8px;
    border: 1px solid var(--field-line, var(--line, light-dark(#8a929d, #6b7480)));
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--field, none);
    color: var(--on-field, inherit);
    font: inherit;
  }

  input::placeholder {
    color: var(--s);
    opacity: 1;
  }
</style>
