<!-- Changes of files, each whole, with what goes and what comes. -->
<script lang="ts">
  import type { Change } from "./view";
  import { visible } from "./visible";
  import { known, W } from "./words";

  let { changes, open = false }: { changes: Change[]; open?: boolean } = $props();
  const kind = (line: string) => (line.startsWith("+") ? "plus" : line.startsWith("-") ? "minus" : "");
</script>

{#each changes as change, n (n)}
  <details {open}>
    <summary>
      <b>{known(W.change, change.how) ?? change.how}</b> <code>{visible(change.path)}</code>
      {#if change.to}→ <code>{visible(change.to)}</code>{/if}
    </summary>
    <pre>{#each visible(change.diff).replace(/\n$/, "").split("\n") as line, n (n)}<span class={kind(line)}>{line}{"\n"}</span>{/each}</pre>
  </details>
{/each}

<style>
  pre {
    max-height: 240px;
    margin: 4px 0;
    padding: 6px 8px;
    overflow: auto;
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--page, light-dark(#f4f5f7, #17191d));
    font: 13px/1.45 "Cascadia Mono", Consolas, monospace;
  }

  code {
    font: 13px "Cascadia Mono", Consolas, monospace;
    overflow-wrap: anywhere;
  }

  .plus {
    color: var(--good, light-dark(#18703a, #6fd394));
  }

  .minus {
    color: var(--bad, light-dark(#b3261e, #ff9a90));
  }
</style>
