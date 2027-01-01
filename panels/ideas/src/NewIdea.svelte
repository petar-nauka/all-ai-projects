<!-- The small field over anything. Until it closes no key goes to what is under it; then the keyboard
  goes back to where it was. Closed without Enter, what is typed waits for the next time. -->
<script lang="ts">
  import { type IdeasDesk, type Project } from "./ideas.svelte.ts";
  import { faultWords, W } from "./words.ts";

  type Props = { ideas: IdeasDesk; projects: Project[]; close: () => void };
  let { ideas, projects, close }: Props = $props();

  let problem = $state("");
  let keeps = $state(false);
  const file = $derived(ideas.typed.project === null ? null : ideas.kept.files[ideas.typed.project]);
  const refused = $derived(problem || (ideas.fault ? faultWords(ideas.fault) : ""));

  async function keep() {
    if (keeps) return;
    keeps = true;
    try {
      await ideas.keep();
      close();
    } catch (fault) {
      problem = faultWords(fault);
    }
    keeps = false;
  }

  function leave() {
    if (keeps) return;
    ideas.keepDraft(true);
    close();
  }

  function keys(e: KeyboardEvent) {
    if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
    e.preventDefault();
    if (!e.repeat) void keep();
  }

  function open(dialog: HTMLDialogElement) {
    const before = document.activeElement;
    dialog.showModal();
    const field = dialog.querySelector("textarea")!;
    field.focus();
    field.setSelectionRange(field.value.length, field.value.length);
    // It goes with its page and is never closed as a dialog, so the browser does not give it back.
    return () => {
      if (document.activeElement === document.body && before instanceof HTMLElement) before.focus();
    };
  }
</script>

<!-- A click on the dark part around it closes it; Escape does the same. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  {@attach open}
  aria-label={W.add}
  data-ideas="new"
  oncancel={(e) => (e.preventDefault(), leave())}
  onclick={(e) => e.target === e.currentTarget && leave()}
>
  <div class="box">
    <textarea
      aria-label={W.text}
      rows="2"
      bind:value={ideas.typed.text}
      oninput={() => ((problem = ""), ideas.keepDraft())}
      onkeydown={keys}
    ></textarea>
    <div class="row">
      <label>
        {W.forWhom}
        <select data-field="project" bind:value={ideas.typed.project} onchange={() => ideas.keepDraft()}>
          {#each projects as project (project.id)}<option value={project.id}>{project.name}</option>{/each}
          <option value={null}>{W.none}</option>
        </select>
      </label>
      {#if file}<span class="soft">{file}</span>{/if}
    </div>
    <p class="soft">{W.hint}</p>
    {#if refused}<p class="bad" role="alert">{refused}</p>{/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 40px));
    margin: 70px auto auto;
    padding: 0;
    border: 1px solid var(--float-line);
    border-radius: var(--f-ideas-box, 10px);
    corner-shape: var(--f-ideas-curve, round);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-ideas-shadow, 0 8px 28px var(--shadow));
  }
  dialog::backdrop {
    background: var(--veil);
  }
  .box {
    display: grid;
    gap: 8px;
    padding: 12px 14px;
  }
  textarea,
  select {
    border: 1px solid var(--field-line);
    border-radius: var(--f-ideas-field, 6px);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  textarea {
    field-sizing: content;
    max-height: 45vh;
    padding: 8px 10px;
    resize: none;
    font-size: 16px;
  }
  select {
    max-width: 300px;
    min-height: 26px;
    padding: 2px 6px;
  }
  :is(textarea, select):focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 12px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  p {
    margin: 0;
  }
  .soft {
    color: var(--soft);
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  .bad {
    color: var(--bad);
  }
</style>
