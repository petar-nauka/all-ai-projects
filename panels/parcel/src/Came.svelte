<!-- What a bringing changed in a project that was here, name by name: by it he finds what he wants
  back, and what he does not want after all. -->
<script lang="ts">
  import type { Did } from "./choices";
  import { didWords, number, W, whatWords } from "./words";

  let { did }: { did: Did[] } = $props();
  const FEW = 12;
  const all = $derived(did.reduce((sum, { own }) => sum + own.length, 0));
</script>

{#if all}
  <details data-came open={all <= FEW}>
    <summary>{W.changed} ({number(all)})</summary>
    <div class="lists">
      {#each did as { key, own } (key)}
        <section data-did={key}>
          <h3>{didWords(key, own.length)}</h3>
          <ul>
            {#each own as line, at (at)}<li>{line.name}{#if whatWords(line)}<span>{` · ${whatWords(line)}`}</span>{/if}</li>{/each}
          </ul>
        </section>
      {/each}
    </div>
    {#if did.some(({ key }) => key === "fresh" || key === "both")}<p>{W.unwanted}</p>{/if}
  </details>
{/if}

<style>
  details {
    margin: 0 0 8px;
  }

  summary {
    width: fit-content;
    cursor: pointer;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  .lists {
    max-height: 220px;
    margin-top: 4px;
    overflow: auto;
    overflow-wrap: anywhere;
  }

  h3 {
    margin: 6px 0 0;
    font-size: 1em;
    font-weight: 600;
  }

  ul {
    margin: 0;
    padding-left: 18px;
  }

  p {
    margin: 6px 0 0;
  }

  p,
  span {
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.93em;
  }
</style>
