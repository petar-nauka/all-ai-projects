<!-- The text for an account of the day: he sees the whole of it, chooses a session, and it is put in its
  field. Nothing is asked of a model from here, and nothing is sent. -->
<script module lang="ts">
  export type Taker = { id: string; project: number; name: string; about: string };
</script>

<script lang="ts">
  import { type DayDesk, type Names, storyText } from "./day.svelte.ts";
  import { W } from "./words.ts";

  type Props = {
    desk: DayDesk;
    names: Names;
    waiting: number;
    takers: Taker[];
    give: (session: string, text: string) => Promise<void>;
    close: () => void;
  };
  let { desk, names, waiting, takers, give, close }: Props = $props();

  let chosen = $state("");
  let all = $state(false);
  let problem = $state("");
  let works = $state(false);
  /** The first one of a project of this day, until he chooses. */
  const taker = $derived(takers.find((one) => one.id === chosen) ?? takers.find((one) => desk.projects.some((p) => p.id === one.project)) ?? takers[0]);
  // The names of the other projects go out only at his tick.
  const words = $derived(storyText(desk, names, waiting, all || !taker ? null : taker.project));

  async function put(e: SubmitEvent) {
    e.preventDefault();
    if (!taker || works) return;
    [works, problem] = [true, ""];
    await give(taker.id, words).then(close, (fault: unknown) => (problem = fault instanceof Error ? fault.message : `${fault}`));
    works = false;
  }
</script>

<dialog {@attach (dialog) => dialog.showModal()} aria-label={W.storyTitle} data-day="story" oncancel={(e) => (e.preventDefault(), close())}>
  <form onsubmit={put}>
    <h2>{W.storyTitle}</h2>
    <p>{W.storyAbout}</p>
    {#if taker}
      <div class="line">
        <label>
          {W.storyTo}
          <select data-field="session" value={taker.id} onchange={(e) => (chosen = e.currentTarget.value)}>
            {#each takers as { id, name, about } (id)}<option value={id}>{[name, about].filter(Boolean).join(" · ")}</option>{/each}
          </select>
        </label>
        <label><input type="checkbox" data-field="all" bind:checked={all} /> {W.storyAll}</label>
      </div>
    {:else}<p class="bad" role="alert">{W.storyNoOne}</p>{/if}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex: it is longer than its place, and the keyboard scrolls it -->
    <pre tabindex="0" role="region" aria-label={W.storyText} data-what="text">{words}</pre>
    <p class="soft">{W.storyLeaves}</p>
    {#if problem}<p class="bad" role="alert" data-problem>{problem}</p>{/if}
    <div class="actions">
      <button type="button" data-control="quiet" data-do="cancel" onclick={close}>{W.cancel}</button>
      <button type="submit" data-control="main" data-do="put" disabled={!taker || works}>{W.storyPut}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(680px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    padding: 16px 20px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-day-box, 10px);
    corner-shape: var(--f-day-curve, round);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-day-shadow, 0 8px 28px var(--shadow));
  }
  dialog::backdrop {
    background: var(--veil);
  }
  form {
    display: grid;
    gap: 10px;
  }
  h2,
  p,
  pre {
    margin: 0;
  }
  h2 {
    font-size: 17px;
    font-weight: 600;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 18px;
  }
  select {
    max-width: 320px;
    min-height: 26px;
    margin-left: 6px;
    padding: 2px 6px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-day-field, 6px);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
  }
  pre {
    max-height: 40vh;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: var(--f-day-note, 8px);
    background: var(--card);
    font: inherit;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    overflow: auto;
  }
  :is(select, pre):focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 1px;
  }
  .soft {
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--control-space);
  }
</style>
