<!-- A panel that comes to the page and leaves it when the test says so, each time with a copy of its own
of the conversation, as the panel of a program makes it. -->
<script lang="ts">
  import Panel from "../../src/Panel.svelte";
  import { Talk } from "../../src/talk.svelte";
  import { page, place } from "./kept.svelte";
</script>

{#if page.shown}
  {const talk = $derived(new Talk(page.room, place))}
  <Panel {talk} who="Папагалът" program="parrot" waits />
{/if}
