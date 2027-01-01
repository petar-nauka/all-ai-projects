<!-- What a request of OpenCode has beside the common card: who asks, where it leads, and what a "no"
  does. The common card says that the program goes on after a "no", which is not so here. -->
<script lang="ts">
  import type { Waiting } from "desk-talk/talk";
  import { visible } from "desk-talk/visible";
  import type { Top } from "./bridge";
  import { W } from "./words";

  let { one, top }: { one: Waiting; top: Top } = $props();
  const about = $derived(top.about[one.number]);

  /** The words of the common button for a "no" stand in its title. */
  function says(here: HTMLElement) {
    const deny = here.parentElement?.querySelector<HTMLElement>("[data-do=decline]");
    if (deny) deny.title = about?.inScript ? W.asks.denyStep : W.asks.denyTurn;
  }
</script>

<div class="about" data-is="about-request" {@attach says}>
  {#if about?.helper}<p>{W.asks.helper(visible(about.helper))}</p>{/if}
  {#if about?.outside}<p class="warn" data-is="outside">{W.asks.outside}</p>{/if}
  {#if about?.background}<p class="warn" data-is="background">{W.asks.background}</p>{/if}
  <p class="soft">{about?.inScript ? W.asks.inScript : W.asks.endsTurn}</p>
</div>

<style>
  /* Over the buttons, in the part that stays in sight. */
  .about {
    flex: 1 0 100%;
    order: -1;
  }

  p {
    margin: 0 0 2px;
  }
</style>
