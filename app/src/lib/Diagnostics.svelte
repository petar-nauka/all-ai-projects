<script lang="ts">
  import { Diagnostic } from "desk-overview-panel";
  import { onMount } from "svelte";
  import NetworkField from "./NetworkField.svelte";
  import NewerField from "./NewerField.svelte";
  import Result from "./Result.svelte";
  import Updates from "./Updates.svelte";
  import { fullTime } from "./accounts";
  import { describe, networkStands, overview, sayProcesses, startAll, startOne, tasksStanding } from "./desk";
  import type { Answer, Client, Network, Overview, TasksStanding } from "./desk";
  import { programsHere, TOOLS, type Here } from "./firstSteps";
  import { F } from "./firstWords";
  import { newer } from "./newer.svelte";
  import { P } from "./pageWords";
  import { room } from "./room.svelte";
  import { shortState, troubleWords } from "./tasks";

  let { back }: { back: { words: string; go: () => void } } = $props();

  let desk = $state<Overview | null>(null);
  let work = $state.raw<TasksStanding | null>(null);
  /** Where the programs are; null while it is not known. */
  let here = $state.raw<Here[] | null>(null);
  let network = $state.raw<Network | null>(null);
  let chosen = $state("");
  let folder = $state("");
  let working = $state(false);
  let answers = $state<Answer[]>([]);
  let summary = $state<{ good: boolean; text: string } | null>(null);

  const profile = $derived(desk?.profiles.find((p) => p.id === chosen));
  const listed = $derived(desk?.profiles.filter((p) => p.offSince === null) ?? []);
  const labelOf = (id: string) => desk?.profiles.find((p) => p.id === id)?.label ?? id;

  onMount(async () => {
    try {
      desk = await overview();
      chosen = listed[0]?.id ?? "";
      folder = desk.testFolders[0] ?? "";
    } catch (e) {
      summary = { good: false, text: P.page.notRead(String(e)) };
    }
  });

  onMount(() => void programsHere().then((all) => (here = all), () => {}));
  onMount(() => void networkStands().then((now) => (network = now), () => {}));

  /** Between two counts of the processes, while this view is open. */
  const OFTEN = 2000;
  onMount(() => {
    let open = true;
    async function count() {
      const living = await room.processes();
      const now = await tasksStanding().catch(() => null);
      if (!open) return;
      work = now;
      void sayProcesses(living);
      setTimeout(() => open && void count(), OFTEN);
    }
    void count();
    return () => {
      open = false;
      void sayProcesses(null);
    };
  });

  async function run(work: () => Promise<void>) {
    working = true;
    answers = [];
    summary = null;
    try {
      await work();
    } catch (e) {
      summary = { good: false, text: P.page.notStarted(String(e)) };
    } finally {
      working = false;
    }
  }

  const one = () =>
    run(async () => {
      const a = await startOne(chosen, folder);
      answers = [a];
      summary = a.outcome?.ok
        ? { good: true, text: P.page.sawOwn }
        : { good: false, text: P.page.notOwn };
    });

  const all = () =>
    run(async () => {
      const { results, ranTogether } = await startAll();
      answers = results;
      const good = results.filter((r) => r.outcome?.ok).length;
      summary =
        good === results.length && ranTogether
          ? {
              good: true,
              text: P.page.allSaw(good),
            }
          : {
              good: false,
              text: P.page.someSaw(good, results.length, ranTogether),
            };
    });
</script>

