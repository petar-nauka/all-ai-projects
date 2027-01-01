<script lang="ts">
  import { MergeView } from "@codemirror/merge";
  import { EditorState } from "@codemirror/state";
  import type { Conflict, Doc, Docs } from "./docs.svelte";
  import { compared } from "./look";
  import { size } from "./paths";
  import { W, whole } from "./words";

  let { docs, doc, conflict }: { docs: Docs; doc: Doc; conflict: Conflict } = $props();

  let place = $state<HTMLElement>();
  const when = (ms: number | null) => (ms ? whole(new Date(ms)) : "");

  // Made again when the file on disk changed once more.
  $effect(() => {
    if (!place || conflict.why !== "changed") return;
    const side = (label: string) => [compared(label), EditorState.tabSize.of(4)];
    const view = new MergeView({
      a: { doc: conflict.disk.text, extensions: side(W.difference.textOnDisk) },
      b: { doc: doc.state.doc, extensions: side(W.difference.myText) },
      parent: place,
      collapseUnchanged: { margin: 3, minSize: 8 },
    });
    return () => view.destroy();
  });
</script>

<div class="conflict" role="region" aria-label={W.difference.title}>
  <div class="say" role="alert">
    {#if conflict.why === "changed"}
      <strong>{W.difference.changed}</strong>
      <span>{W.difference.changedDo}</span>
    {:else if conflict.why === "gone"}
      <strong>{W.difference.gone}</strong>
      <span>{W.difference.goneDo}</span>
    {:else}
      <strong>{W.difference.unreadable}</strong>
      <span>{W.difference.unreadableDo}</span>
    {/if}
  </div>
  <div class="ways">
    {#if conflict.why === "changed"}
      <button data-control="quiet" data-way="mine" disabled={doc.saving} onclick={() => docs.writeMine(doc)}>{W.difference.saveMine}</button>
    {:else if conflict.why === "gone"}
      <button data-control="quiet" data-way="again" disabled={doc.saving} onclick={() => docs.makeAgain(doc)}>{W.difference.makeAgain}</button>
    {/if}
    <button data-control="quiet" data-way="copy" disabled={doc.saving} onclick={() => docs.saveCopy(doc)}>{W.difference.saveCopy}</button>
    {#if conflict.why === "changed"}
      <button data-control="quiet" data-way="disk" disabled={doc.saving} onclick={() => docs.takeDisk(doc)}>{W.difference.takeDisk}</button>
    {/if}
    <button data-control="quiet" data-way="later" disabled={doc.saving} onclick={() => docs.notNow(doc)}>{W.difference.back}</button>
  </div>
  {#if conflict.why === "changed"}
    <div class="heads">
      <span><b>{W.difference.onDisk}</b> {when(conflict.disk.version.modified)}, {size(conflict.disk.version.size)}</span>
      <span><b>{W.difference.myText}</b> {W.difference.notSaved}</span>
    </div>
    <div class="both" bind:this={place}></div>
  {/if}
</div>

<style>
  /* In a low window it scrolls: the buttons and a part of the texts keep their height. */
  .conflict {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: auto;
  }
  .conflict > :not(.both) {
    flex: none;
  }
  .say {
    display: grid;
    gap: 2px;
    padding: 12px 14px 4px;
  }
  .say span {
    color: var(--soft);
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    padding: 8px 14px 12px;
  }
  [data-way="later"] {
    --control-ink: var(--soft);
    --control-edge: transparent;
  }
  .heads {
    display: grid;
    grid-template-columns: 1fr 1fr;
    padding: 6px 14px;
    border-block: 1px solid var(--line);
    font-size: 13px;
    color: var(--soft);
  }
  b {
    color: var(--text);
  }
  .both {
    flex: 1 0 0;
    min-height: 100px;
    overflow: auto;
  }
</style>
