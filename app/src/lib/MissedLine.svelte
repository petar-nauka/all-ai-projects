<!-- „Какво изпуснах?“, one line under the sessions of a project after an hour away. Only numbers, and each
  opens its place; with more than one session it opens their names first. -->
<script lang="ts">
  import Sign from "../../../theme/signs/Sign.svelte";
  import { bySession, failedChecks, type Kind, type Missed, momentWords, type OfSession, tells } from "./missed";
  import { W } from "./words";

  type Props = {
    line: Missed;
    /** Those that wait for the user now, with the hour since when. */
    waits: { session: number; since: number | null }[];
    /** Nothing for a session that is closed or gone: it cannot be opened. */
    nameOf: (session: number) => string | null;
    toSession: (session: number) => void;
    toTasks: () => void;
    toFiles: () => void;
    /** „Върни ме там“: the name of the place where they did something last. */
    last?: { name: string; go: () => void };
    drop: () => void;
  };
  let { line, waits, nameOf, toSession, toTasks, toFiles, last, drop }: Props = $props();

  const M = W.missed;
  const KINDS: Kind[] = ["turns", "failedTurns", "broken"];
  let open = $state<Kind | "waits" | null>(null);

  const turns = $derived(Object.fromEntries(KINDS.map((kind) => [kind, bySession(line, kind)])) as Record<Kind, OfSession[]>);
  const waiting = $derived(waits.map(({ session, since }) => ({ session, turns: 0, last: since ?? 0 })));
  const sum = (all: OfSession[]) => all.reduce((sum, one) => sum + one.turns, 0);
  const listed = $derived(open === "waits" ? waiting : open ? turns[open] : []);
  const shown = $derived(tells(line, waits.map((one) => one.since)));

  function press(kind: Kind | "waits", all: OfSession[]) {
    const [one, more] = all;
    if (one && !more && nameOf(one.session) !== null) return toSession(one.session);
    open = open === kind ? null : kind;
  }
</script>

{#snippet sessions(kind: Kind | "waits", all: OfSession[], words: string)}
  {#if all.length}
    <button data-control="quiet" data-missed={kind} aria-expanded={all.length > 1 ? open === kind : undefined} onclick={() => press(kind, all)}>{words}</button>
  {/if}
{/snippet}

{#if shown}
  <section class="missed" aria-label={M.name} data-what="missed">
    <div>
      <span role="status">{M.hours(momentWords(line.since), momentWords(line.to))}</span>
      {@render sessions("waits", waiting, M.waits(waiting.length))}
      {#if line.failed.length}<button data-control="quiet" data-missed="failedTasks" onclick={toTasks}>{M.failedTasks(line.failed.length)}</button>{/if}
      {#if failedChecks(line).length}<button data-control="quiet" data-missed="checks" onclick={toTasks}>{M.failedChecks(failedChecks(line).length)}</button>{/if}
      {@render sessions("failedTurns", turns.failedTurns, M.failedTurns(sum(turns.failedTurns)))}
      {@render sessions("broken", turns.broken, M.broken(sum(turns.broken)))}
      {#if line.done.length}<button data-control="quiet" data-missed="done" onclick={toTasks}>{M.done(line.done.length)}</button>{/if}
      {@render sessions("turns", turns.turns, line.whole ? M.turns(sum(turns.turns)) : M.atLeast(M.turns(sum(turns.turns))))}
      {#if line.files?.files}<button data-control="quiet" data-missed="files" onclick={toFiles}>{line.files.more ? M.atLeast(M.files(line.files.files)) : M.files(line.files.files)}</button>{/if}
      {#if line.files?.commits}<button data-control="quiet" data-missed="commits" onclick={toFiles}>{M.commits(line.files.commits)}</button>{/if}
      {#if !line.whole && !turns.turns.length}<span class="soft">{M.notRecorded}</span>{/if}
      {#if last}<button class="back" data-control="quiet" data-do="back-there" title={M.backTo(last.name)} onclick={last.go}>{M.back}</button>{/if}
      <button class="off" data-control="sign" data-do="missed-off" aria-label={M.off} title={M.off} onclick={drop}><Sign name="close" /></button>
    </div>
    {#if listed.length}
      <ul>
        {#each listed as { session, turns, last } (session)}
          <li>
            {#if nameOf(session) === null}<span class="soft">{M.gone}</span>{:else}<button data-control="quiet" data-session={session} onclick={() => toSession(session)}>{nameOf(session)}</button>{/if}
            <span class="soft">{turns ? M.last(turns, momentWords(last)) : last ? M.since(momentWords(last)) : ""}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}

<style>
  .missed {
    padding: 4px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
  }
  div,
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px var(--control-space);
  }
  .back,
  .off:not(.back + .off) {
    margin-left: auto;
  }
  ul {
    max-height: 30vh;
    margin: 2px 0 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }
  .soft {
    color: var(--soft);
  }
</style>
