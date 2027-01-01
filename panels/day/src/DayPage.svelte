<!-- The page „Денят“: what the sessions did on a day, by project. It makes nothing and sends nothing; a
  text goes only into the field of a session, at his press. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { type DayDesk, dayText, type Git, gitWords, MOVES, type Names, recordWords, type Session, sessionWords } from "./day.svelte.ts";
  import Story, { type Taker } from "./Story.svelte";
  import { dateWords, longWords, W } from "./words.ts";

  type Props = {
    day: DayDesk;
    names: Names;
    back: { words: string; go: () => void };
    /** How many wait for him now, in all projects. */
    waiting: number;
    see: () => void;
    openSession: (project: number, session: number) => void;
    openTask: (project: number, session: number, task: number) => void;
    openChanges: (project: number) => void;
    /** The running sessions that can take a text. */
    takers: () => Taker[];
    /** Puts the text in the field of the session and shows it. Throws why not. */
    give: (session: string, text: string) => Promise<void>;
    copy: (text: string) => Promise<void>;
    /** To „Край на деня“, whether each session has written down where it is. */
    ending: () => void;
  };
  let { day: desk, names, back, waiting, see, openSession, openTask, openChanges, takers, give, copy, ending }: Props = $props();

  const day = $derived(desk.day);
  let story = $state(false);
  let sure = $state(false);
  let said = $state("");

  const seen = () => document.visibilityState === "visible";
  /** The numbers of today move on; Git is asked only for what is new on the page. */
  async function look() {
    if (seen() && desk.isToday && (await desk.look())) await desk.ask();
  }
  onMount(() => {
    // Hidden from the beginning, it is asked when it is seen.
    if (seen()) void desk.begin();
    const timer = setInterval(() => void look(), MOVES);
    return () => (clearInterval(timer), desk.end());
  });
  const turned = () => {
    if (!seen()) return desk.rest();
    if (!desk.day) return void desk.begin();
    void look();
  };

  const go = (days: number) => ((said = ""), void desk.go(days));
  const copied = () =>
    copy(dayText(desk, names, waiting)).then(
      () => (said = W.copied),
      () => (said = W.notCopied),
    );
  const record = async (on: boolean) => (said = (await desk.record(on)) ? "" : W.notDone);
  async function erase() {
    sure = false;
    said = (await desk.erase()) ? W.erased : W.notDone;
  }
</script>

<svelte:document onvisibilitychange={turned} />

