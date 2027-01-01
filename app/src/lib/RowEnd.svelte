<!-- The end of a row of tabs that do not all fit: which way there are more, how many, and how
  many of those wait for the user. -->
<script lang="ts">
  import Sign from "../../../theme/signs/Sign.svelte";
  import { W } from "./words";

  interface Props {
    side: "left" | "right";
    hidden: number;
    waits: number;
    press: () => void;
  }
  let { side, hidden, waits, press }: Props = $props();

  const title = $derived(hidden ? W.rowEnd.more(side, hidden, waits) : W.rowEnd.none(side));
</script>

<button class={["end", side, { waits }]} data-end={side} disabled={!hidden} {title} aria-label={title} onclick={press}>
  {#if side === "left"}<Sign name="left" size={12} />{/if}
  {#if hidden}
    <span data-what="count">{hidden}</span>
    {#if waits}<b data-what="waits">?{waits}</b>{/if}
  {/if}
  {#if side === "right"}<Sign name="right" size={12} />{/if}
</button>

<style>
  .end {
    flex: none;
    width: 58px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 0;
    border: 0;
    white-space: nowrap;
    background: none;
    font-size: 13px;
    color: var(--soft);
    cursor: pointer;
  }
  .end:focus-visible {
    outline-offset: -2px;
  }
  .left {
    border-right: var(--f-bar-line-of-parts);
  }
  .right {
    border-left: var(--f-bar-line-of-parts);
  }
  .end:hover:not(:disabled) {
    background: var(--hover);
    color: var(--text);
  }
  .end:disabled {
    opacity: 0.4;
    cursor: default;
  }
  b {
    color: var(--wait);
  }
  .waits {
    box-shadow: inset 0 -3px var(--wait);
  }
</style>
