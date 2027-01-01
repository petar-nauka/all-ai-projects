<!-- The page „MCP сървъри“: what a new session gets beside its own tools. Nothing is kept before he has seen the
  whole line of it and said „Да“, and nothing here is started. -->
<script lang="ts">
  import { onMount } from "svelte";
  import * as bridge from "./serverBridge";
  import type { RunningServer, Server, ServerDraft, ServerLook, Servers } from "./serverBridge";
  import ServerForm from "./ServerForm.svelte";
  import ServerSeen from "./ServerSeen.svelte";
  import { clientWords, emptyDraft, hour, projectWords, S, standing, troubleWords } from "./serverWords";

  let { back }: { back: { words: string; go: () => void } } = $props();

  let page = $state.raw<Servers>();
  let trouble = $state(false);
  let news = $state("");
  /** The one that he writes or reads now. `number`: null for a new one. `look`: he reads. */
  let open = $state.raw<{ number: number | null; draft: ServerDraft; look?: ServerLook; again?: boolean }>();
  let leaving = $state.raw<Server>();
  let problem = $state("");
  let busy = $state(false);
  let running = $state.raw<RunningServer[]>([]);
  /** His second „да“, only for what stands before him now. */
  let sure = $state(false);
  const runs = (number: number | null) => running.filter((one) => one.server === number).length;
  const needsSure = $derived(!!open?.look && (open.draft.inProject || open.look.inAProject) && !!open.draft.key);

  let asked = 0;
  async function load() {
    const mine = ++asked;
    const now = await bridge.servers().catch(() => undefined);
    if (mine === asked) [page, trouble] = [now ?? page, !now];
  }
  /** They start and end with the sessions, and no page is told of it. */
  const EVERY = 2000;
  const seeRunning = async () => void (running = await bridge.runningServers().catch(() => running));
  onMount(() => {
    void load();
    void seeRunning();
    const again = setInterval(() => document.hidden || void seeRunning(), EVERY);
    return () => clearInterval(again);
  });

  const quiet = () => ([news, problem] = ["", ""]);
  function change(number: number | null, draft: ServerDraft) {
    quiet();
    leaving = undefined;
    open = { number, draft };
  }
  /** One press at a time: a second „Да“ would be for another answer. */
  async function once(what: () => Promise<void>) {
    if (busy) return;
    busy = true;
    problem = "";
    await what().catch((why) => (problem = troubleWords(why)));
    busy = false;
  }
  const look = (number: number | null, draft: ServerDraft, again = false) =>
    once(async () => {
      sure = false;
      open = { number, draft, look: await bridge.lookAtServer(number, draft), again };
    });
  /** Of one in the list that has changed. When it cannot be shown, the form says why. */
  function lookAgain({ number, server }: Server) {
    change(number, server);
    void look(number, server, true);
  }
  const yes = () =>
    once(async () => {
      if (!open?.look) return;
      const { number, draft, look } = open;
      try {
        await bridge.keepServer(number, draft, look.print, sure);
      } catch (why) {
        // What he has read is not true any more, so the button for it goes away.
        open = { number, draft };
        throw why;
      }
      // First: a list that grows under his hand would take „Добави сървър“ away from it.
      await Promise.all([load(), seeRunning()]);
      open = undefined;
      news = S.kept(draft.name.trim());
    });
  const remove = (one: Server) =>
    once(async () => {
      await bridge.removeServer(one.number);
      await Promise.all([load(), seeRunning()]);
      if (leaving === one) leaving = undefined;
      news = S.removed(one.server.name);
    });
  const stop = (one: RunningServer) =>
    once(async () => {
      if (await bridge.stopServer(one.number)) news = S.stopped(one.name, one.sessionName);
      await seeRunning();
    });
  /** Where the page is drawn anew the keyboard goes to what it is about. */
  const first = (node: HTMLElement) => node.focus();
</script>

