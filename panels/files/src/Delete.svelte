<!-- The question before something goes to the Recycle Bin. The keyboard stands on the refusal. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { explain, whatGoes, type Kind } from "./bridge";
  import { question, unsavedWords, why, type Going, type Stopped } from "./going";
  import type { ProjectFiles } from "./index";
  import { nameOf, within } from "./paths";
  import { W } from "./words";

  let { files, path, kind, close }: { files: ProjectFiles; path: string; kind: Kind; close: () => void } = $props();

  let goes = $state.raw<Going | null>(null);
  /** The folder is no longer what the question said, so it is asked again. */
  let anew = $state(false);
  let going = $state(false);
  let problem = $state<string | null>(null);
  let dialog: HTMLDialogElement;
  let no: HTMLButtonElement;
  const name = $derived(nameOf(path));
  const unsaved = $derived(files.docs.unsaved.filter((d) => within(d.path, path)).map((d) => d.name));

  onMount(() => {
    dialog.showModal();
    no.focus();
    whatGoes(files.root, path).then(
      (all) => (goes = all),
      (e) => (problem = why(e, name, kind, explain)),
    );
  });

  async function press() {
    if (!goes || going) return;
    going = true;
    try {
      await files.toBin(path, goes);
      return close();
    } catch (e) {
      const { code, goes: now } = e as Stopped;
      if (code === "changed" && now) [goes, anew] = [now, true];
      else problem = why(e, name, kind, explain);
    } finally {
      going = false;
    }
    await tick();
    no?.focus();
  }

  // On the window and first of all: while the buttons are off, no key reaches the question itself.
  function keys(e: KeyboardEvent) {
    // The keys of the editor and of the tree wait behind the question.
    e.stopPropagation();
    if (going && e.key === "Escape") e.preventDefault();
  }
</script>

<svelte:window onkeydowncapture={keys} />

<dialog
  bind:this={dialog}
  data-delete={path}
  aria-label={W.delete.title}
  aria-busy={going}
  oncancel={(e) => {
    e.preventDefault();
    if (!going) close();
  }}
>
  {#if problem}
    <p class="bad" role="alert">{problem}</p>
  {:else if !goes}
    <p>{W.delete.counting(name)}</p>
  {:else}
    {#if anew}<p class="bad" role="alert">{W.delete.anew}</p>{/if}
    <p>{question(name, goes)}</p>
    {#if unsaved.length}<p class="unsaved">{unsavedWords(unsaved)}</p>{/if}
  {/if}
  {#if path !== name}<p class="where">{path}</p>{/if}
  <div>
    <button data-control="quiet" data-bin="no" disabled={going} bind:this={no} onclick={close}>{problem ? W.delete.understood : W.delete.cancel}</button>
    {#if !problem}
      <button data-control="main" data-bin="yes" disabled={!goes || going} onclick={press}>{going ? W.delete.deleting : W.delete.delete}</button>
    {/if}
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
  .unsaved {
    padding: 6px 10px;
    border-left: 3px solid var(--accent);
    background: var(--chosen);
    color: var(--on-chosen, inherit);
  }
  .where {
    font-size: 13px;
    color: var(--soft);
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
