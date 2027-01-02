<!-- One line above the conversation: the state, who answers, and the buttons. All the rest is behind
  „Подробности“; what asks for attention is never there. Without `line` only what is behind it is drawn:
  the window has the line. -->
<script lang="ts">
  import { type Paid, starts } from "desk-talk/view";
  import { around, pieces } from "desk-words";
  import type { Above } from "./above.svelte";
  import type { Top } from "./bridge";
  import { priceLine, tokensOf, W } from "./words";

  let { top, above, line, paid }: { top: Top; above: Above; line: boolean; paid: Required<Paid> } = $props();

  const number = $derived(around(W.head.number));
  const unknown = $derived(Object.entries(top.unknown));
</script>

{#if line}
  <div class="line">
    <b class="state" data-is="state" data-mark={above.state?.mark} role="status">{above.state?.words}</b>
    {#if top.paid.model}
      <span class="name soft" data-is="model">{#each pieces(2, W.head.answers) as one}{#if one === 0}<code>{top.paid.model}</code>{:else if one === 1}{top.paid.service}{:else}{one}{/if}{/each}</span>
    {/if}
    <button data-control="quiet" data-do="details" aria-expanded={above.details} onclick={() => (above.details = !above.details)}>{W.head.details}</button>
    {#if above.canEnd}
      <button data-control="quiet" data-do="end" title={W.head.endHint} onclick={() => above.askToEnd()}>{W.head.end}</button>
    {/if}
    {#if above.canGoOn}
      <button data-control="main" data-do="go-on" disabled={paid.busy} title={W.head.goOnHint} onclick={() => starts(paid, () => above.goOn())}>{paid.words.goOn}</button>
    {/if}
    {#if above.canStart}
      <button data-control={above.canGoOn ? "quiet" : "main"} data-do="fresh" disabled={paid.busy} title={W.head.freshHint} onclick={() => starts(paid, () => above.start())}>{paid.words.fresh}</button>
    {/if}
  </div>
{/if}

<div class="details" hidden={!above.details}>
  <p data-is="price">{priceLine(top.paid)}</p>
  {#if !top.paid.here}<p>{W.head.key}</p>{/if}
  <p>{top.paid.here ? W.head.readsHere : W.head.reads}</p>
  <p data-is="search">{top.noSearch ? W.head.noSearch : W.head.search}</p>
  {#if top.conversation}
    <p data-is="tokens">{tokensOf(top.conversation.spent)}</p>
    <p>{number.before}<code>{top.conversation.id}</code>{number.after}</p>
  {/if}
  {#if unknown.length}
    <p data-is="unknown">{W.head.unknown(unknown.map(([name, times]) => `${name} × ${times}`).join(", "))}</p>
  {/if}
</div>

<style>
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space, 4px);
    min-width: 0;
  }

  .state {
    flex-shrink: 0;
    margin-right: 4px;
  }

  .state::before {
    content: "";
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 6px;
    border-radius: 50%;
    background: var(--s);
  }

  .state[data-mark="good"]::before {
    background: var(--good, var(--accent, light-dark(#0b6b55, #83dcbd)));
  }

  .state[data-mark="wait"]::before {
    background: var(--wait, var(--b));
  }

  .state[data-mark="bad"]::before {
    background: var(--b);
  }

  .name {
    flex: 1;
    min-width: 40px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .details {
    max-height: 40vh;
    overflow-y: auto;
    font-size: 0.93em;
  }

  .line + .details {
    margin-top: 6px;
  }
</style>
