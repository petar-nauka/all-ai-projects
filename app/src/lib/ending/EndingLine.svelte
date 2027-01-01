<!-- In „Общ преглед“, after the message has gone: how many have a record, counted as on the page. -->
<script lang="ts">
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { M } from "../messages/words";
  import { room } from "../room.svelte";
  import { ending } from "./ending.svelte";
  import { E } from "./words";
</script>

{#if ending.sending.sent.length && !ending.lineOff}
  <div data-what="ending-line">
    <p role="status">{E.line(E.count(ending.found, ending.rows.length))}</p>
    <button data-control="quiet" data-do="ending-look" onclick={() => room.toEnding()}>{M.several.look}</button>
    <button data-control="sign" data-do="ending-off" aria-label={M.close} title={M.close} onclick={() => (ending.lineOff = true)}><Sign name="close" /></button>
  </div>
{/if}

<style>
  div {
    display: flex;
    align-items: center;
    gap: var(--control-space);
  }
  p {
    margin: 0;
  }
</style>
