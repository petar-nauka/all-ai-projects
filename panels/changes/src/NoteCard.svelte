<!-- One note: beside its lines, over the text when they are no longer there, or in the list. Or the one that is
     begun and not saved yet (`number` is null). -->
<script lang="ts">
  import { when } from "../../files/src/words";
  import NoteField, { startWriting } from "./NoteField.svelte";
  import { placeWords, type Where, whereWords } from "./notes";
  import type { ChangeNotes } from "./notes.svelte";
  import { W } from "./words";

  interface Given {
    notes: ChangeNotes;
    project: number;
    number: number | null;
    /** Where its lines are now; given where they do not stand above it. Nothing while it is not known. */
    where?: Where | null;
    /** With the words of its lines. */
    whole?: boolean;
    /** To its line, or to its file. */
    go?: () => void;
    /** The field is closed: the keyboard has to go somewhere. */
    closed: () => void;
  }
  let { notes, project, number, where, whole = false, go, closed }: Given = $props();

  /** So many of its lines are shown; all of them go to the session. */
  const SHOWN = 6;
  const draft = $derived(notes.drafts.get(project));
  const writes = $derived(!!draft && draft.number === number);
  const note = $derived(number === null ? undefined : notes.all.find((one) => one.number === number));
  const place = $derived(number === null ? draft : note);
  let why = $state("");

  const tries = (work: Promise<unknown>) => work.then(() => (why = ""), (e) => (why = W.notes.keptNot(e instanceof Error ? e.message : String(e))));
  function change() {
    startWriting();
    void tries(notes.begin(project, { ...note! }));
  }
  const remove = () => tries(notes.remove(note!.number).then(closed));
</script>

{#if place}
  <div class={["card", { sent: note?.sent }]} data-note-of={number ?? "new"}>
    {#if whole}
      <div class="place">{placeWords(place)}</div>
      {#if where === null}<div class="place">{W.notes.reading}</div>
      {:else if where && where.is !== "here"}<div class="other" data-where={where.is}>{whereWords(place, where)}</div>{/if}
      <pre>{place.lines.slice(0, SHOWN).join("\n")}{place.lines.length > SHOWN ? "\n…" : ""}</pre>
    {/if}
    {#if writes}<NoteField {notes} {project} {closed} />
    {:else if note}
      <p class="text">{note.text}</p>
      {#if note.sent}<div class="place" data-sent>{W.notes.sentTo(note.sent.to, when(new Date(note.sent.at)))}</div>{/if}
      {#if why}<div class="bad" role="alert">{why}</div>{/if}
      <div class="ways">
        {#if go}<button data-control="quiet" data-do="go-note" onclick={go}>{where?.is === "here" ? W.notes.toLine : W.notes.openFile}</button>{/if}
        <button data-control="quiet" data-do="change-note" onclick={change}>{W.notes.change}</button>
        <button data-control="quiet" data-do="remove-note" onclick={remove}>{W.notes.remove}</button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .card {
    display: grid;
    gap: 4px;
    margin: 4px 10px;
    padding: 8px 10px;
    border: 1px solid var(--float-line);
    border-left: 3px solid var(--accent);
    border-radius: 6px;
    font: 13px/1.5 "Segoe UI Variable Text", "Segoe UI", sans-serif;
    color: var(--text);
    background: var(--float);
    cursor: default;
    white-space: normal;
  }
  .sent {
    border-left-color: var(--float-line);
  }
  .text {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .place {
    font-size: 12px;
    color: var(--soft);
  }
  .other {
    color: var(--wait);
  }
  .bad {
    color: var(--bad);
  }
  pre {
    margin: 0;
    padding-left: 8px;
    border-left: 2px solid var(--line);
    font: 12px/1.5 "Cascadia Mono", Consolas, monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    margin-left: calc(-1 * var(--control-pad));
  }
</style>
