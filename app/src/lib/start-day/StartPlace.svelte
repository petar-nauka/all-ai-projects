<!-- The view of the session that „Започни деня“ starts now, when he looks at something else. It has the size of the
  place in front, since a terminal tells its program how wide it is, and nobody sees it, hears it or gets to it. -->
<script lang="ts">
  import SessionView from "../SessionView.svelte";
  import { startDay } from "./startDay.svelte";

  const row = $derived(startDay.rows.find(({ session }) => session.id === startDay.now));
</script>

{#snippet nothing()}{/snippet}

{#if row && !startDay.isSeen(row)}
  <div inert aria-hidden="true" data-what="start-place">
    {#key row.session.id}<SessionView project={row.project} session={row.session} fold={nothing} />{/key}
  </div>
{/if}

<style>
  div {
    grid-row: 2;
    grid-column: -2 / -1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    visibility: hidden;
  }
</style>
