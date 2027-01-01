<!-- The work of a turn in one line: how long it took and how many steps it had. A press shows the
  steps, each in its own place in the order, and another one hides them. -->
<script lang="ts">
  import type { Work } from "./turns";
  import { spanOf, stepsOf, W } from "./words";

  let { work, open, turn }: { work: Work; open: boolean; turn: (e: MouseEvent) => void } = $props();
</script>

<button class="work" data-control="quiet" data-do="work" aria-expanded={open} title={open ? W.work.hide : W.work.show} onclick={turn}>
  <span class="way" aria-hidden="true">{open ? "▾" : "▸"}</span>
  <span>{work.ms === null ? W.work.line(stepsOf(work.steps)) : W.work.timed(spanOf(work.ms), stepsOf(work.steps))}</span>
</button>

<style>
  .work {
    --control-ink: var(--s);
    align-self: flex-start;
    flex-shrink: 0;
    max-width: 100%;
    margin: var(--f-talk-did-above, 0px) 0 0 calc(var(--f-talk-column, 0px) - 6px);
  }

  .way {
    display: inline-block;
    width: 1em;
  }
</style>