<div class="page">
  <header>
    <button data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{P.diagnostics}</h1>
  </header>

  <dl>
    <div><dt>{P.page.now}</dt><dd><Diagnostic /></dd></div>
    {#if desk}
      <div>
        <dt>Claude Code</dt>
        <dd data-what="heard" class={{ bad: desk.claudeNotHeard }}>
          {desk.claudeNotHeard
            ? P.page.notHeard(desk.claudeNotHeard)
            : P.page.heard}
        </dd>
      </div>
      {#each here ?? [] as one (one.what)}
        <div>
          <dt>{F.place(TOOLS.find((t) => t.id === one.what)?.name ?? one.what)}</dt>
          <dd data-place={one.what}>{one.at ?? F.notFound}</dd>
          {#if one.problem}<dd class="bad">{one.problem}</dd>{/if}
          {#if one.later}<dd class="soft" data-what="later">{F.later}</dd>{/if}
          {#if one.what !== "git" && one.at && !one.problem}<dd><Updates client={one.what} asks={() => room.lookFor(one.what as Client)} /></dd>{/if}
        </div>
      {/each}
      {#if work}
        <div>
          <dt>{P.page.tasks}</dt>
          <dd data-what="tasks" class={{ bad: work.trouble }}>
            {#if work.trouble}
              {P.page.tasksClosed(troubleWords(work.trouble))}
            {:else}
              {P.page.tasksOpen(work.counts.map(([state, count]) => `${shortState(state)}: ${count}`).join(", ") || P.page.noTasks)}
            {/if}
          </dd>
        </div>
      {/if}
      <div>
        <dt>{P.page.notices}</dt>
        <dd data-what="notices-name">{desk.noticesName}</dd>
        {#if desk.noticesWhy}<dd class="soft" data-what="notices-why">{desk.noticesWhy}</dd>{/if}
      </div>
      <div>
        <dt>{P.page.version}</dt>
        <dd data-what="version">{desk.version}{desk.made === null ? "" : P.page.built(fullTime(desk.made))}</dd>
      </div>
      {#if network}<NetworkField stands={network} />{/if}
      <NewerField {newer} />
    {/if}
  </dl>

  <h2>{P.page.profiles}</h2>

  {#if desk}
    <fieldset disabled={working}>
      <legend>{P.page.choose}</legend>
      {#each listed as p (p.id)}
        <label class={{ chosen: p.id === chosen }}>
          <input type="radio" name="profile" value={p.id} bind:group={chosen} />
          {p.label}
        </label>
      {/each}
    </fieldset>

    {#if profile}
      <dl>
        {#each describe(profile) as [name, value] (name)}
          <div><dt>{name}</dt><dd>{value}</dd></div>
        {/each}
      </dl>
    {/if}

    {#if desk.testClient}
    <p class="about">
      {P.page.about}
    </p>
    <div class="actions">
      <label for="folder">{P.page.testFolder}</label>
      <select id="folder" bind:value={folder} disabled={working}>
        {#each desk.testFolders as name (name)}<option>{name}</option>{/each}
      </select>
      <button id="one" data-control="quiet" onclick={one} disabled={working || !profile}>{P.page.startOne}</button>
      <button id="four" data-control="main" onclick={all} disabled={working || !profile}>{P.page.startAll}</button>
    </div>
    {/if}
  {/if}

  <div role="status" aria-live="polite">
    {#if working}
      <p class="summary">{P.page.working}</p>
    {:else if summary}
      <p class={["summary", summary.good ? "good" : "bad"]}>
        {summary.good ? "✓" : "✗"}
        {summary.text}
      </p>
    {/if}
  </div>

  {#each answers as answer (answer.profileId)}
    <Result label={labelOf(answer.profileId)} {answer} />
  {/each}

  {#if desk}
    <footer>{P.page.data} <code>{desk.dataFolder}</code></footer>
  {/if}
</div>

<style>
  .page {
    max-width: 1080px;
    margin: 0 auto;
    padding: 24px;
    display: grid;
    gap: 18px;
  }
  h1 {
    margin: 14px 0 0;
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    margin: 0;
    font-size: 18px;
    font-weight: 600;
  }
  .about {
    margin: 0;
    max-width: 75ch;
    color: var(--soft);
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 10px;
  }
  legend {
    padding: 0 0 8px;
    font-weight: 600;
  }
  fieldset label {
    display: flex;
    gap: 10px;
    padding: 12px 14px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
    cursor: pointer;
  }
  fieldset label.chosen {
    border-color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 10px 18px;
  }
  dt {
    font-size: 13px;
    color: var(--soft);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
  }
  .actions label {
    margin-right: 6px;
  }
  select {
    padding: 8px 14px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
  }
  select:disabled {
    opacity: 0.55;
    cursor: default;
  }
  .summary {
    margin: 0;
    font-weight: 600;
  }
  .good {
    color: var(--good);
  }
  .bad {
    color: var(--bad);
  }
  footer {
    color: var(--soft);
    font-size: 13px;
    overflow-wrap: anywhere;
  }
</style>
