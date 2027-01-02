<!-- „Започни деня“, a part of „Денят“: the sessions of the last working day, each with a tick. Nothing starts before
  the press at the bottom, which stays in sight however long the list is. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { W as D } from "../../../../panels/day/src/words.ts";
  import DayParts from "../DayParts.svelte";
  import { accountName } from "../desk";
  import { ending } from "../ending/ending.svelte";
  import { allLimits } from "../everyLimit.svelte";
  import { M } from "../messages/words";
  import { momentWords } from "../missed";
  import { room } from "../room.svelte";
  import { type Row, startDay } from "./startDay.svelte";
  import { B } from "./words";

  let { back }: { back: { words: string; go: () => void } } = $props();

  let problem = $state("");
  onMount(() => void ending.load());
  $effect(() => allLimits.watch());

  const projects = $derived([...new Map(startDay.rows.map(({ project }) => [project.id, project])).values()]);

  function words({ session, runs, cannot, at }: Row): string {
    const now = startDay.steps.get(session.id);
    if (now?.step === "not") return runs ? B.runs : B.not(now.why);
    if (now?.step === "late" || now?.step === "late-text") return B.steps[runs ? (now.step === "late" ? "runs" : "runs-text") : now.step];
    if (now?.step === "not-sent") return B.notSent(now.why);
    if (now && (runs || startDay.going)) return B.steps[now.step];
    return runs ? B.runs : [B.worked(momentWords(at, new Date())), cannot && B.cannot[cannot]].filter(Boolean).join(" ");
  }
  function start() {
    problem = startDay.fault();
    if (!problem) void startDay.start();
  }
</script>

<section class="start" aria-label={B.page}>
  <header>
    <button class="back" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{D.page}</h1>
    <DayParts />
    <p>{B.about}</p>
    {#if ending.problem}<p class="bad" role="alert" data-what="not-read">{B.notRead(ending.problem)}</p>{/if}
  </header>

  <div class="all">
    {#each projects as project (project.id)}
      <section data-project={project.id}>
        <h2>{project.name}</h2>
        <ul>
          {#each startDay.rows.filter((row) => row.project.id === project.id) as row (row.session.id)}
            {const session = $derived(row.session)}
            <li data-session={session.id} data-step={startDay.steps.get(session.id)?.step} data-cannot={row.cannot}>
              <input
                type="checkbox"
                aria-label={B.take(session.name)}
                checked={!row.runs && !row.cannot && startDay.ticked(session)}
                disabled={row.runs || !!row.cannot || startDay.going}
                onchange={(e) => startDay.tick(session, e.currentTarget.checked)}
              />
              <span class="who">
                {session.name}
                <span class="soft">{session.program} · {accountName(room.profileLabel(session.profile))}</span>
                {#if room.pays(session)}<strong>{M.several.pays}</strong>{/if}
              </span>
              <span class="what">{words(row)}</span>
              <span class="ways">
                <button data-control="quiet" data-do="open-session" aria-label={`${B.open}: ${session.name}`} onclick={() => room.go({ project: project.id, session: session.id, task: null })}>{B.open}</button>
              </span>
            </li>
          {/each}
        </ul>
      </section>
    {:else}
      <p data-what="empty">{B.empty}</p>
    {/each}
  </div>

  {#if projects.length}
    <footer>
      {#if startDay.left.length && !startDay.going}
        <dl data-what="left" aria-label={B.left}>
          {#each startDay.left as { profile, account, words } (profile)}<div><dt>{account}</dt><dd>{words}</dd></div>{/each}
        </dl>
      {/if}
      <label><input type="checkbox" data-field="with-text" disabled={startDay.going} bind:checked={startDay.withText} /> {B.withText}</label>
      {#if startDay.withText}
        <textarea rows="3" aria-label={B.text} data-field="text" disabled={startDay.going} bind:value={startDay.text}></textarea>
      {/if}
      <p class="soft">{startDay.withText ? B.spends : B.without}</p>
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
      <div>
        {#if startDay.going}
          <span role="status" data-what="going">{B.going(startDay.at, startDay.asked.length)}</span>
          <button data-control="quiet" data-do="stop" onclick={() => startDay.stop()}>{B.stop}</button>
        {:else}
          <button data-control="main" data-do="start" disabled={!startDay.chosen.length} onclick={start}>{B.start}</button>
          <span class="soft" data-what="chosen">{B.chosen(startDay.chosen.length)}</span>
          {#if startDay.asked.length}<span class="soft" role="status" data-what="done">{B.done(startDay.started, startDay.asked.length)}</span>{/if}
        {/if}
      </div>
    </footer>
  {/if}
</section>

<style>
  .start {
    height: 100%;
    display: flex;
    flex-direction: column;
    max-width: 1080px;
    margin: 0 auto;
  }
  header,
  footer {
    flex: none;
    display: grid;
    justify-items: start;
    gap: 6px;
    padding: 12px 24px;
  }
  header {
    padding-top: 24px;
    border-bottom: 1px solid var(--line);
  }
  footer {
    border-top: 1px solid var(--line);
  }
  dl {
    display: flex;
    flex-wrap: wrap;
    gap: 2px 20px;
    margin: 0;
  }
  dl div {
    gap: 0 6px;
  }
  dt {
    font-weight: 600;
  }
  dd {
    margin: 0;
    color: var(--soft);
  }
  footer > div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
  }
  h1,
  h2,
  p {
    margin: 0;
  }
  h1 {
    font-size: 24px;
    font-weight: 600;
  }
  h2 {
    font-size: 16px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .all {
    flex: 1;
    min-height: 0;
    display: grid;
    align-content: start;
    gap: 14px;
    padding: 16px 24px;
    overflow: auto;
  }
  ul {
    margin: 6px 0 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 12px;
    padding: 6px 12px;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  .who,
  .what {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .who {
    flex: 1 1 200px;
  }
  .what {
    flex: 2 1 280px;
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--control-space);
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    padding: 5px 8px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-small-corner);
    background: var(--field);
    color: var(--on-field, inherit);
    font: inherit;
    resize: vertical;
  }
  .soft {
    color: var(--soft);
    font-size: 13px;
  }
  .bad {
    color: var(--bad);
  }
</style>
