<!-- The mark of a session: its sign, the words of the library and since when. With `more`,
  when more than one source speaks, it opens and shows what each says; the first one outranks
  the others. -->
<script lang="ts">
  import { begin, colourOf, picture, signOf, sinceWhen } from "./picture.svelte";
  import { W } from "./words";

  let { session, more = false }: { session: number; more?: boolean } = $props();
  begin();
  const mark = $derived(picture.marks.get(session));
</script>

{#snippet words()}
  {#if mark}
    <span class="mark" data-mark={session} data-class={mark.class} data-look={mark.look} data-kept={mark.kept}>
      <i style:color={mark.kept ? undefined : colourOf(mark.look)}>{signOf(mark.look)}</i>
      <span>{mark.words}</span>
      {#if mark.since !== null}<time datetime={new Date(mark.since).toISOString()}>{sinceWhen(mark.since)}</time>{/if}
    </span>
  {/if}
{/snippet}

{#if more && mark && mark.behind.length > 1}
  <details>
    <summary title={W.sources}>{@render words()}</summary>
    <ol data-behind={session}>
      {#each mark.behind as one, at (at)}<li>{one}</li>{/each}
    </ol>
  </details>
{:else}
  {@render words()}
{/if}

<style>
  .mark {
    display: inline-flex;
    align-items: baseline;
    gap: 5px;
    min-width: 0;
  }

  .mark span {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  i {
    flex: none;
    width: 1em;
    text-align: center;
    font-style: normal;
    font-weight: 600;
  }

  time {
    flex: none;
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-size: 0.9em;
  }

  summary {
    cursor: pointer;
  }

  ol {
    margin: 2px 0 4px;
    padding-left: 3em;
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }
</style>
