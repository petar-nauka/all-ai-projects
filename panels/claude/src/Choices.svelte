<!-- The model and the effort, and a picture for the message, beside the line for writing. -->
<script lang="ts">
  import { effortOf } from "desk-talk/words";
  import type { Menu } from "desk-talk/Write.svelte";
  import type { ClaudeTalk } from "./talk.svelte";
  import { W } from "./words";

  let { menu, talk }: { menu: Menu; talk: ClaudeTalk } = $props();

  const top = $derived(talk.top);
  /** In a conversation the choice is a message, and there is one turn at a time. */
  const can = $derived(!!top && !top.asksTrust && !talk.handed && !top.turn && top.server.stage !== "starting" && (!talk.alive || talk.ready));
  const title = $derived(top?.turn ? W.menu.afterTurn : talk.alive ? W.menu.asMessage : W.menu.fromNext);
</script>

{#if top && !talk.handed}
  {#if !top.service}
    <button data-control="quiet" data-do="model" disabled={!can} aria-haspopup="true" aria-expanded={menu.is === "model"} title="{W.menu.model}. {title}." onclick={() => menu.open("model")}><span class="cut">{W.menu.modelButton(talk.model ?? W.menu.usual)} ▾</span></button>
    <button data-control="quiet" data-do="effort" disabled={!can} aria-haspopup="true" aria-expanded={menu.is === "effort"} title="{W.menu.effortHint}. {title}." onclick={() => menu.open("effort")}><span class="cut">{W.menu.effortButton(top.choice.effort ? effortOf(top.choice.effort) : W.menu.usual)} ▾</span></button>
  {/if}
  <button data-control="quiet" data-do="picture" title={W.menu.pictureHint} onclick={() => menu.pick()}>{W.menu.picture}</button>
{/if}

<style>
  .cut {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
