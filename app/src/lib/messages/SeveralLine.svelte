<!-- In „Общ преглед“: how far the last message to several sessions has come, until he takes the line away. -->
<script lang="ts">
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { several } from "./several.svelte";
  import { M } from "./words";

  const S = M.several;
</script>

{#if several.sent.length}
  <div data-what="several-line">
    <p role="status">{S.line(several.sent.length)} {S.done(several.count("done"), several.sent.length, several.count("asks"))}</p>
    <button data-control="quiet" data-do="several-look" onclick={() => (several.open = true)}>{S.look}</button>
    <button data-control="sign" data-do="several-off" aria-label={M.close} title={M.close} onclick={() => several.anew()}><Sign name="close" /></button>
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
