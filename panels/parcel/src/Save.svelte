<!-- „Запази проекта“: what goes into the file, where it goes, and what stayed out. While it is
  written it can be folded into one line, so the other projects stay usable. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { close as end, count, save, show, sized, type Counted, type Fits, type Item, type Saved, type Ticks } from "./bridge";
  import Frame from "./Frame.svelte";
  import LeftOut from "./LeftOut.svelte";
  import NewLock from "./NewLock.svelte";
  import Progress from "./Progress.svelte";
  import { asTrouble, manyWords, noRecordWords, RECORDS, recordsWords, saveTitle, savedLineWords, savedWords, savesWords, size, sizeWords, stamp, TALKS, W } from "./words";
  import { Work } from "./work.svelte";

  type Props = {
    project: number;
    name: string;
    /** What the window has to say of what goes in, such as a text that is not saved. */
    note?: string;
    /** The file is being written now, or not any more. */
    writes?: (on: boolean) => void;
    close: () => void;
  };
  let { project, name, note = "", writes, close }: Props = $props();

  const work = new Work("save");
  let step = $state<"counting" | "choose" | "saving" | "done">("counting");
  let there = $state.raw<Counted>();
  let ticks = $state<Ticks>({ files: true, git: true, keys: [], again: [], without: [], records: false });
  let fits = $state.raw<Fits>();
  let locks = $state(false);
  let first = $state("");
  let second = $state("");
  let problem = $state("");
  let unread = $state(false);
  let saved = $state.raw<Saved>();
  let folded = $state(false);

  const failed = (why: unknown) => {
    const { kind, words } = asTrouble(why);
    problem = words;
    unread = kind === "notRead";
  };

  async function look() {
    try {
      const found = await work.run((tell) => count(project, tell));
      if (!found.folder) ticks.files = false;
      there = found;
      step = "choose";
    } catch (why) {
      failed(why);
    }
  }
  onMount(() => {
    void look();
    // Whatever closes the page, nothing of it stays in Rust and no work goes on without it.
    return () => {
      writes?.(false);
      void end("save");
    };
  });

  $effect(() => writes?.(step === "saving"));

  /** The answers may come in another order than the ticks. */
  let asked = 0;
  $effect(() => {
    if (!there) return;
    const mine = ++asked;
    sized($state.snapshot(ticks), locks).then((size) => mine === asked && (fits = size), failed);
    untrack(() => ((problem = ""), (unread = false)));
  });
  /** What was said of the passwords is not true of others. */
  $effect(() => {
    void [locks, first, second];
    untrack(() => (problem = ""));
  });

  /** With passwords in it the file is better locked. He may take that tick off. */
  function withRecords(on: boolean) {
    ticks.records = on;
    if (on) locks = true;
  }

  const toggle = (list: string[], path: string, on: boolean) => (on ? [...list, path] : list.filter((one) => one !== path));

  async function go(withoutUnread = false) {
    if (work.runs) return;
    [problem, unread] = ["", false];
    if (locks && first !== second) return void (problem = W.differ);
    step = "saving";
    try {
      const done = await work.run((tell) => save($state.snapshot(ticks), locks ? first : null, stamp(new Date()), { samePlace: withoutUnread, withoutUnread }, tell));
      if (done) {
        saved = done;
        first = second = "";
      }
      step = done ? "done" : "choose";
    } catch (why) {
      step = "choose";
      failed(why);
      folded = false;
    }
  }

  const leave = () => {
    if (step === "saving") folded = true;
    else close();
  };
</script>

