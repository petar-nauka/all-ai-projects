<!-- „Табло“, in the place of the editor: what the lead session wrote in tablo.json, one task at a time, and beside it
  what the program sees by itself. What stands in the file is words: nothing in it is run, and it allows nothing. -->
<script lang="ts">
  import { SessionMark } from "desk-overview-panel";
  import { untrack } from "svelte";
  import Sign from "../../../../theme/signs/Sign.svelte";
  import type { Project } from "../desk";
  import { ideas } from "../ideas.svelte";
  import { stateOf } from "../marks";
  import { room } from "../room.svelte";
  import { dayWords, front, type Gap, hourWords, inLine, isNow, isSaid, old, placed, shown, timeOf } from "./board";
  import { AGAIN, boards, faultWords, leadOf } from "./boards.svelte";
  import BoardGoing from "./BoardGoing.svelte";
  import BoardTask from "./BoardTask.svelte";
  import { opens, openFrom } from "./open";
  import { T } from "./words";

  let { project, newIdea }: { project: Project; newIdea: (project: number) => void } = $props();

  const id = untrack(() => project.id);
  const on = $derived(boards.on.has(id));
  const seen = $derived(boards.seen.get(id));
  const found = $derived(seen?.last);
  const board = $derived(found?.board);
  /** The new one cannot be read, and the one before it stands here. */
  const stays = $derived(!!found && !seen?.told?.found);
  const lead = $derived(leadOf(project));
  const who = $derived(stays ? null : (lead?.name ?? null));

  let now = $state(Date.now());
  let problem = $state("");
  // Only while it is on the page: a board that nobody sees is read after the turns of its sessions.
  $effect(() => {
    if (!on) return;
    const again = () => {
      now = Date.now();
      if (!document.hidden) boards.glance(id);
    };
    untrack(again);
    const clock = setInterval(again, AGAIN);
    return () => clearInterval(clock);
  });

  const all = $derived(board ? placed(board) : []);
  const said = $derived(boards.saidOf(id));
  const today = $derived(all.filter(isNow));
  const open = $derived(today.filter((one) => !isSaid(said, one)));
  /** The one that stands large now. */
  let held = $state<string | null>(null);
  const one = $derived(front(all, said, boards.passed.get(id) ?? new Set(), boards.chosen.get(id) ?? null, held));
  $effect(() => void (held = one?.key ?? null));
  const rest = $derived(all.filter((other) => other !== one));
  const going = $derived(boards.going.filter((one) => one.project === id));
  const title = (task: string) => board?.tasks.find((one) => one.id === task)?.title;

  const checked = $derived.by(() => {
    if (!board || !found) return "";
    const at = timeOf(board.updated);
    return at === null ? T.notChecked : T.checked(hourWords(at, now));
  });
  const aged = $derived(found && !stays ? old(found, boards.turns.get(id) ?? 0, now) : null);
  const gapWords = (gap: Gap) => T.gapOf(gap.field, shown(gap.of));
  const gaps = $derived((found?.gaps ?? []).filter((gap) => gap.needed));
  const seenIdeas = $derived(ideas.groups([project], id)[0]?.rows ?? []);

  /** Into the field of the session, where he reads it and sends it himself: names from the file may stand in it. */
  async function ask(text: string) {
    problem = "";
    if (!lead) return void (problem = T.why.nobody);
    try {
      await room.hand(project, lead, text, () => true);
    } catch (e) {
      problem = e instanceof Error ? e.message : String(e);
    }
  }
  const openIt = async (to: string) => void (problem = await openFrom(id, to));
  const words = (key: string) => `${id} ${key}`;
</script>

