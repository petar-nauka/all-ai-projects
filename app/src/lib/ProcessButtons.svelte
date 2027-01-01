<!-- What can be done with the program of a terminal, as it stands now, in the one line above it. -->
<script lang="ts">
  import type { Terminal } from "./terminals";
  import { W } from "./words";

  /** `works` says whether there may be something to interrupt; `fresh` asks for a new conversation,
   * where the program may have no earlier one to go back to. `paid` stands in place of the usual
   * start: one that is paid says so on the button, and its press is told before the program starts.
   * `first` stands in place of it too, for one that is not paid and that the page hears first.
   * `shut`: nothing here can start it, and the page says why. */
  let {
    terminal,
    works,
    fresh,
    paid,
    first,
    shut = false,
  }: { terminal: Terminal; works: boolean; fresh?: () => void; paid?: { words: string; disabled: boolean; start: () => void }; first?: { disabled: boolean; start: () => void }; shut?: boolean } = $props();

  const left = $derived(W.process.left(terminal.left));
</script>

{#if terminal.problem}<span class="bad" role="alert" title={terminal.problem}>{terminal.problem}</span>{/if}
{#if terminal.left > 0}<span class="left" data-what="left" title={W.process.leftHint(left)}>{left}</span>{/if}
{#if terminal.running && works}
  <button data-control="quiet" data-do="interrupt" title={W.process.interruptHint} onclick={() => terminal.interrupt()}>{W.process.interrupt}</button>
{/if}
{#if terminal.canEnd}
  <button data-control="quiet" data-do="end" title={W.process.endHint} onclick={() => terminal.askToEnd()}>{W.process.end}</button>
{/if}
{#if fresh && !shut && terminal.startFailed && terminal.stage === "ended"}
  <button data-control="quiet" data-do="fresh-ask" title={W.process.freshHint} onclick={fresh}>{W.process.fresh}</button>
{/if}
{#if shut}
  <!-- Why is said below, with the way to where it is changed. -->
{:else if terminal.canStart && paid}
  <button data-control="main" data-do="start" disabled={paid.disabled} onclick={paid.start}>{paid.words}</button>
{:else if terminal.canStart}
  <button data-control="main" data-do="start" disabled={first?.disabled} onclick={first?.start ?? (() => terminal.start())}>{W.process.again}</button>
{/if}

<style>
  span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .left {
    color: var(--wait);
  }
  .bad {
    color: var(--bad);
  }
</style>
