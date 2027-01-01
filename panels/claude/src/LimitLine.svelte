<!-- What Claude Code told last of the limit of the subscription, under the line for writing. -->
<script lang="ts">
  import type { Top } from "./bridge";
  import { limitLine, W } from "./words";

  let { top }: { top: Top } = $props();

  /** A limit that has begun anew goes from the line by itself. */
  let now = $state(Date.now());
  $effect(() => {
    void top.limits;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 30_000);
    return () => clearInterval(timer);
  });
  const line = $derived(limitLine(top.limits, now));
</script>

{#if line}<p class={["limit", line.mark ? "warn" : "soft"]} data-is="limit" data-mark={line.mark} role="status" title={W.limit.whence}>{line.text}</p>{/if}

<style>
  .limit {
    margin: 0;
    font-size: 0.87em;
  }

  /* The place is for a request. */
  :global(.write.brief) .limit {
    display: none;
  }
</style>
