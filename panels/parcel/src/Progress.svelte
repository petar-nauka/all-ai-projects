<!-- How far a work is. Without a known end the bar only says that it goes on. -->
<script lang="ts">
  import { farWords, W } from "./words";
  import type { Work } from "./work.svelte";

  let { work, words }: { work: Work; words: string } = $props();
  const part = $derived(work.far.all ? Math.min(1, work.far.done / work.far.all) : undefined);
</script>

<div class="far" data-far={farWords(work.far)}>
  <p><span role="status">{work.stops ? W.stopping : words}</span> <span class="part">{farWords(work.far)}</span></p>
  <div
    class={{ bar: true, open: part === undefined }}
    role="progressbar"
    aria-label={words}
    aria-valuemin="0"
    aria-valuemax="100"
    aria-valuenow={part === undefined ? undefined : Math.floor(part * 100)}
  >
    <div style:width={part === undefined ? undefined : `${part * 100}%`}></div>
  </div>
</div>

<style>
  .far {
    margin: 12px 0 4px;
  }

  p {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin: 0 0 6px;
  }

  .part {
    font-variant-numeric: tabular-nums;
  }

  .bar {
    height: var(--f-parcel-bar, 6px);
    border-radius: var(--f-parcel-bar-corner, 3px);
    background: var(--button-quiet, light-dark(#e5e5e5, #313131));
    box-shadow: inset 0 0 0 1px var(--field-line, light-dark(#cecece, #3c3c3c));
    overflow: hidden;
  }

  .bar div {
    height: 100%;
    background: var(--button, light-dark(#005fb8, #0078d4));
  }

  .open div {
    width: 30%;
    animation: goes 1.4s ease-in-out infinite alternate;
  }

  @keyframes goes {
    from {
      translate: 0;
    }
    to {
      translate: 233%;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .bar div {
      animation: none;
    }
  }
</style>