{#snippet row(left: string, right = "", under = "", to = "")}
  <li>
    <span>{#if to && opens(to)}<button data-link title={opens(to)} onclick={() => openIt(to)}>{left}</button>{:else}{left}{/if}{#if under}<small>{under}</small>{/if}</span>
    {#if right}<small>{right}</small>{/if}
  </li>
{/snippet}

<div class="board-place" tabindex="-1">
  {#if boards.problem}<p class="note bad" role="alert">{boards.problem}</p>{/if}
  {#if !on}
    {#if boards.ready}
      <section class="first" data-what="off">
        <h2>{T.off}</h2>
        <p>{T.offSays}</p>
        <p class="act"><button data-control="main" data-do="on" onclick={() => void boards.turn(id, true)}>{T.turnOn}</button></p>
      </section>
    {/if}
  {:else}
    <header>
      <p class="soft">
        {#if lead}<Sign name="lead" size={12} /> „{lead.name}“{/if}
        {#if checked}<span>{checked}</span>{/if}
      </p>
      <button data-control="quiet" data-do="off" title={T.offHint} onclick={() => void boards.turn(id, false)}>{T.turnOff}</button>
    </header>
    {#if problem}<p class="note bad" role="alert">{problem}</p>{/if}
    {#each going as one (one.id)}<BoardGoing {one} />{/each}

    {#if seen?.told?.fault}
      {const fault = $derived(seen.told.fault)}
      <div class="note" data-what="unreadable">
        <p>{stays ? T.before(found?.written ? hourWords(found.written, now) : "") : fault.kind === "own" ? T.faults.own : T.unreadable(faultWords(fault))}{#if stays}{" "}{T.unreadable(faultWords(fault))}{/if}</p>
        {#if lead && !["own", "gone", "busy"].includes(fault.kind)}<button data-control="quiet" data-do="repair" onclick={() => ask(T.repairText(faultWords(fault)))}>{T.tell(lead.name)}</button>{/if}
      </div>
    {:else if seen?.told && !found}
      <section class="first" data-what="none">
        <h2>{T.none}</h2>
        <p>{lead ? T.noneSays(lead.name) : T.why.nobody}</p>
        <p class="soft">{T.newSession}</p>
        {#if lead}<p class="act"><button data-control="main" data-do="ask-board" onclick={() => ask(T.request)}>{T.askFor}</button></p>{/if}
      </section>
    {/if}

    {#if board && found}
      {#if aged}
        <div class="note" data-what="old">
          <p>{aged === "turns" && lead ? T.oldTurns(lead.name) : T.oldDays}</p>
          {#if lead}<button data-control="quiet" data-do="renew" onclick={() => ask(T.renewText)}>{T.renew}</button>{/if}
        </div>
      {/if}
      {#if gaps.length}
        {const names = $derived(gaps.slice(0, 3).map(gapWords).join(", "))}
        <div class="note" data-what="gaps">
          <p>{T.gaps(names, Math.max(0, gaps.length - 3))}</p>
          {#if lead}<button data-control="quiet" data-do="repair" onclick={() => ask(T.repairText(T.gapText(names)))}>{T.tell(lead.name)}</button>{/if}
        </div>
      {/if}
      <div class="state">
        <div>
          <p class="big">{shown(board.headline)}</p>
          <p class="soft">{shown(board.lead)}</p>
        </div>
        {#if board.health.text}
          <div data-health={board.health.state === "bad" ? "bad" : "ok"}>
            {#if board.health.state === "bad"}<b class="bad">{T.bad}</b>{/if}
            <b>{shown(board.health.text)}</b>
            <p class="soft">{shown(board.health.proof)} {seen?.told?.ours ? T.byWords : T.byFile}</p>
          </div>
        {/if}
      </div>
      {#if found.page}<p class="soft">{T.page(hourWords(found.page, now))}</p>{/if}
    {/if}

    {const live = $derived(project.sessions.filter((s) => !s.closed && stateOf(s.id)))}
    {#if live.length}
      <div class="live">
        <span class="soft">{T.now}</span>
        {#each live as s (s.id)}
          <span>{s.name} <SessionMark session={s.id} />{#if stateOf(s.id) === "waits"}<button data-control="quiet" data-do="open-session" aria-label={`${T.open}: ${s.name}`} onclick={() => room.go({ project: id, session: s.id, task: null })}>{T.open}</button>{/if}</span>
        {/each}
      </div>
    {/if}

    {#if board}
      {#if one}
        {#if isNow(one)}<p class="count">{T.count(today.indexOf(one) + 1, today.length)}</p>{/if}
        <!-- Another task is another card: no button of the last one stays under his hand. -->
        {#key one.key}<BoardTask
          {board}
          {one}
          said={isSaid(said, one) ? said.get(one.key) : undefined}
          {who}
          words={boards.words.get(words(one.key)) ?? ""}
          write={(text) => void boards.words.set(words(one.key), text)}
          press={(what) => boards.press(project, one, what)}
          pass={isNow(one) && open.some((other) => other !== one) ? () => boards.pass(id, one.key, all) : undefined}
          read={(file) => void boards.readFar(id, file)}
          open={openIt}
        />{/key}
        {#if !who && !stays}<p class="note">{T.why.nobody}</p>{/if}
      {:else}
        <p class="big" data-what="nothing">{today.length ? T.allSaid : T.nothingNow}</p>
      {/if}

      {#if rest.length}
        <section aria-label={T.others}>
          <ul class="list">
            {#each rest as other (other.key)}
              {const task = $derived(other.task)}
              <li>
                <span>
                  <small>{T.when[isNow(other) ? "now" : task.when === "week" ? "week" : "later"]}{#if isSaid(said, other)} · <span class="good">{T.said[said.get(other.key)!.what](hourWords(said.get(other.key)!.at, now))}</span>{/if}</small>
                  <button data-link data-do="bring" onclick={() => void boards.chosen.set(id, other.key)}>{inLine(task.title)}</button>
                  {#if task.stale}<small>{T.stale(dayWords(task.stale))}</small>{/if}
                </span>
                <small>{task.due ? T.due(dayWords(task.due)) : shown(task.effort)}</small>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
      {#if board.done.length}
        <section>
          <h3>{T.ready}</h3>
          <ul class="list">{#each board.done as one, i (i)}{@render row(shown(one.what), "", [shown(one.effect), dayWords(one.when), shown(one.seen)].filter(Boolean).join(" · "), one.source)}{/each}</ul>
        </section>
      {/if}
      {#if board.next.length}
        <section>
          <h3>{T.coming}</h3>
          <ul class="list">{#each board.next as one, i (i)}{@render row(shown(one.what), one.when ? dayWords(one.when) : "", title(one.needs) ? T.afterTask(shown(title(one.needs)!)) : "")}{/each}</ul>
        </section>
      {/if}
      {#if board.auto.length}
        <section>
          <h3>{T.alone}</h3>
          <ul class="list">{#each board.auto as one, i (i)}{@render row(shown(one.what), dayWords(one.when), one.state === "bad" ? T.stopped : "")}{/each}</ul>
        </section>
      {/if}
      <section>
        <h3>{T.ideas}</h3>
        {#if seenIdeas.length}<ul class="list">{#each seenIdeas.slice(0, 5) as idea (idea.key)}{@render row(shown(idea.text))}{/each}</ul>{/if}
        <p class="act">
          <button data-control="quiet" data-do="new-idea" onclick={() => newIdea(id)}>{T.newIdea}</button>
          {#if seenIdeas.length}<button data-control="quiet" data-do="ideas" onclick={() => room.toIdeas(id)}>{T.allIdeas}</button>{/if}
        </p>
      </section>
      {#if board.links.length}
        <section>
          <h3>{T.links}</h3>
          <ul class="list">{#each board.links as { t, href }, i (i)}{@render row(shown(t), "", shown(href), href)}{/each}</ul>
        </section>
      {/if}
      {#if board.words.length}
        <details>
          <summary>{T.words}</summary>
          <dl>{#each board.words as { w, m }, i (i)}<dt>{shown(w)}</dt><dd>{shown(m)}</dd>{/each}</dl>
        </details>
      {/if}
    {/if}
  {/if}
</div>

<style>
  .board-place {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: 13px;
    padding: 10px 16px 16px;
    background: var(--page);
    container-type: inline-size;
    outline: none;
  }
  .board-place > :global(*) {
    flex: none;
  }
  p,
  h2,
  h3,
  ul,
  dl {
    margin: 0;
    overflow-wrap: anywhere;
  }
  header,
  header p,
  .act,
  .live,
  .live > span {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
  }
  header {
    justify-content: space-between;
  }
  h2,
  .big {
    font-size: 17px;
    font-weight: 600;
    line-height: 1.35;
  }
  h3 {
    margin-bottom: 6px;
    font-size: 14px;
    font-weight: 600;
  }
  .soft,
  small {
    font-size: 13px;
    color: var(--soft);
  }
  .good {
    color: var(--good);
  }
  .bad {
    color: var(--bad);
  }
  .first {
    display: grid;
    gap: 10px;
    padding: 16px 20px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .note {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 6px 12px;
    padding: 7px 12px;
    border-inline-start: 4px solid var(--wait);
    border-radius: var(--f-small-corner);
    background: var(--card);
  }
  .note p {
    flex: 1 1 260px;
  }
  .state {
    display: grid;
    gap: 6px 24px;
  }
  @container (min-width: 560px) {
    .state {
      grid-template-columns: minmax(0, 1fr) minmax(0, 250px);
    }
  }
  .live {
    padding: 5px 12px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    font-size: 13px;
  }
  .count {
    font-weight: 600;
  }
  .list {
    padding: 4px 12px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
    list-style: none;
  }
  .list > :global(li) {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 5px 0;
  }
  .list > :global(li + li) {
    border-top: 1px solid var(--line);
  }
  li > span {
    display: grid;
    justify-items: start;
    min-width: 0;
  }
  li > small {
    flex: none;
    max-width: 40%;
    text-align: end;
  }
  [data-link] {
    padding: 0;
    border: 0;
    border-radius: 2px;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  [data-link]:hover {
    color: var(--accent);
    text-decoration: underline;
  }
  summary {
    font-size: 13px;
    cursor: pointer;
  }
  dt {
    margin-top: 6px;
    font-weight: 600;
  }
  dd {
    margin: 0;
    color: var(--soft);
  }
</style>
