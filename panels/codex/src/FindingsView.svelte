<!-- What a review ended with: the words of Codex about the whole, and each finding with its place
  in the files. A press on a place goes to the window, and only for a file of the project. -->
<script lang="ts">
  import type { Finding, Findings } from "./bridge";
  import Formatted from "desk-talk/Formatted.svelte";
  import type { OpenFile } from "./open";
  import { visible } from "desk-talk/visible";
  import { foundOf, graveOf, linesOf, W } from "./words";

  let { entry, link, openFile }: { entry: Findings; link: (address: string) => void; openFile?: OpenFile } = $props();

  const count = $derived(entry.parts.filter((part) => part.kind === "finding").length);


  function open({ place, from, to }: Finding) {
    if (place.is === "inside") openFile?.({ path: place.path, whole: place.whole, line: from, last: to });
  }
</script>

{#snippet file(one: Finding)}
  {#if one.place.is === "inside" && openFile}
    <button data-control="quiet" data-do="open-finding" title={W.found.open(one.place.whole, one.from)} onclick={() => open(one)}><span><code>{one.place.path}</code>, {linesOf(one)}</span></button>
  {:else}
    <span data-is="place"><code>{visible(one.place.path)}</code>, {linesOf(one)}</span>
    {#if one.place.is === "outside"}<span class="warn" data-is="outside">{W.found.outside}</span>{/if}
    {#if one.place.is === "missing"}<span class="soft" data-is="missing">{W.found.missing}</span>{/if}
  {/if}
{/snippet}

<section class="findings" data-form={entry.form} aria-label={W.reviewTitle}>
  <h3 class={{ warn: entry.form === "unread" }}>{entry.form === "list" ? foundOf(count, entry.parts.length > count) : W.found[entry.form]}</h3>
  {#if entry.words}<Formatted text={entry.words} {link} />{/if}
  {#if entry.parts.length}
    <ol>
      {#each entry.parts as part, at (at)}
        {#if part.kind === "finding"}
          <li data-finding={at} data-grave={part.grave}>
            <p class="head"><span class="grave">{graveOf(part.grave)}</span> <b>{visible(part.title)}</b></p>
            <p class="place">{@render file(part)}</p>
            {#if part.body}<Formatted text={part.body} {link} />{/if}
          </li>
        {:else}
          <li data-is="other-form">
            <p class="soft">{W.found.otherForm}</p>
            <Formatted text={part.text} {link} />
          </li>
        {/if}
      {/each}
    </ol>
  {/if}
</section>

<style>
  /* A row of the record as an answer is, where the look draws one: `Answer.svelte` of desk-talk. */
  .findings {
    position: relative;
    min-width: 0;
    padding: var(--f-talk-row-pad, 0);
    border-bottom: var(--f-talk-row-line, 0 none);
  }

  .findings::after {
    content: "Codex" / "";
    display: var(--f-talk-name, none);
    position: absolute;
    inset: var(--f-talk-name-at, 0 auto auto 0);
    color: var(--soft, light-dark(#59626e, #a3acb8));
    font: var(--f-talk-name-letters, inherit);
    letter-spacing: var(--f-talk-name-space, normal);
    text-transform: var(--f-talk-name-case, none);
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 8px 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    min-width: 0;
    padding: 8px 12px;
    border: 1px solid var(--line, light-dark(#d9dde3, #343a43));
    border-radius: var(--f-talk-small-corner, 8px);
    /* Two hundred of them are drawn only where they are seen. */
    content-visibility: auto;
    contain-intrinsic-size: auto 130px;
  }

  p {
    margin: 0 0 4px;
    overflow-wrap: anywhere;
  }

  .grave {
    padding: 0 8px;
    border: 1px solid var(--line, light-dark(#d9dde3, #343a43));
    border-radius: var(--f-talk-small-corner, 9px);
    color: var(--soft, light-dark(#59626e, #a3acb8));
    font-size: 0.87em;
  }

  [data-grave="0"] .grave,
  [data-grave="1"] .grave {
    border-color: var(--bad, light-dark(#b3261e, #ff9a90));
    color: var(--bad, light-dark(#b3261e, #ff9a90));
  }

  /* It leads to a file, as a link does. A long path is read whole, on more lines. */
  .place button {
    --control-ink: var(--accent, light-dark(#0b6b55, #83dcbd));
    max-width: calc(100% + 8px);
    margin-left: -8px;
    text-align: left;
    white-space: normal;
  }

  .place .warn,
  .place .soft {
    margin-left: 6px;
    font-size: 0.87em;
  }
</style>
