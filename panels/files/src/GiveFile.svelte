<!-- A file of the tree for a session that the reader chooses. It says what will happen before
  anything does, and sends nothing: the window puts the file where the reader writes. -->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { warnsOf, whatHappens, type TreeFile } from "./giving";
  import type { ProjectFiles } from "./index";
  import { nameOf, parentOf } from "./paths";
  import { offered, type Session } from "./recipient";
  import Recipients from "./Recipients.svelte";
  import { W } from "./words";

  interface Given {
    files: ProjectFiles;
    sessions: Session[];
    file: TreeFile;
    /** Answers why the window did not take it, or `null`. */
    hand: (to: Session, file: TreeFile) => Promise<string | null>;
    close: () => void;
  }
  let { files, sessions, file, hand, close }: Given = $props();

  // Only what is here when the card opens: a session that comes or goes changes no choice.
  // svelte-ignore state_referenced_locally
  let chosen = $state(offered(sessions, files.recipient));
  let giving = $state(false);
  let refused = $state<{ by: string; why: string } | null>(null);
  let here = true;
  onDestroy(() => (here = false));
  const to = $derived(sessions.find((s) => s.id === chosen));
  const unsaved = $derived(files.docs.unsaved.some((d) => d.path === file.path));

  /** The browser would begin on the first session, whichever is chosen. */
  function show(card: HTMLDialogElement) {
    card.showModal();
    card.querySelector<HTMLInputElement>("input:checked")?.focus();
  }

  async function give() {
    if (!to || giving) return;
    giving = true;
    refused = null;
    const { id, name: by } = to;
    const why = await hand(to, file);
    if (why === null) files.recipient = id;
    if (!here) return; // closed meanwhile; the tree says what became of it
    giving = false;
    if (why === null) close();
    else refused = { by, why };
  }
</script>

<dialog {@attach (card) => untrack(() => show(card))} oncancel={close} aria-label={W.give.title} data-give={file.path}>
  <h2>{W.give.title}</h2>
  <p class="what"><b>{nameOf(file.path)}</b>{#if parentOf(file.path)}{" "}<span class="soft">{W.give.in(parentOf(file.path))}</span>{/if}</p>
  <Recipients recipients={sessions} bind:chosen off={giving} nobody={W.give.nobody} />
  {#if to}<p data-is="what-happens">{whatHappens(to, file)}</p>{/if}
  {#if warnsOf(file)}
    <p class="note" data-note="keys">{warnsOf(file)}</p>
  {/if}
  {#if unsaved}
    <p class="note" data-note="unsaved">{W.give.unsaved}</p>
  {/if}
  {#if refused}<p class="bad" role="alert">{W.give.refused(refused.by, refused.why)}</p>{/if}
  <div class="ways">
    <button data-control="main" data-do="give" disabled={!to || giving} onclick={give}>{giving ? W.give.giving : W.give.give}</button>
    <button data-control="quiet" data-do="cancel" onclick={close}>{giving ? W.give.close : W.give.cancel}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(480px, 92vw);
    padding: 16px 20px;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 10px;
    color: var(--text);
    background: var(--float, var(--card));
    box-shadow: 0 4px 16px var(--shadow, transparent);
  }
  dialog::backdrop {
    background: var(--shadow, #0003);
  }
  h2 {
    margin: 0 0 10px;
    font-size: 18px;
  }
  p {
    margin: 0 0 10px;
    overflow-wrap: anywhere;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .note {
    padding: 6px 12px;
    border-radius: 6px;
    background: var(--chosen);
    color: var(--on-chosen, inherit);
  }
  .bad {
    color: var(--bad);
  }
  .ways {
    display: flex;
    gap: var(--control-space);
  }
</style>
