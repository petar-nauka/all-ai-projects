<!-- One line above the conversation: the state and the model. All the rest is behind „Подробности“;
  what asks for attention is never there. Without `line` only what is behind it is drawn: the
  window has the line. -->
<script lang="ts">
  import { around, pieces } from "desk-words";
  import type { Above } from "./above.svelte";
  import { W } from "./words";
  import type { Top } from "./bridge";

  let { top, above, line }: { top: Top; above: Above; line: boolean } = $props();

  const turn = $derived.by(() => {
    if (!top.turn) return W.turn.none;
    if (top.turn === "stops") return W.turn.stops;
    if (top.waiting) return W.turn.waits;
    return top.turn === "works" ? W.turn.works : W.turn.sent;
  });
  const sum = (of: Record<string, number>) => Object.values(of).reduce((a, b) => a + b, 0);
  const lists = $derived([
    { is: "unknown", words: around(W.head.unknown), all: top.unknown },
    { is: "notices", words: around(W.head.notices), all: top.notices },
  ]);
  const said = $derived({ process: around(W.process.label), turn: around(W.turn.label), commands: around(W.head.commands), folder: around(W.head.folder), number: around(W.head.number) });
</script>

{#if line}
  <div class="line">
    <b class="state" data-is="state" data-mark={above.state?.mark} role="status">{above.state?.words}</b>
    <span class="names">
      {#if above.model}<span class="name soft" data-is="model" title={W.head.model}>{above.model}</span>{/if}
      {#if top.askedModel && top.askedModel !== above.model}<span class="name soft" data-is="asked-model" title={W.head.askedHint}>{W.head.asked(top.askedModel)}</span>{/if}
    </span>
    <button data-control="quiet" data-do="details" aria-expanded={above.details} onclick={() => (above.details = !above.details)}>{W.head.details}</button>
    {#if above.canEnd}
      <button data-control="quiet" data-do="end" title={W.head.endHint} onclick={() => above.askToEnd()}>{W.head.end}</button>
    {/if}
    {#if above.canGoOn && !above.chooses}
      <button data-control="main" data-do="go-on" title={W.head.goOnHint} onclick={() => above.goOn()}>{W.head.goOn}</button>
    {/if}
    {#if above.canStart}
      <button data-control={above.canGoOn ? "quiet" : "main"} data-do="fresh" title={W.head.freshHint} onclick={() => above.start()}>{W.head.fresh}</button>
    {/if}
  </div>
{/if}

<div class="details" hidden={!above.details}>
  <p>
    <span data-is="process">{said.process.before}<b>{above.process}</b>{said.process.after}</span>
    {#if top.server.stage === "alive"}<span data-is="turn">{said.turn.before}<b>{turn}</b>{said.turn.after}</span>{/if}
  </p>
  {#if top.conversation}
    <p data-is="about">
      {W.head.about(top.conversation.version ?? null, top.conversation.model || null)}
    </p>
    <p data-is="mode">{#each pieces(2, W.head.mode) as one}{#if typeof one === "number"}<b>{one ? W.approves[top.who].name : (top.conversation.mode ?? W.head.modeNotSaid)}</b>{:else}{one}{/if}{/each}</p>
    {#if top.commands.length}<p data-is="commands">{said.commands.before}<b>{top.commands.length}</b>{said.commands.after}</p>{/if}
    <p>{said.folder.before}<code>{top.conversation.folder}</code>{said.folder.after}</p>
    <p>{said.number.before}<code>{top.conversation.id}</code>{said.number.after}</p>
  {/if}
  {#each lists as { is, words, all } (is)}
    <p data-is={is}>{words.before}<b>{sum(all)}</b>{words.after}</p>
    {#each Object.entries(all) as [name, times] (name)}<p class="soft"><code>{name}</code> × {times}</p>{/each}
  {/each}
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

  .names {
    display: flex;
    flex: 1;
    gap: 0 10px;
    min-width: 40px;
    overflow: hidden;
  }

  .name {
    max-width: 100%;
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

  .details span {
    margin-right: 14px;
  }
</style>
