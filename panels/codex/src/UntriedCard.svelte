<!-- The question before a conversation with a Codex that is newer than those that were tried. Its messages are
  known by then, and nothing of it runs before the answer. -->
<script lang="ts">
  import { around } from "desk-words";
  import { W as common } from "desk-talk/words";
  import { W } from "./words";

  /** `terminal` is there when the window can open the session in one. */
  let { found, answer, terminal }: { found: string; answer: () => void; terminal?: () => void } = $props();

  const said = $derived(around(W.untried.said));

  /** A click that was meant for what stood here a moment ago decides nothing. */
  const ARMED = 600;
  let armed = $state(false);
  $effect(() => {
    const timer = setTimeout(() => (armed = true), ARMED);
    return () => clearTimeout(timer);
  });
  const id = $props.id();
</script>

<div class="card" data-problem="untried" role="alertdialog" aria-labelledby="{id}-title" aria-describedby="{id}-what">
  <h3 id="{id}-title">{W.untried.title} <span class="waits">{common.waitsForYou}</span></h3>
  <p id="{id}-what">{said.before}<b>{found}</b>{said.after}</p>
  <div class="buttons">
    <button data-control="main" data-do="let-in" disabled={!armed} onclick={answer}>{W.untried.yes}</button>
    {#if terminal}<button data-control="quiet" data-do="in-terminal" disabled={!armed} onclick={terminal}>{W.untried.terminal}</button>{/if}
    <span class="soft">{W.untried.until}</span>
  </div>
</div>