{#snippet did(project: number, one: Session, known: ReturnType<Names["session"]>)}
  <li data-session={one.session}>
    <span class="who">
      {#if known && !known.closed}
        <button data-control="quiet" data-do="session" onclick={() => openSession(project, one.session)}>{known.name}</button>
      {:else}<span class="soft">{known?.name ?? W.noSession}</span>{/if}
      {#if known}<span class="soft">{[known.about, known.closed && W.shut].filter(Boolean).join(" · ")}</span>{/if}
    </span>
    <span class="what">{sessionWords(one, desk.isToday)}</span>
  </li>
{/snippet}

{#snippet ofGit(project: number, git: Git | undefined)}
  {#if git}
    <li data-what="git" data-git={typeof git === "string" ? git : "seen"}>
      <span class="soft what">{gitWords(git, desk.isToday)}</span>
      {#if typeof git !== "string" && desk.isToday && names.project(project)}
        <button data-control="quiet" data-do="changes" onclick={() => openChanges(project)}>{W.changes}</button>
      {/if}
    </li>
  {/if}
{/snippet}

<section class="day" aria-label={W.page}>
  <header>
    <button class="back" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button>
    <h1>{W.page}</h1>
    <button data-control="quiet" data-do="earlier" aria-label={W.earlier} title={W.earlier} disabled={!desk.earlier} onclick={() => go(-1)}>◂</button>
    <strong data-date={day?.date}>{day ? `${desk.isToday ? `${W.today}, ` : ""}${dateWords(day.date)}` : W.today}</strong>
    <button data-control="quiet" data-do="later" aria-label={W.later} title={W.later} disabled={!desk.later} onclick={() => go(1)}>▸</button>
    <span class="gap"></span>
    <button data-control="quiet" data-do="again" onclick={() => ((said = ""), void desk.load())}>{W.again}</button>
    <button data-control="quiet" data-do="copy" disabled={!day} onclick={copied}>{W.copy}</button>
    <button data-control="quiet" data-do="story" disabled={!day} onclick={() => ((story = true), (said = ""))}>{W.story}</button>
    {#if desk.isToday}<button data-control="quiet" data-do="ending" onclick={ending}>{W.ending}</button>{/if}
  </header>

  <div class="all">
    <p role="status" data-said>{said}</p>
    {#if desk.unread}
      <p class="bad" role="alert" data-what="not-read">{W.notRead}</p>
    {:else if day}
      <div class="soft" data-what="record">
        {#if !day.on}<p data-off>{W.recordOff}</p>{/if}
        {#if day.on && day.trouble}<p class="bad" role="alert" data-what="not-written">{W.notWritten}</p>{/if}
        {#each recordWords(day.counted) as line, at (at)}<p>{line}</p>{/each}
        <p data-what="whose">{W.whose}</p>
      </div>
      {#if desk.isToday && waiting}
        <p class="waits" data-what="waiting"><strong>{W.waiting(waiting)}</strong> <button data-control="quiet" data-do="see" onclick={see}>{W.see}</button></p>
      {/if}
      {#each desk.projects as { id, works, sessions, accepted } (id)}
        <section data-project={id}>
          <div class="head">
            <h2>{names.project(id) ?? W.noProject}</h2>
            {#if works}<span class="soft" data-what="project">{W.atLeastOne(longWords(works))}</span>{/if}
          </div>
          <ul>
            {#each sessions as one (one.session)}{@render did(id, one, names.session(one.session))}{/each}
            {#if accepted.length}
              <li data-what="accepted">
                <span class="who">{W.accepted}</span>
                <span class="what">
                  {#each accepted as { number, session, name } (number)}
                    {#if names.project(id)}
                      <button data-control="quiet" data-task={number} onclick={() => openTask(id, session, number)}>{W.task(number, name)}</button>
                    {:else}<span>{W.task(number, name)}</span>{/if}
                  {/each}
                </span>
              </li>
            {/if}
            {@render ofGit(id, desk.git.get(id))}
          </ul>
        </section>
      {:else}
        <p data-what="empty">{W.empty}</p>
      {/each}
    {/if}
    <footer class="soft">
      <p>{W.kept}</p>
      {#if day}
        <button data-control="quiet" data-do={day.on ? "record-off" : "record-on"} onclick={() => record(!day.on)}>{day.on ? W.switchOff : W.switchOn}</button>
      {/if}
      {#if sure}
        <span class="sure" role="alert">
          {W.eraseSure}
          <button data-control="main" data-do="erase-yes" onclick={erase}>{W.eraseYes}</button>
          <button data-control="quiet" data-do="erase-no" onclick={() => (sure = false)}>{W.cancel}</button>
        </span>
      {:else}<button data-control="quiet" data-do="erase" onclick={() => ((sure = true), (said = ""))}>{W.erase}</button>{/if}
    </footer>
  </div>
</section>

{#if story}<Story {desk} {names} {waiting} takers={takers()} {give} close={() => (story = false)} />{/if}

<style>
  .day {
    height: 100%;
    display: flex;
    flex-direction: column;
    max-width: 1080px;
    margin: 0 auto;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px var(--control-space);
    padding: 24px 24px 8px;
    border-bottom: 1px solid var(--line);
  }
  .back,
  h1 {
    flex-basis: 100%;
  }
  .back {
    text-align: left;
  }
  h1 {
    margin: 8px 0 4px;
    font-size: 24px;
    font-weight: 600;
  }
  .gap {
    flex: 1;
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
  p,
  h2 {
    margin: 0;
  }
  [data-said]:empty {
    display: none;
  }
  .head,
  .waits,
  footer,
  .sure {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
  }
  h2 {
    font-size: 16px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  ul {
    margin: 6px 0 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--line);
    border-radius: var(--f-day-note, 8px);
    background: var(--card);
  }
  ul:empty {
    display: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px 14px;
    padding: 8px 12px;
  }
  li + li {
    border-top: 1px solid var(--line);
  }
  .who {
    flex: 1 1 240px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .what {
    flex: 2 1 320px;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  footer {
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  footer p {
    flex-basis: 100%;
  }
  .soft {
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
</style>
