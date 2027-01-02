<!-- The parts of a page that has more than one. The one that is seen stays pressed. -->
<script lang="ts">
  import type { PageName } from "./pageNames";
  import { room } from "./room.svelte";

  /** `id` only where something else opens the part by it. */
  let { label, parts }: { label: string; parts: { page: PageName; words: string; id?: string }[] } = $props();
</script>

<div role="group" aria-label={label}>
  {#each parts as { page, words, id } (page)}
    <button data-control="quiet" {id} data-part-of={page} aria-pressed={room.page === page} onclick={() => room.toPart(page)}>{words}</button>
  {/each}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
