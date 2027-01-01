<!-- „От предложение“: the text of the lead session, what is wrong with it, and the drafts that
  the user changes, gives to a session each, and approves at once. The text is only read. -->
<script lang="ts">
  import type { Problem } from "./bridge";
  import DraftCard from "./DraftCard.svelte";
  import { approve, checkAgain, placeOf, readText, sessionsOf, textTyped } from "./tasks.svelte";
  import { approveWords, draftWords, form, fromBefore, lineWords, problemWords, stillWrong, troubleWords, W, withoutWorker } from "./words";

  let { project }: { project: number } = $props();
  const place = $derived(placeOf(project));
  const shown = $derived(place.shown);
  const wrong = $derived(shown ? [...shown.ofText, ...shown.ofDrafts].sort((a, b) => (a.line ?? 0) - (b.line ?? 0)) : []);
  /** Without a session, or with one that was closed meanwhile. */
  const nobody = $derived.by(() => {
    const open = new Set(sessionsOf(project).map((one) => one.number));
    return shown?.drafts.filter((one) => one.session === null || !open.has(one.session)).map((one) => one.name) ?? [];
  });
  /** The text is to be read, or corrected and read again; else the drafts are what is next. */
  const unread = $derived(!shown || shown.ofText.length > 0);
  let area = $state<HTMLTextAreaElement>();
  let busy = $state(false);
  let problem = $state("");

  async function act(what: () => Promise<unknown>) {
    busy = true;
    problem = "";
    await what().catch((why) => (problem = troubleWords(why)));
    busy = false;
  }

  /** Marks the line in the text, or goes to the draft when it has no line any more. */
  function show(one: Problem) {
    if (one.line === null || !area) {
      return document.querySelector(`[data-draft="${one.draft}"]`)?.scrollIntoView({ block: "nearest" });
    }
    const lines = place.text.split("\n");
    const from = lines.slice(0, one.line - 1).reduce((sum, line) => sum + line.length + 1, 0);
    area.focus();
    area.setSelectionRange(from, from + (lines[one.line - 1]?.length ?? 0));
    const height = area.scrollHeight / lines.length;
    area.scrollTop = Math.max(0, height * (one.line - 1) - area.clientHeight / 2);
  }

  function remove(id: number) {
    if (!shown) return;
    shown.drafts = shown.drafts.filter((one) => one.id !== id);
    void act(() => checkAgain(project));
  }

  /** After Tab the browser brings only the place of typing in sight, and the buttons can stand
   * over the rest of a long field. */
  function wholeField(all: HTMLElement) {
    const show = (e: KeyboardEvent) => e.key === "Tab" && (e.target as HTMLElement).scrollIntoView({ block: "nearest" });
    all.addEventListener("keyup", show);
    return () => all.removeEventListener("keyup", show);
  }
</script>

<div class="create" {@attach wholeField} data-is="create">
  {#if place.from !== null}<p class="before" data-is="before">{fromBefore(place.from)}</p>{/if}
  {#if place.unkept}<p role="alert" data-is="unkept">{place.unkept}</p>{/if}
  <label>{W.textOfLead}
    <textarea bind:this={area} data-field="proposal" rows={shown && !shown.ofText.length ? 4 : 10} spellcheck="false" bind:value={place.text} oninput={() => textTyped(place)}></textarea>
  </label>
  <p class="soft">{W.textHint}</p>
  <p class="actions">
    <button data-control={unread ? "main" : "quiet"} data-do="read" disabled={busy || !place.text.trim()} onclick={() => act(() => readText(project))}>
      {shown ? W.readAgain : W.read}
    </button>
    {#if shown?.changed}<span class="soft">{W.readLoses}</span>{/if}
  </p>
  <details><summary>{W.form}</summary><pre>{form()}</pre></details>

  {#if wrong.length}
    <section data-is="wrong">
      <h4>{W.mustCorrect}</h4>
      <ul>
        {#each wrong as one}
          <li>
            <button class="fault" data-line={one.line} onclick={() => show(one)}>
              {#if one.line !== null}<b>{lineWords(one.line)}</b>{" · "}{:else if one.draft !== null}<b>{draftWords(shown?.drafts[one.draft]?.name ?? "")}</b>{" · "}{/if}{problemWords(one)}
            </button>
          </li>
        {/each}
      </ul>
      {#if shown?.ofText.length}<p class="bad">{W.inText}</p>{/if}
    </section>
  {/if}

  {#if shown?.drafts.length}
    <h4>{W.preview}</h4>
    <p class="soft">{W.previewHint}</p>
    {#each shown.drafts as draft, at (draft.id)}
      <DraftCard {project} {shown} {draft} {at} remove={() => remove(draft.id)} changed={() => act(() => checkAgain(project))} />
    {/each}
    <p class="actions end">
      <button data-control={unread ? "quiet" : "main"} data-do="approve" disabled={busy || !shown.key || wrong.length > 0 || nobody.length > 0} onclick={() => act(() => approve(project))}>
        {approveWords(shown.drafts.length)}
      </button>
      {#if wrong.length}<span class="soft">{stillWrong(wrong.length)}</span>
      {:else if nobody.length}<span class="soft" data-is="nobody">{withoutWorker(nobody)}</span>{/if}
    </p>
  {/if}
  {#if problem}<p role="alert">{problem}</p>{/if}
</div>

<style>
  .create {
    height: 100%;
    padding: 10px 12px;
    overflow-y: auto;
    /* The approval stands over the last lines. */
    scroll-padding-bottom: 80px;
  }

  h4 {
    margin: 12px 0 2px;
  }

  pre {
    margin: 4px 0;
    white-space: pre-wrap;
  }

  ul {
    margin: 0;
    padding-left: 18px;
  }

  /* A row of a list, and no control. */
  .fault {
    min-height: 24px;
    padding: 1px 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .end {
    position: sticky;
    bottom: -10px;
    padding: 8px 0;
    background: var(--c);
  }
</style>
