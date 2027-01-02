<!-- What he pressed, before it goes: the whole text and the session that gets it. For some seconds it can be taken back;
  where one press is not enough, it waits for „Изпрати“. -->
<script lang="ts">
  import { boards, type Going } from "./boards.svelte";
  import { needs } from "./board";
  import { T } from "./words";

  let { one }: { one: Going } = $props();

  let now = $state(Date.now());
  $effect(() => {
    if (one.step !== "counts") return;
    const clock = setInterval(() => (now = Date.now()), 200);
    return () => clearInterval(clock);
  });
  const left = $derived(Math.max(1, Math.ceil((one.until - now) / 1000)));
  const why = $derived(one.why && (typeof one.why === "string" ? T.why[one.why] : T.why.no(one.why.no)));
  /** What else speaks for a second look, beside the first reason. */
  const also = $derived(one.why === "decides" || one.why === "unseen" ? needs(one.title, one.what) : null);
  /** A key that is held down says nothing. */
  const once = (e: KeyboardEvent) => e.repeat && (e.key === "Enter" || e.key === " ") && e.preventDefault();
</script>

<div class="going" data-going={one.step} role="status">
  <p class="head">
    {#if one.step === "counts"}<b class="good">{T.goes(one.name, left)}</b>
    {:else if one.step === "goes"}<b>{T.isGoing(one.name)}</b>
    {:else if one.step === "over"}<b class="good">{T.became[one.became!](one.name)}</b>
    {:else}<b class="wait">{T.notYet}</b><span class="soft">{T.to(one.name)}</span>{/if}
  </p>
  {#if one.step === "changed"}<p>{T.why.changed}</p>{/if}
  {#if one.step !== "over"}<p class="text">{one.text}</p>{/if}
  {#if one.step === "asks" && why}<p class="why">{why}</p>{#if also}<p class="why">{T.why[also]}</p>{/if}{/if}
  {#if one.step === "counts"}
    <!-- He has three seconds for it: it is the button that is seen first. -->
    <p class="act"><button data-control="main" data-do="back" onclick={() => boards.takeBack(one.id)}>{T.back}</button></p>
  {:else if one.step === "asks"}
    <p class="act">
      <!-- In this order: „Отказ“ stands where „Върни“ stood, so a press that came too late sends nothing. -->
      <button data-control="quiet" data-do="cancel" onclick={() => boards.takeBack(one.id)}>{T.cancel}</button>
      <button data-control="main" data-do="send" aria-disabled={!one.ripe} onkeydown={once} onclick={() => void boards.send(one.id)}>{T.send}</button>
    </p>
  {:else if one.step === "changed"}
    <p class="act"><button data-control="quiet" data-do="cancel" onclick={() => boards.takeBack(one.id)}>{T.close}</button></p>
  {/if}
</div>

<style>
  .going {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 7px;
    padding: 10px 13px;
    border: 1px solid var(--line);
    border-inline-start: 4px solid var(--accent);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  [data-going="asks"],
  [data-going="changed"] {
    border-inline-start-color: var(--wait);
  }
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .head,
  .act {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 10px;
    align-items: baseline;
  }
  .good {
    color: var(--good);
  }
  .wait {
    color: var(--wait);
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .why {
    font-size: 13px;
  }
  .text {
    max-height: 240px;
    overflow: auto;
    padding: 8px 12px;
    border-radius: var(--f-note-corner);
    background: var(--chosen);
    color: var(--on-chosen);
    white-space: pre-wrap;
  }
</style>
