<!-- „Край на деня“, the second part of „Денят“: whether each session has written down where it is, and the way to its record. Nothing goes to a
  session before the press at the bottom, which stays in sight however long the list is. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { W as D } from "../../../../panels/day/src/words.ts";
  import DayParts from "../DayParts.svelte";
  import { accountName } from "../desk";
  import { openIdeasFile as openFile } from "../ideas.svelte";
  import { M } from "../messages/words";
  import { room } from "../room.svelte";
  import { kindWords, ofToday, rests } from "./ending";
  import { ending, type Row } from "./ending.svelte";
  import { E } from "./words";

  let { back }: { back: { words: string; go: () => void } } = $props();

  const S = M.several;
  const { sending } = ending;
  let problem = $state("");
  onMount(() => ending.begin());

  const projects = $derived([...new Map(ending.rows.map(({ project }) => [project.id, project])).values()]);

  function words({ session, record, kind, works }: Row): string {
    if (kind !== "asked") return kindWords(kind, record, works);
    const now = sending.steps.get(session.id);
    return !now ? "" : now.step === "not" ? S.not(now.why ?? "") : S.steps[now.step];
  }
  /** What a press would do in it, where that is not simply to send. */
  function does({ session, kind }: Row): string {
    if (rests(kind) || ending.going(session)) return "";
    const way = sending.way(session);
    if (sending.asks(session)) return S.steps.asks;
    if (way.how === "no") return way.why === "occupied" ? M.why.occupied : "";
    return way.how === "send" ? "" : way.how === "put" ? S.yours : M.how[way.how];
  }
  const noTick = ({ session }: Row) => ending.going(session) || sending.way(session).how === "no" || sending.asks(session);
  function send() {
    problem = sending.fault();
    if (!problem) sending.send();
  }
</script>

{#snippet item(row: Row)}
  {const session = $derived(row.session)}
  {const files = $derived((row.record?.files ?? []).filter((file) => file.inside))}
  <li data-session={session.id} data-kind={row.kind}>
    <input
      type="checkbox"
      aria-label={E.ask(session.name)}
      checked={sending.ticked(session)}
      disabled={noTick(row)}
      onchange={(e) => sending.tick(session, e.currentTarget.checked)}
    />
    <span class="who">
      {session.name}
      <span class="soft">{session.program} · {accountName(room.profileLabel(session.profile))}</span>
      {#if room.pays(session)}<strong>{S.pays}</strong>{/if}
    </span>
    <span class="what">{words(row)}{#if does(row)}{" "}<span class="soft">{does(row)}</span>{/if}</span>
    <span class="ways">
      {#each row.kind === "asked" ? [] : files as { path } (path)}
        <button data-control="quiet" data-do="open-record" aria-label={E.openFile(path)} title={path} onclick={() => void openFile(row.project.id, path)}>
          {files.length > 1 ? path.split("/").at(-1) : E.openRecord}
        </button>
      {/each}
      <!-- A closed one is opened from „Затворени“ in its project. -->
      {#if !session.closed}<button data-control="quiet" data-do="open-session" aria-label={`${E.openSession}: ${session.name}`} onclick={() => room.go({ project: row.project.id, session: session.id, task: null })}>{E.openSession}</button>{/if}
    </span>
  </li>
{/snippet}

<section class="ending" aria-label={E.page}>
  <header>
    <button class="back" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{D.page}</h1>
    <DayParts />
    <p>{E.about}</p>
    {#if ending.rows.length}<p role="status" data-what="count"><strong>{E.count(ending.found, ending.rows.length)}</strong></p>{/if}
    {#if ending.problem}<p class="bad" role="alert" data-what="not-read">{E.notRead(ending.problem)}</p>{/if}
  </header>

  <div class="all">
    {#each projects as project (project.id)}
      {const own = $derived(ending.rows.filter((row) => row.project.id === project.id))}
      {const off = $derived(own.filter(({ kind }) => rests(kind)))}
      <section data-project={project.id}>
        <h2>{project.name}</h2>
        {#if own.length > off.length}
          <ul>
            {#each own as row (row.session.id)}{#if !rests(row.kind)}{@render item(row)}{/if}{/each}
          </ul>
        {/if}
        {#if off.length}
          <!-- They can only be looked at, so they do not hide those that can be asked. -->
          <details data-what="off" open={off.some(({ record }) => ofToday(record))}>
            <summary>{E.offMany(off.length)}</summary>
            <ul>
              {#each off as row (row.session.id)}{@render item(row)}{/each}
            </ul>
          </details>
        {/if}
      </section>
    {:else}
      <p data-what="empty">{E.empty}</p>
    {/each}
  </div>

  {#if projects.length}
    <footer>
      <p class="soft">{E.foundMeans}</p>
      <details>
        <summary>{E.change}</summary>
        <textarea rows="4" aria-label={E.text} data-field="text" bind:value={sending.text}></textarea>
      </details>
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
      <div>
        <button data-control="main" data-do="send" disabled={!sending.chosen.length} onclick={send}>{S.send(sending.chosen.length)}</button>
        <span class="soft">{S.costs}</span>
      </div>
    </footer>
  {/if}
</section>

<style>
  .ending {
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
  footer div {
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
    /* Room for both buttons, so that what is said stands in one column. */
    min-width: 230px;
    gap: var(--control-space);
  }
  details {
    width: 100%;
  }
  .all details {
    margin-top: 6px;
  }
  summary {
    width: fit-content;
    min-height: 24px;
    cursor: pointer;
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    margin-top: 6px;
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
