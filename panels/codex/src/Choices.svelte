<!-- What the next turn is told, beside the line for writing: the model, how long it thinks and the
  other choices. Each opens a menu. -->
<script lang="ts">
  import Sign, { type Signs } from "desk-talk/Sign.svelte";
  import { effortOf } from "desk-talk/words";
  import type { Menu } from "desk-talk/Write.svelte";
  import type { CodexTalk } from "./talk.svelte";
  import { W } from "./words";

  let { menu, talk, sign }: { menu: Menu; talk: CodexTalk; sign?: Signs } = $props();

  const top = $derived(talk.top);
  const next = $derived(talk.next);
  const later = $derived(!!next && next.model !== top?.conversation?.model);
  const efforts = $derived(talk.offer?.efforts);
  /** A model that Codex describes without any step of thinking has no such choice. */
  const thinks = $derived(efforts ? efforts.length > 0 : !!next?.effort);

  function open(what: "model" | "effort" | "more") {
    if (menu.is !== what) talk.askFor(what);
    menu.open(what);
  }
</script>

{#if next && !top?.rests}
  <button data-control="quiet" data-do="model" aria-haspopup="true" aria-expanded={menu.is === "model"} title={later ? W.modelLater : W.model} onclick={() => open("model")}><span class="cut">{next.model} ▾</span></button>
  {#if thinks}
    <button data-control="quiet" data-do="effort" aria-haspopup="true" aria-expanded={menu.is === "effort"} title={W.thinksFor} onclick={() => open("effort")}><span class="cut">{next.effort ? W.thinking(effortOf(next.effort)) : W.chooseThinking}</span></button>
  {/if}
  <button data-control={sign ? "sign" : "quiet"} data-do="more" aria-label={W.more} title={W.moreHas} aria-haspopup="true" aria-expanded={menu.is === "more" || menu.is === "skills" || menu.is === "compact" || menu.is === "review"} onclick={() => open("more")}><Sign name="menu" {sign} words={W.moreOpens} /></button>
{/if}

<style>
  .cut {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
