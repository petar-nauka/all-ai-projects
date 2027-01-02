<!-- All notes of the project, by file, and the way of those that have not gone to a session. -->
<script lang="ts">
  import Sign from "../../../theme/signs/Sign.svelte";
  import NoteCard from "./NoteCard.svelte";
  import { inOrder, type Note, type Where } from "./notes";
  import type { ChangeNotes } from "./notes.svelte";
  import { W } from "./words";

  interface Given {
    notes: ChangeNotes;
    project: number;
    /** Nothing while it is not known. */
    where: (note: Note) => Where | null;
    go: (note: Note, where: Where | null) => void;
    /** Without it there is no way to a session. */
    send?: () => void;
    /** What went wrong after a sending. */
    problem: string;
    putAside?: () => Promise<void>;
    close: () => void;
  }
  let { notes, project, where, go, send, problem, putAside, close }: Given = $props();

  const all = $derived(inOrder(notes.of(project)));
  const files = $derived([...Map.groupBy(all, (one) => one.path)]);
  const sent = $derived(all.filter((one) => one.sent).length);
  const waiting = $derived(all.length - sent);
  let why = $state("");
  let place: HTMLElement;
  const tries = (work: Promise<unknown>) => work.then(() => (why = ""), (e) => (why = W.notes.keptNot(e instanceof Error ? e.message : String(e))));
  const back = () => place.focus();
</script>

<section aria-label={W.notes.title} tabindex="-1" data-notes bind:this={place} {@attach (here) => here.focus()}>
  <div class="head">
    <strong>{W.notes.title}</strong>
    {#if sent}<button data-control="quiet" data-do="remove-sent" onclick={() => tries(notes.removeSent(project).then(back))}>{W.notes.removeSent(sent)}</button>{/if}
    {#if send && waiting}<button data-control="main" data-do="send-notes" onclick={send}>{W.notes.send(waiting)}</button>{/if}
    <button data-control="sign" data-do="close-notes" aria-label={W.notes.close} title={W.notes.close} onclick={close}><Sign name="close" /></button>
  </div>
  {#if notes.broken}
    <div class="bad" role="alert">
      <p>{W.notes.broken(notes.broken)}</p>
      {#if putAside}<button data-control="quiet" data-do="aside-notes" onclick={() => tries(putAside())}>{W.notes.aside}</button>{/if}
    </div>
  {/if}
  {#if problem || why}<p class="bad" role="alert">{problem || why}</p>{/if}
  <div class="all">
    {#each files as [path, ones] (path)}
      <h3>{path}</h3>
      {#each ones as note (note.number)}
        {const now = $derived(where(note))}
        <NoteCard {notes} {project} number={note.number} where={now} whole go={() => go(note, now)} closed={back} />
      {/each}
    {:else}<p class="none">{W.notes.none}</p>{/each}
  </div>
</section>

<style>
  section {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  section:focus {
    outline: none;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
    padding: 8px 8px 8px 14px;
  }
  strong {
    flex: 1;
  }
  .all {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding-bottom: 12px;
  }
  h3 {
    margin: 0;
    padding: 10px 14px 2px;
    font-size: 13px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
    font-size: 13px;
  }
  .none {
    padding: 8px 14px;
    color: var(--soft);
  }
  .bad {
    padding: 4px 14px;
    color: var(--bad);
  }
</style>
