<!-- In „Общ преглед“ on the first opening of a day, until he takes it away: the way to „Започни деня“, and how far
  the starting has come. -->
<script lang="ts">
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { M } from "../messages/words";
  import { room } from "../room.svelte";
  import { startDay } from "./startDay.svelte";
  import { B } from "./words";

  const words = $derived(
    startDay.going
      ? B.lineGoing(B.going(startDay.at, startDay.asked.length))
      : startDay.asked.length
      ? B.lineGoing(B.done(startDay.started, startDay.asked.length))
      : startDay.able.length
      ? B.line(startDay.able.length)
      : "",
  );
</script>

{#if startDay.line && words}
  <div data-what="start-line">
    <p role="status">{words}</p>
    <button data-control="quiet" data-do="start-look" onclick={() => room.toStartDay()}>{startDay.asked.length ? B.see : B.look}</button>
    <button data-control="sign" data-do="start-off" aria-label={M.close} title={M.close} onclick={() => (startDay.line = false)}><Sign name="close" /></button>
  </div>
{/if}

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space);
  }
  p {
    margin: 0;
  }
</style>
