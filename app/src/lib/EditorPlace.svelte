<script lang="ts">
  import { Editor, type Recipient } from "../../../panels/files/src";
  import type { Opened } from "./files.svelte";
  import { W } from "./words";

  interface Given {
    opened: Opened;
    recipients: Recipient[];
    send: (to: Recipient, text: string, from: unknown, waits: () => boolean) => Promise<void>;
  }
  let { opened, recipients, send }: Given = $props();

  const { lost } = $derived(opened);
  const close = () => lost.forEach((doc) => opened.files.docs.close(doc));
</script>

{#if lost.length}
  <div class="note" data-what="lost" role="status">
    {lost.length === 1 ? W.lost.one : W.lost.many}
    <ul>
      {#each lost as doc (doc)}<li><b>{doc.path}</b>: {doc.problem}</li>{/each}
    </ul>
    <button data-control="quiet" data-do="close-lost" onclick={close}>{lost.length === 1 ? W.lost.closeOne : W.lost.closeMany}</button>
  </div>
{/if}
<div class="editor"><Editor files={opened.files} {recipients} {send} /></div>

<style>
  .editor {
    flex: 1;
    min-height: 0;
  }
  /* This place is narrow. In one row what became of an excerpt would stand in five lines. */
  .editor :global(footer) {
    flex-wrap: wrap;
    row-gap: 0;
  }
  .note {
    margin: 10px 12px;
    padding: 8px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    font-size: 14px;
  }
  ul {
    margin: 4px 0 6px;
    padding-inline-start: 20px;
    max-height: 90px;
    overflow: auto;
    overflow-wrap: anywhere;
  }
</style>
