<!-- The question before a file opens in another program while its text here is not saved. Nothing is
  saved without the reader. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import type { Doc, Docs } from "./docs.svelte";
  import { notSaved, unsavedElsewhere } from "./outside";
  import { W } from "./words";

  /** `open` is called once, after `close`. */
  let { docs, doc, open, close }: { docs: Docs; doc: Doc; open: (path: string) => void; close: () => void } = $props();

  let saving = $state(false);
  let problem = $state<string | null>(null);
  let here = true;
  onDestroy(() => (here = false));

  function go() {
    const { path } = doc;
    close();
    open(path);
  }

  async function save() {
    if (saving) return;
    saving = true;
    problem = null;
    const done = await docs.save(doc);
    if (!here) return; // closed meanwhile: then nothing opens
    saving = false;
    if (done) go();
    else problem = notSaved(doc.problem);
  }

  /** The keys of the editor and of the tree wait behind the question. */
  const keys = (e: KeyboardEvent) => e.stopPropagation();
</script>

<svelte:window onkeydowncapture={keys} />

<dialog {@attach (card) => card.showModal()} data-outside={doc.path} aria-label={W.outside.title} oncancel={close}>
  <p>{unsavedElsewhere(doc.name)}</p>
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  <div>
    <button data-control="main" data-open="save" disabled={saving} onclick={save}>{saving ? W.outside.saving : W.outside.save}</button>
    <button data-control="quiet" data-open="as-is" disabled={saving} onclick={go}>{W.outside.asIs}</button>
    <button data-control="quiet" data-open="no" onclick={close}>{W.outside.cancel}</button>
  </div>
</dialog>

<style>
  dialog {
    max-width: 480px;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 10px;
    color: var(--text);
    background: var(--float, var(--card));
    box-shadow: 0 4px 16px var(--shadow, transparent);
  }
  dialog::backdrop {
    background: var(--shadow, #0003);
  }
  p {
    margin: 0 0 12px;
    overflow-wrap: anywhere;
  }
  .bad {
    color: var(--bad);
  }
  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
  }
</style>
