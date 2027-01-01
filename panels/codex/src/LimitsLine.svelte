<!-- How much of the limits of the account is used, under the line for writing. -->
<script lang="ts">
  import type { Menu } from "desk-talk/Write.svelte";
  import type { Top } from "./bridge";
  import { limitsLine, W } from "./words";

  let { menu, top }: { menu: Menu; top: Top } = $props();

  /** Two fifths of a panel of 350 pixels. */
  const LOW = 140;
  /** The first reading begins with the conversation; its place is kept, so that nothing moves. */
  const reads = $derived(top.server.stage === "alive" && !!top.state && !top.problem && (!top.hold || top.hold === "reviewer"));
  const limits = $derived(top.limits ? limitsLine(top.limits) : reads ? { text: W.limits.reading, mark: "" } : null);
</script>

<!-- In a low panel the place is for the conversation: then only what asks for attention. -->
{#if limits && (limits.mark || menu.most > LOW)}
  <p class={["limits", limits.mark ? "warn" : "soft"]} data-is="limits" data-mark={limits.mark} title={limits.text}>{limits.text}</p>
{/if}

<style>
  .limits {
    margin: 0 0 4px;
    font-size: 0.87em;
  }

  /* One line while there is enough; what asks for attention is read whole. */
  .limits[data-mark=""] {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The place is for a request. */
  :global(.write.brief) .limits {
    display: none;
  }
</style>
