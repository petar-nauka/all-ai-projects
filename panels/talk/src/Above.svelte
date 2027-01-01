<!-- In a conversation that came from another computer, before its first message: whether the program gets
  the text that stands above. Off until the person ticks it, because it is read with that message and
  counts toward the limit. -->
<script lang="ts" generics="T extends Top, Own extends Kind">
  import type { Talk } from "./talk.svelte";
  import type { Kind, Top } from "./view";
  import { W } from "./words";

  /** `service`: the model of another maker that answers in the place of the program. */
  let { talk, who, service }: { talk: Talk<T, Own>; who: string; service?: string | null } = $props();
  const id = $props.id();
  const all = $derived(talk.offers);
  const command = $derived(talk.isCommand(talk.draft.text));
</script>

{#if all}
  <div class="above" data-is="above">
    <label><input type="checkbox" data-do="above" bind:checked={talk.gives} disabled={command} aria-describedby="{id}-why" /> {W.above.give(who)}</label>
    <p class="soft" id="{id}-why">
      {#if command}
        {W.above.command}
      {:else}
        {all.goes === all.of ? W.above.whole : all.goes === 1 ? W.above.last(all.of) : W.above.part(all.goes, all.of)}
        {#if service}{W.above.service(service)}{/if}
      {/if}
    </p>
  </div>
{/if}

<style>
  .above {
    min-width: 0;
    font-size: 0.93em;
  }

  p {
    margin: 2px 0 0;
  }
</style>
