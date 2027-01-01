<!-- One table: what is written on it, what the last turn added, and what the user can do now. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  // The Markdown of the files panel: no address and no picture in it leads anywhere by itself.
  import { render } from "../../files/src/markdown";
  import { pieces } from "./blocks";
  import { at, type Project, type Section, type View } from "./bridge";
  import Dialog from "./Dialog.svelte";
  import Give from "./Give.svelte";
  import Makers from "./Makers.svelte";
  import { type Host, placeOf } from "./tables.svelte";
  import { longWords, makersOf, notNow, seatWords, sessionName, since, sizeWords, strayedTitle, strayedWords, troubleWords, turnsWords, turnWords, W } from "./words";

  type Props = { project: number; view: View; about: Project; host: Host };
  let { project, view, about, host }: Props = $props();
  const here = $derived(at(project, view.file));
  const place = $derived(placeOf(project));
  const turn = $derived(view.turn);
  const seat = $derived(turn && view.seats[turn.seat]);
  const makers = $derived(makersOf(view.seats));
  const stand = $derived(seat?.session == null ? null : host.stands?.(seat.session));
  /** Why its last answer is not yet the answer of this turn. */
  const still = $derived(stand === "works" ? W.answerStill : stand === "waits" ? W.asksNow : "");
  /** Its answer stands in a conversation, also when it may write files. */
  const talks = $derived(seat?.session != null && !!host.talks?.(seat.session));
  /** Kept apart from the talk: they are the same on every table. */
  const aside = (one: Section) => one.kind === "rules" || one.kind === "seats";

  let open = $state<{ is: "give"; seat: number } | { is: "makers" | "answer" | "close" } | null>(null);
  let answer = $state("");
  let answerNote = $state("");
  let summary = $state("");
  let problem = $state("");
  $effect(() => {
    // A complaint is about the table as it was.
    void view.version;
    problem = "";
  });
  const act = (what: Promise<unknown>) => what.then(() => (problem = ""), (why) => (problem = troubleWords(why)));

  async function takeAnswer() {
    [answer, answerNote] = ["", ""];
    open = { is: "answer" };
    const session = seat?.session;
    const text = session == null ? null : await host.answerOf?.(session).catch(() => null);
    // What he typed meanwhile is his.
    if (text && !answer) answer = text;
    else if (!answer) answerNote = W.answerNone;
  }

  let now = $state(Date.now());
  onMount(() => {
    const clock = setInterval(() => (now = Date.now()), 30_000);
    return () => clearInterval(clock);
  });

  // The end stays in sight while the table grows, if it was in sight. A new part is always
  // brought into sight: it comes at the user's press. A long one begins at its heading.
  let page = $state<HTMLElement>();
  let atEnd = true;
  let parts = 0;
  $effect.pre(() => {
    const grew = view.sections.length > parts;
    parts = view.sections.length;
    if (page) atEnd = grew || page.scrollHeight - page.scrollTop - page.clientHeight < 60;
  });
  $effect(() => {
    void view;
    if (!atEnd || !page) return;
    page.scrollTop = page.scrollHeight;
    const last = page.querySelector<HTMLElement>("[data-section]:last-of-type");
    if (last && last.offsetHeight > page.clientHeight * 0.7) last.scrollIntoView({ block: "start" });
  });

  let rest = $state(false);
  async function show(section: number | null) {
    const one = section === null ? undefined : view.sections[section];
    if (one && aside(one)) rest = true;
    await tick();
    const found = page?.querySelector<HTMLElement>(section === null ? "[data-top]" : `[data-section="${section}"]`);
    found?.scrollIntoView({ block: "start" });
    found?.focus({ preventScroll: true });
  }
</script>

