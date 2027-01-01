<!-- What the conversation has cost so far, under the line for writing. It stops nothing. -->
<script lang="ts">
  import type { Top } from "./bridge";
  import { costLine, W } from "./words";

  let { top }: { top: Top } = $props();
  const open = $derived(top.conversation);
</script>

{#if open}
  <p class="cost soft" data-is="cost" data-cost={open.spent.cost} data-unknown={open.spent.unknown} title={W.cost.whence}>{costLine(open.spent, top.paid.priced, open.partly).join(" · ")}</p>
{/if}

<style>
  .cost {
    margin: 0;
    font-size: 0.87em;
  }

  /* The place is for a request. */
  :global(.write.brief) .cost {
    display: none;
  }
</style>
