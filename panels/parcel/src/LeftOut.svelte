<!-- What is not in the file, by the reason. -->
<script lang="ts">
  import type { LeftOut } from "./bridge";
  import { leftOutGroups, leftOutWords, W } from "./words";

  let { all, open = false }: { all: LeftOut[]; open?: boolean } = $props();
  const SHOWN = 8;
  let whole = $state<string[]>([]);
  const cut = (why: string, paths: string[]) => (whole.includes(why) ? paths : paths.slice(0, SHOWN));
</script>

{#if all.length}
  <details {open} data-left-out={all.length}>
    <summary>{leftOutWords(all.length)}</summary>
    {#each leftOutGroups(all) as { why, words, paths } (why)}
      <section data-why={why}>
        <h4>{words}</h4>
        <ul>
          {#each cut(why, paths) as path (path)}<li>{path}</li>{/each}
        </ul>
        {#if cut(why, paths).length < paths.length}
          <button type="button" data-control="quiet" data-do="more" onclick={() => (whole = [...whole, why])}>{W.more} ({paths.length - SHOWN})</button>
        {/if}
      </section>
    {/each}
  </details>
{/if}

<style>
  details {
    margin-top: 12px;
  }

  summary {
    min-height: 24px;
    cursor: pointer;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  h4 {
    margin: 8px 0 2px;
    font-size: 1em;
    font-weight: 600;
  }

  ul {
    margin: 0;
    padding-left: 18px;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    overflow-wrap: anywhere;
  }
</style>
