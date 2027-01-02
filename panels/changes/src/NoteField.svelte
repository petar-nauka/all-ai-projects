<!-- Where a note is written. What is typed is kept by `notes`: this may leave the page and come back, because
     the text beside it was drawn anew. -->
<script module lang="ts">
  /** He is writing: a field that is drawn anew takes the keyboard again, and no other does. */
  let writes = false;
  export const startWriting = () => void (writes = true);
</script>

<script lang="ts">
  import { linesWords } from "./notes";
  import type { ChangeNotes } from "./notes.svelte";
  import { W } from "./words";

  let { notes, project, closed }: { notes: ChangeNotes; project: number; closed: () => void } = $props();

  const draft = $derived(notes.drafts.get(project));
  let why = $state("");
  let saving = $state(false);

  async function save() {
    if (saving) return;
    [saving, why] = [true, ""];
    try {
      await notes.save(project);
      // Typed on meanwhile: then it stays open.
      if (!notes.drafts.has(project)) {
        writes = false;
        closed();
      }
    } catch (e) {
      why = e instanceof Error ? e.message : String(e);
    }
    saving = false;
  }
  function leave() {
    writes = false;
    notes.leave(project);
    closed();
  }
  function keys(e: KeyboardEvent) {
    // Its keys are its own: „Esc“ would close the comparison too.
    e.stopPropagation();
    if (e.isComposing) return;
    if (e.key === "Escape") leave();
    else if (e.key === "Enter" && e.ctrlKey) void save();
    else return;
    e.preventDefault();
  }
  const field = (place: HTMLTextAreaElement) => {
    // Beside a line it is made first and comes on the page a moment later.
    const late = setTimeout(() => {
      if (!writes) return;
      place.focus();
      place.setSelectionRange(place.value.length, place.value.length);
    });
    return () => clearTimeout(late);
  };
  /** Whoever goes elsewhere no longer writes; one whose field is taken away by a new drawing still does. */
  const left = ({ currentTarget }: FocusEvent & { currentTarget: HTMLElement }) => setTimeout(() => currentTarget.isConnected && (writes = false));
</script>

{#if draft}
  <div class="write" data-writes>
    <textarea
      rows="2"
      value={draft.text}
      placeholder={W.notes.hint}
      aria-label={W.notes.field(linesWords(draft.from, draft.lines.length))}
      oninput={(e) => notes.type(project, e.currentTarget.value)}
      onkeydown={keys}
      onfocus={startWriting}
      onblur={left}
      {@attach field}
    ></textarea>
    {#if why}<p class="bad" role="alert">{W.notes.keptNot(why)}</p>{/if}
    <div class="ways">
      <button data-control="main" data-do="save-note" disabled={saving || !draft.text.trim()} onclick={save}>{W.notes.save}</button>
      <button data-control="quiet" data-do="leave-note" onclick={leave}>{W.notes.cancel}</button>
    </div>
  </div>
{/if}

<style>
  .write {
    display: grid;
    gap: 6px;
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    padding: 6px 8px;
    border: 1px solid var(--field-line);
    border-radius: 6px;
    font: inherit;
    color: var(--on-field);
    background: var(--field);
    resize: vertical;
  }
  .ways {
    display: flex;
    gap: var(--control-space);
  }
  .bad {
    margin: 0;
    color: var(--bad);
  }
</style>