{#snippet item(one: Item, on: boolean, change: (on: boolean) => void, list: string)}
  <label class="tick">
    <input type="checkbox" data-list={list} data-path={one.path} checked={on} onchange={(e) => change(e.currentTarget.checked)} />
    <span class="name">{one.path}</span>
    <span class="much">{one.many > 1 ? manyWords(one) : size(one.len)}</span>
  </label>
{/snippet}

{#if folded}
  <aside data-folded data-step={step} aria-label={saveTitle(name)}>
    {#if step === "done"}
      <p role="status" title={savedLineWords(name)}>{savedLineWords(name)}</p>
    {:else}
      <Progress {work} words={savesWords(name)} />
    {/if}
    <button type="button" data-control="quiet" data-do="unfold" onclick={() => (folded = false)}>{W.show}</button>
    {#if step === "done"}
      <button type="button" data-control="quiet" data-do="close" onclick={close}>{W.close}</button>
    {/if}
  </aside>
{:else}
  <Frame name="save" title={saveTitle(name)} {step} {problem} {leave} act={() => step === "choose" && void go()}>
    {#if step === "counting"}
      <p>{W.saveIntro}</p>
      {#if !problem}<Progress {work} words={W.counting} />{/if}
    {:else if step === "choose" && there}
      <p>{W.saveIntro}</p>
      {#if there.folder}
        <label class="tick strong">
          <input type="checkbox" data-tick="files" bind:checked={ticks.files} />
          <span class="name">{W.files}</span>
          <span class="much">{manyWords(there.files)}</span>
        </label>
        {#if ticks.files}
          <div class="inner">
            {#if there.git.many}
              <label class="tick">
                <input type="checkbox" data-tick="git" bind:checked={ticks.git} />
                <span class="name">{W.git}</span>
                <span class="much">{size(there.git.len)}</span>
              </label>
            {/if}
            {#if there.keys.length}
              <fieldset data-part="keys">
                <legend>{W.keys}</legend>
                {#each there.keys as one (one.path)}
                  {@render item(one, ticks.keys.includes(one.path), (on) => (ticks.keys = toggle(ticks.keys, one.path, on)), "keys")}
                {/each}
              </fieldset>
            {/if}
            {#if there.again.length}
              <fieldset data-part="again">
                <legend>{W.again_}</legend>
                {#each there.again as one (one.path)}
                  {@render item(one, ticks.again.includes(one.path), (on) => (ticks.again = toggle(ticks.again, one.path, on)), "again")}
                {/each}
              </fieldset>
            {/if}
            {#if there.heavy.length > 1}
              <details>
                <summary>{W.heavy}</summary>
                <p class="note">{W.heavyHint}</p>
                {#each there.heavy as one (one.path)}
                  {@render item(one, !ticks.without.includes(one.path), (on) => (ticks.without = toggle(ticks.without, one.path, !on)), "heavy")}
                {/each}
              </details>
            {/if}
          </div>
        {/if}
      {:else}
        <p data-no-folder>{W.noFolder}</p>
      {/if}
      <p class="tick always">
        <span class="name">{W.kept} <span class="note">({W.keptHint.toLowerCase()})</span></span>
        <span class="much">{size(there.kept.len)}</span>
      </p>
      <p class="note" data-hold>{TALKS.hold}</p>
      {#if there.records}
        <label class="tick strong">
          <input type="checkbox" data-tick="records" aria-describedby="parcel-records" checked={ticks.records} onchange={(e) => withRecords(e.currentTarget.checked)} />
          <span class="name">{RECORDS.tick}</span>
          <span class="much" data-records>{ticks.records && fits?.records ? recordsWords(fits.records) : ""}</span>
        </label>
        <p class="note inner" id="parcel-records">{RECORDS.hold}</p>
      {/if}
      {#if note}<p class="note" data-note>{note}</p>{/if}
      <label class="tick strong">
        <input type="checkbox" data-tick="lock" bind:checked={locks} />
        <span class="name">{W.lock}</span>
      </label>
      {#if locks}<NewLock bind:first bind:second />{/if}
      <p class="note" data-open>{locks ? W.locked : W.open}</p>
      <p class="note" data-never>{W.never}</p>
      <!-- Its row is there from the beginning: what he is about to press does not move. -->
      <p class="sum" role="status" data-size>{fits ? sizeWords(fits.most) : "\u00a0"}</p>
    {:else if step === "saving"}
      <Progress {work} words={W.saving} />
      <p class="note">{W.foldHint}</p>
    {:else if saved}
      <p data-saved><strong>{savedWords(saved.len)}</strong></p>
      <p class="where">{saved.name}<br /><span class="note">{saved.folder}</span></p>
      {#if locks}<p>{W.savedLocked} {W.lost}</p>{/if}
      {#if saved.noRecord.length}<p data-no-record>{noRecordWords(saved.noRecord)}</p>{/if}
      <LeftOut all={saved.leftOut} />
    {/if}
    {#snippet ways()}
      {#if step === "saving"}
        <button type="button" data-control="main" data-do="fold" onclick={() => (folded = true)}>{W.fold}</button>
        <button type="button" data-control="quiet" data-do="stop" disabled={work.stops} onclick={() => work.stop()}>{W.stop}</button>
      {:else if step === "done"}
        <button type="button" data-control="main" data-do="close" onclick={close}>{W.close}</button>
        <button type="button" data-control="quiet" data-do="show" onclick={() => show("saved").catch(failed)}>{W.showFile}</button>
      {:else}
        {#if step === "counting" && problem}
          <button type="button" data-control="main" data-do="again" onclick={() => ((problem = ""), void look())}>{W.again}</button>
        {:else}
          <button type="submit" data-control="main" data-do="act" disabled={step !== "choose"}>{W.save}</button>
        {/if}
        {#if unread}
          <button type="button" data-control="quiet" data-do="without" onclick={() => go(true)}>{W.withoutUnread}</button>
        {/if}
        <button type="button" data-control="quiet" data-do="cancel" onclick={close}>{W.cancel}</button>
      {/if}
    {/snippet}
  </Frame>
{/if}

<style>
  p {
    margin: 0 0 8px;
  }

  .tick {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 3px 0;
  }

  .tick input {
    flex: none;
    translate: 0 2px;
  }

  .strong .name {
    font-weight: 600;
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .much {
    flex: none;
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-variant-numeric: tabular-nums;
  }

  .always {
    margin: 0;
    padding-left: 26px;
  }

  .inner {
    margin-left: 26px;
  }

  fieldset {
    max-height: 170px;
    margin: 6px 0;
    padding: 4px 10px 8px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-parcel-field-corner, 6px);
    corner-shape: var(--f-parcel-curve, round);
    overflow: auto;
  }

  /* In the frame and not on its line: the question takes two rows. */
  legend {
    float: left;
    width: 100%;
    margin-bottom: 4px;
    padding: 0;
    font-size: 0.93em;
  }

  legend + :global(*) {
    clear: both;
  }

  summary {
    min-height: 24px;
    cursor: pointer;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  .note {
    color: var(--soft, light-dark(#616161, #9d9d9d));
    font-size: 0.93em;
    font-weight: 400;
  }

  .sum {
    margin: 0;
    font-weight: 600;
  }

  .where {
    overflow-wrap: anywhere;
  }

  /* One line, and its place is of the window: there it takes room, and lies over nothing. */
  aside {
    display: flex;
    align-items: center;
    gap: var(--control-space);
    min-width: 0;
    padding: 0 0 0 12px;
    font-size: var(--f-parcel-letters, 14px);
  }

  aside > p,
  aside :global(.far p span:first-child) {
    min-width: 0;
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  aside > p,
  aside > :global(.far) {
    margin-right: 6px;
  }

  aside :global(.far) {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    margin-block: 0;
  }

  aside :global(.far p) {
    gap: 8px;
    min-width: 0;
    margin: 0;
  }

  aside :global(.far .bar) {
    flex: none;
    width: 72px;
  }

  aside button {
    flex: none;
  }
</style>