<section class="servers" aria-label={S.page}>
  <header>
    <div class="ways"><button type="button" data-control="quiet" data-do="back" onclick={back.go}>{back.words}</button></div>
    <h1>{S.page}</h1>
    <p>{S.what} {S.whose}</p>
    <p class="soft">{S.when}</p>
  </header>

  <div class="all">
    <p class="soft" role="status" data-news>{news}</p>
    {#if trouble}
      <div class="sheet" role="alert" data-trouble>
        <p class="bad">{S.notRead}</p>
        <button type="button" data-control="quiet" data-do="retry" onclick={() => void load()}>{S.retry}</button>
      </div>
    {/if}
    {#if !page}
      {#if !trouble}<p class="soft">{S.loading}</p>{/if}
    {:else if open}
      <div class="sheet" data-open={open.look ? "look" : "form"}>
        {#if open.look}
          <h2 tabindex="-1" {@attach first}>{S.lookTitle(open.draft.name.trim())}</h2>
          {#if open.again}<p class="strong" data-again>{S.again}</p>{/if}
          <ServerSeen draft={open.draft} look={open.look} {page} bind:sure />
          {#if runs(open.number)}<p class="strong" data-will-stop>{S.willStop(runs(open.number))}</p>{/if}
          {#if problem}<p class="bad" role="alert" data-problem>{problem}</p>{/if}
          <div class="ways">
            <button type="button" data-control="main" data-do="yes" disabled={busy || (needsSure && !sure)} onclick={() => void yes()}>{S.yes}</button>
            <button type="button" data-control="quiet" data-do="to-form" disabled={busy} onclick={() => change(open!.number, open!.draft)}>{S.back}</button>
          </div>
        {:else}
          <h2 tabindex="-1" {@attach first}>{open.number === null ? S.newTitle : S.changeTitle(open.draft.name)}</h2>
          {#key open}
            <ServerForm {page} draft={open.draft} isNew={open.number === null} {busy} {problem} next={(draft) => void look(open!.number, draft)} close={() => ((open = undefined), quiet())} />
          {/key}
        {/if}
      </div>
    {:else}
      {#if page.damaged}<p class="bad" role="alert" data-damaged>{S.damaged(page.damaged)}</p>{/if}
      {#if !page.servers.length}<p class="soft" data-empty>{S.empty}</p>{/if}
      <ul>
        {#each page.servers.map((one) => ({ one, now: standing(one) })) as { one, now } (one.number)}
          <li class="sheet" data-server={one.number}>
            <p><strong>{one.server.name}</strong> <span class="soft">{one.server.address ? S.address : S.program}</span></p>
            <p class={{ state: true, bad: !now.good }} data-state={now.good ? "good" : "bad"}><span aria-hidden="true">{now.good ? "✓" : "!"}</span> {now.words}</p>
            <p class="soft wide">{projectWords(one.server, page.projects)} · {clientWords(one.server)} · {one.server.key ? (one.keyName ? S.withKey(one.keyName) : S.keyGone) : S.noKey}</p>
            {#if now.why}<p class="wide" data-why>{now.why}</p>{/if}
            {#if leaving?.number === one.number}
              <div class="wide" data-leaving>
                <p class="strong">{S.removeAsk(one.server.name)}</p>
                <p>{S.removeWhat}{#if runs(one.number)}{" "}{S.willStop(runs(one.number))}{/if}</p>
                {#if problem}<p class="bad" role="alert" data-problem>{problem}</p>{/if}
                <div class="ways">
                  <button type="button" data-control="main" data-tone="danger" data-do="remove-yes" disabled={busy} onclick={() => void remove(one)}>{S.remove}</button>
                  <button type="button" data-control="quiet" data-do="remove-no" disabled={busy} onclick={() => (leaving = undefined)}>{S.cancel}</button>
                </div>
              </div>
            {:else}
              <div class="ways wide">
                {#if !now.good && !one.trouble}<button type="button" data-control="main" data-do="look" onclick={() => lookAgain(one)}>{S.look}</button>{/if}
                <button type="button" data-control="quiet" data-do="change" onclick={() => change(one.number, one.server)}>{S.change}</button>
                <button type="button" data-control="quiet" data-do="remove" onclick={() => (quiet(), (leaving = one))}>{S.remove}</button>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
      {#if running.length}
        <section class="sheet" aria-label={S.running} data-running>
          <h2>{S.running}</h2>
          {#each running as one (one.number)}
            <div class="ways" data-runs={one.server}>
              <span class="grows"><strong>{one.name}</strong> {S.runsFor(one.sessionName, hour(one.since))}</span>
              <button type="button" data-control="quiet" data-do="stop" disabled={busy} aria-label="{S.stop}: {one.name}, {one.sessionName}" onclick={() => void stop(one)}>{S.stop}</button>
            </div>
          {/each}
        </section>
      {/if}
      <button type="button" data-control="main" data-do="add" onclick={() => change(null, emptyDraft())}>{S.add}</button>
    {/if}
  </div>
</section>

<style>
  .servers {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  /* As wide as the other pages of the window. */
  header,
  .all {
    width: 100%;
    max-width: 1080px;
    margin: 0 auto;
  }

  header {
    display: grid;
    gap: 6px;
    padding: 24px 24px 12px;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 600;
  }

  h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    overflow-wrap: anywhere;
    outline: none;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .strong,
  strong {
    font-weight: 600;
  }

  .soft {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .all {
    display: grid;
    flex: 1;
    align-content: start;
    gap: 12px;
    min-height: 0;
    padding: 14px 24px 24px;
    overflow: auto;
  }

  .all > button {
    justify-self: start;
  }

  [data-news]:empty {
    display: none;
  }

  .sheet {
    display: grid;
    gap: 10px;
    min-width: 0;
    padding: 10px 12px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secret-use-note, 6px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li.sheet {
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 4px 12px;
  }

  .wide {
    grid-column: 1 / -1;
  }

  .grows {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
  }
</style>