{#snippet part(one: Section, n: number)}
  <article data-section={n} data-kind={one.kind} class={{ owner: one.kind === "owner" }} tabindex="-1">
    <h3>
      {one.heading}
      {#if one.strayed}<span class="tag bad" data-is="strayed">{W.strayedMark}</span>{/if}
    </h3>
    {#each pieces(one.text, one.added) as piece, n (n)}
      {#if piece.text.trim()}
        <!-- `render` lets no tag of the text through. -->
        <div class={{ text: true, added: piece.added }} data-new={piece.added ? W.new : undefined}>{@html render(piece.text)}</div>
      {/if}
    {/each}
  </article>
{/snippet}

<div class="table">
  <div class="page" bind:this={page}>
    <h2 data-top tabindex="-1">{view.title}</h2>
    <p class="soft" data-is="about">{turnsWords(view.turns)}. {sizeWords(view.size)} {W.where} <code>shared-tables/{view.file}</code></p>
    <details bind:open={rest} data-is="rest">
      <summary>{W.rest}</summary>
      {#if rest}{#each view.sections as one, n (n)}{#if aside(one)}{@render part(one, n)}{/if}{/each}{/if}
    </details>
    {#each view.sections as one, n (n)}{#if !aside(one)}{@render part(one, n)}{/if}{/each}
  </div>

  <footer>
    {#if view.strayed.length}
      <section class="notice bad" role="alert" data-is="strayed-notice">
        <b>{strayedTitle(view)}</b>
        <ul>
          {#each view.strayed as one, n (n)}
            <li>{strayedWords(one, view)} <button data-control="quiet" data-show={n} onclick={() => show(one.section)}>{W.show}</button></li>
          {/each}
        </ul>
        <p class="soft">{W.strayedHint}</p>
        <button data-control="quiet" data-do="seen" onclick={() => act(here.seen(view.version))}>{W.strayedSeen}</button>
      </section>
    {/if}
    {#if view.barred && !view.closed}
      <p class="notice" data-is="barred">{W.makersFirst} <button data-control="quiet" data-do="ask" onclick={() => (open = { is: "makers" })}>{W.makersAsk}</button></p>
    {/if}
    {#if problem}<p role="alert">{problem}</p>{/if}

    {#if view.closed}
      <p class="soft" data-is="closed">{W.closedNow}</p>
    {:else if turn && seat}
      <section class="turn" data-is="turn">
        <p><b>{W.giveTitle(turn.number, seat.name)}</b> <span class="soft">{since(turn.since, now)}</span></p>
        {#if host.mark && seat.session !== null}<p data-is="stands">{@render host.mark(seat.session)}</p>{/if}
        <p role="status">{turnWords(view)}</p>
        {#if stand === "waits"}<p class="asks" data-is="asks">{W.asksNow}</p>{/if}
        {#if turn.begun && !turn.ended}<p class="soft">{W.takeHint}</p>{/if}
        <div class="actions">
          {#if turn.begun}
            <button data-control="quiet" data-do="take" disabled={view.strayed.length > 0} onclick={() => act(here.take(view.version))}>{W.take}</button>
          {:else}
            {#if !seat.writes || talks}
              <button data-control={seat.writes ? "quiet" : "main"} data-do="answer" disabled={!!still} title={still || undefined} onclick={takeAnswer}>{W.answer}</button>
            {/if}
            <button data-control="quiet" data-do="again" onclick={() => (open = { is: "give", seat: turn.seat })}>{W.seeText}</button>
            <button data-control="quiet" data-do="stop" onclick={() => act(here.stop())}>{W.stop}</button>
          {/if}
          {#if host.go && seat.session !== null}<button data-control="quiet" data-do="go" onclick={() => host.go?.(seat.session!)}>{W.go}</button>{/if}
        </div>
      </section>
    {:else}
      {#if view.size > about.long}<p class="notice" data-is="long">{longWords(view.size)}</p>{/if}
      <div class="seats">
        {#each view.seats as one, n (n)}
          {const fits = $derived(about.sessions.filter((s) => s.program === one.program && s.account === one.account && s.maker === one.maker && !view.seats.some((o) => o.session === s.number)))}
          {const not = $derived(one.session === null ? "" : notNow(host.stands?.(one.session)))}
          <div class="seat" data-seat={n}>
            <span class="who"><b>{one.name}</b><br /><span class="soft">{seatWords(one)} · {turnsWords(one.turns)}</span>
              {#if host.mark && one.session !== null}<br /><span class="stands" data-is="stands">{@render host.mark(one.session)}</span>{/if}
              {#if not}<br /><span class="stands" data-is="not-now">{not}</span>{/if}
            </span>
            {#if one.session !== null && not && host.go}
              <button data-control="quiet" data-do="go" onclick={() => host.go?.(one.session!)}>{W.go}</button>
            {:else if one.session !== null}
              <button data-control="quiet" data-do="give" disabled={view.barred || view.strayed.length > 0 || !!not} onclick={() => (open = { is: "give", seat: n })}>{W.give}</button>
            {:else}
              <select data-do="assign" aria-label={W.sit} disabled={!fits.length} onchange={(e) => act(here.assign(n, Number(e.currentTarget.value)))}>
                <option value="">{fits.length ? W.sit : W.gone}</option>
                {#each fits as s (s.number)}<option value={s.number}>{sessionName(s)}</option>{/each}
              </select>
            {/if}
          </div>
        {/each}
      </div>
      <form
        class="own"
        onsubmit={(e) => {
          e.preventDefault();
          const mine = place;
          void act(here.line(mine.line).then(() => (mine.line = "")));
        }}
      >
        <textarea rows="2" aria-label={W.own} placeholder={W.own} data-field="line" bind:value={place.line}></textarea>
        <button data-control="quiet" data-do="line" disabled={!place.line.trim() || view.strayed.length > 0}>{W.ownNow}</button>
        <button type="button" data-control="quiet" data-do="close" disabled={view.strayed.length > 0} onclick={() => (open = { is: "close" })}>{W.close}</button>
      </form>
    {/if}
  </footer>
</div>

{#if open?.is === "give"}
  <Give {project} {view} seat={open.seat} {host} close={() => (open = null)} />
{:else if open?.is === "makers"}
  <Makers {project} {makers} close={() => (open = null)} />
{:else if open?.is === "answer"}
  <Dialog name="answer" title={W.answerTitle} action={W.answerNow} ready={!!answer.trim()} act={() => here.answer(answer)} close={() => (open = null)}>
    <p>{seat?.writes ? W.answerTalk : W.answerHint}</p>
    {#if answerNote}<p class="soft">{answerNote}</p>{/if}
    <textarea rows="12" aria-label={W.answerTitle} data-field="answer" bind:value={answer}></textarea>
  </Dialog>
{:else if open?.is === "close"}
  <Dialog name="close" title={W.closeTitle} action={W.closeNow} act={() => here.close(summary)} close={() => (open = null)}>
    <p>{W.closeHint}</p>
    <label>{W.summary}<textarea rows="6" data-field="summary" bind:value={summary}></textarea></label>
  </Dialog>
{/if}

<style>
  .table {
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .page {
    flex: 1;
    min-height: 0;
    padding: 10px 16px;
    overflow-y: auto;
    scrollbar-color: var(--f-table-scroll, auto);
  }

  .page > p code {
    font: 0.93em "Cascadia Mono", Consolas, monospace;
  }

  .page > * {
    max-width: 860px;
  }

  h2 {
    margin: 0;
    font-family: var(--f-table-title-family, inherit);
    font-size: 1.3em;
    font-weight: var(--f-table-title-weight, bold);
    overflow-wrap: anywhere;
  }

  summary {
    color: var(--s);
    cursor: pointer;
  }

  article {
    margin: 14px 0;
    outline-offset: 4px;
    /* A long table: what is out of sight is not laid out. */
    content-visibility: auto;
    contain-intrinsic-size: auto 300px;
  }

  h3 {
    margin: 0 0 4px;
    padding-bottom: 3px;
    border-bottom: 1px solid var(--l);
    font-family: var(--f-table-part-family, inherit);
    font-size: 1.05em;
    font-weight: var(--f-table-part-weight, bold);
  }

  .owner {
    padding: var(--f-table-yours-pad, 0 0 0 12px);
    border-left: var(--f-table-yours-line, 3px solid var(--a));
    border-radius: var(--f-table-yours-corner, 0);
    corner-shape: var(--f-table-curve, round);
    background: var(--f-table-yours-ground, none);
  }

  .tag {
    padding: 0 6px;
    border: 1px solid;
    border-radius: 999px;
    font-size: 0.8em;
    font-weight: 400;
  }

  .added {
    position: relative;
    padding: 1px 48px 1px 10px;
    border-left: 3px solid var(--good, light-dark(#007100, #73c991));
  }

  .added::after {
    content: attr(data-new);
    position: absolute;
    top: 0;
    right: 0;
    color: var(--good, light-dark(#007100, #73c991));
    font-size: 0.85em;
  }

  .text {
    line-height: 1.55;
    overflow-wrap: anywhere;
  }

  .text :global {
    :is(h1, h2, h3, h4, h5, h6) {
      margin: 0.9em 0 0.3em;
      font-size: 1em;
    }

    :is(p, ul, ol, table, pre, blockquote) {
      margin: 0 0 0.6em;
    }

    li > :is(ul, ol) {
      margin: 0;
    }

    /* Nothing is opened from a table. The address is in the title. */
    [data-link] {
      text-decoration: underline dotted;
    }

    .picture {
      padding: 0 6px;
      border: 1px dashed var(--l);
      border-radius: 6px;
      color: var(--s);
    }

    :is(code, pre) {
      font: 0.93em "Cascadia Mono", Consolas, monospace;
    }

    code {
      padding: var(--f-table-word-pad, 0);
      border-radius: var(--f-table-word-corner, 0);
      background: var(--f-table-word-ground, none);
    }

    pre {
      padding: 8px 10px;
      overflow: auto;
      border: 1px solid var(--l);
      border-radius: var(--f-table-code-corner, 6px);
      corner-shape: var(--f-table-curve, round);
      background: var(--f-table-code-ground, none);
      overflow-wrap: normal;
    }

    pre code {
      padding: 0;
      background: none;
      font-size: 1em;
    }

    blockquote {
      padding-left: 12px;
      border-left: 3px solid var(--l);
      color: var(--s);
    }

    table {
      display: block;
      overflow: auto;
      border-collapse: collapse;
    }

    :is(th, td) {
      padding: 3px 9px;
      border: 1px solid var(--l);
    }
  }

  footer {
    max-height: 55%;
    padding: 8px 16px;
    overflow-y: auto;
    border-top: 1px solid var(--l);
  }

  .notice {
    margin: 0 0 8px;
    padding: 6px 12px;
    border: 1px solid var(--wait, light-dark(#855f00, #cca700));
    border-radius: var(--f-table-note, 6px);
    corner-shape: var(--f-table-curve, round);
  }

  .notice.bad {
    border-color: var(--bad, light-dark(#b01011, #f88070));
  }

  .notice ul {
    margin: 4px 0;
    padding-left: 1.3em;
  }

  .tag.bad,
  .notice.bad > b {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .turn p {
    margin: 2px 0;
  }

  .seats {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 260px), 1fr));
    gap: 6px;
  }

  .seat {
    display: flex;
    /* In a narrow place its button goes below the words. */
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 4px 8px;
    border: 1px solid var(--l);
    border-radius: var(--f-table-note, 8px);
    corner-shape: var(--f-table-curve, round);
  }

  .who {
    flex: 1 1 150px;
    min-width: 0;
    overflow-wrap: anywhere;
    line-height: 1.3;
  }

  .stands {
    font-size: 0.93em;
  }

  .asks {
    color: var(--wait, light-dark(#855f00, #cca700));
  }

  .seat select {
    max-width: 50%;
  }

  .own {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--control-space);
    margin-top: 8px;
  }

  .own textarea {
    flex: 1 1 260px;
    width: auto;
  }
</style>
