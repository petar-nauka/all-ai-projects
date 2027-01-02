<!-- In a session with another model inside Claude Code: with which version it was tried that the model does not
  read `.env`, when the one here is newer. It stops nothing. -->
<script lang="ts">
  import type { Look } from "./desk";
  import { Q } from "./sessionWords";

  let { asks }: { asks: () => Promise<Look> } = $props();
  let newer = $state.raw<{ version: string; tried: string } | null>(null);

  $effect(() => {
    let last = true;
    // Without an answer nothing is said: the start of the session says by itself what is wrong.
    asks().then(({ version, tried }) => last && (newer = version && tried ? { version, tried } : null), () => {});
    return () => (last = false);
  });
</script>

{#if newer}<p data-what="env-tried">{Q.page.envTried(newer.tried, newer.version)}</p>{/if}

<style>
  p {
    margin: 0;
    padding: 4px 12px;
    font-size: 13px;
    color: var(--soft);
  }
</style>
