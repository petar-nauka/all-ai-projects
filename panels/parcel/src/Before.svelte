<!-- The way to what was replaced some earlier time: the page that told of it is long closed. -->
<script lang="ts">
  import { show } from "./bridge";
  import { asTrouble, W } from "./words";

  let { there }: { there: boolean } = $props();
  let problem = $state("");
</script>

{#if there}
  <p data-before>
    <span>{W.before}</span>
    <button type="button" data-control="quiet" data-do="show-before" onclick={() => show("before").catch((why) => (problem = asTrouble(why).words))}>{W.show}</button>
  </p>
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
{/if}

<style>
  p {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 8px;
    margin: 0 0 8px;
    overflow-wrap: anywhere;
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
