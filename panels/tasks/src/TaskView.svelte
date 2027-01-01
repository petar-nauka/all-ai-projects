<!-- The chosen task: the goal, who has it, what it gave back, and what the user can do now. -->
<script lang="ts">
  import * as bridge from "./bridge";
  import type { Detail, Row } from "./bridge";
  import { nextOf } from "./next";
  import ResultForm from "./ResultForm.svelte";
  import { canHand, type Doing, hand, handToLead, type Host, isFromBefore, leadOf, placeOf, refused, rowOf, runOf, sessionsOf, stop, tasks, unsavedOf } from "./tasks.svelte";
  import Text from "./Text.svelte";
  import { assignment, changedWords, checkWords, commandOf, decidesWords, gapWords, report, runWords, saidWords, sentWords, sessionWords, shortState, stateOf, taskName, troubleWords, unsavedWords, W, whyNot, writerWords } from "./words";

  let { row, host }: { row: Row; host: Host } = $props();

  let detail = $state.raw<Detail | null>(null);
  /** The row for which the detail was asked. */
  let asked = $state.raw<Row | null>(null);
  let problem = $state("");
  let proofs = $state<Record<number, string>>({});
  let note = $state("");
  let to = $state<number | null>(null);
  /** The condition for which he chooses a command. */
  let picking = $state<number | null>(null);
  let busy = $state(false);
  let view: HTMLElement | undefined;

  // Each change of the task gives a new `row`, so this runs again; an answer that comes late
  // is of an earlier one.
  $effect(() => {
    let old = false;
    const mine = row;
    bridge.task(mine.number).then(
      (now) => void (old || ([detail, asked] = [now, mine])),
      (why) => void (old || (problem = troubleWords(why))),
    );
    return () => (old = true);
  });

  /** The row is told at once and the detail comes after it. Until then it says how the task stood
   * before: a text that is made of it lacks what was just written, and a press goes to an earlier attempt. */
  const fresh = $derived(asked === row);

  const place = $derived(placeOf(row.project));
  const task = $derived(detail?.task);
  const lead = $derived(leadOf(row.project));
  const ofLead = $derived(lead === row.session);
  const running = $derived(row.group === "handed" || row.group === "works" || row.group === "waits");
  // A result can also be found in the conversation after a restart.
  const canReturn = $derived(running || (row.state === "Interrupted" && row.cause === "Restart"));
  const canAgain = $derived(["Review", "Interrupted", "Failed"].includes(row.state));
  const handing = $derived(place.doing === "handOver" && canHand(row));
  const session = $derived(tasks.sessions.get(row.session));
  const unsaved = $derived(detail && unsavedOf(detail));
  const toResult = $derived((canReturn && row.group !== "handed") || row.state === "Review");
  const stale = $derived(detail?.stale.files ?? []);
  const since = $derived(detail?.stale.since ?? []);
  /** The form that is open. It has the main button then, and nothing under it another one. */
  const form = $derived.by(() => {
    const may = {
      handOver: handing,
      result: canReturn || row.state === "Review",
      toLead: !!task?.outcome && lead !== null,
      again: canAgain,
      stop: running || row.state === "Queued" || row.state === "Review",
    };
    return place.doing && may[place.doing] ? place.doing : null;
  });
  const next = $derived(form ? null : nextOf(row, canHand(row), detail?.gaps ?? [], !!unsaved && toResult, stale.length > 0));
  /** The first condition that he has not checked. */
  const unchecked = $derived(detail?.gaps.flatMap((gap) => (gap === "Text" ? [] : [gap.Proof]))[0]);

  /** What the session says of a condition. */
  const saidOf = (n: number) => task?.outcome?.proofs.filter((one) => one.accept === n) ?? [];
  const checksOf = (n: number) => task?.checks.filter((one) => one.accept === n) ?? [];
  /** The last check of a condition decides: a command can fail after he has looked himself. */
  const holds = (n: number) => {
    const last = checksOf(n).at(-1);
    return !!last && last.kind !== "Before" && last.ran?.good !== false;
  };
  /** What he can confirm: the words of the session, or older ones of which nobody knows whose they are. */
  const toConfirm = (n: number) => [...checksOf(n).filter((one) => one.kind === "Before"), ...saidOf(n)].map((one) => one.text);
  const decidesOf = (check: number) => detail?.decides.find((one) => one.check === check)?.files ?? [];
  /** The same command ended badly after this one. */
  const isUndone = (ran: bridge.Ran) => !!detail?.runs.some((one) => !one.good && one.at > ran.at && one.command.trim() === ran.command.trim());
  /** The command of a condition that has no check was seen all the same: it may have run in another folder. */
  const ranOf = (accept: string) => detail?.runs.some((one) => one.command.trim() === commandOf(accept));
  const byWhom = ({ path, how }: bridge.ChangedFile) =>
    writerWords(how, detail?.writers.find((one) => one.path === path), tasks.sessions);
  const isOld = (check: number) => !!detail?.stale.checks.includes(check);
  /** Why it will not be told when the files of a check are changed. Of a task that changes nothing there is nothing to say. */
  const notFollowed = $derived.by(() => {
    if (!detail || !task?.outcome || (row.state !== "Review" && row.state !== "Done")) return "";
    if (detail.follows === "NoFiles") return task.files.length ? W.noFiles : "";
    return { Yes: "", TooMany: W.tooMany, OwnCopy: W.copyNotSeen, Off: W.unfollowed, NoFolder: W.noFolder }[detail.follows];
  });
  const apartOf = (file: string) => detail?.apart.find((one) => one.path === file);

  /** The form begins with what the detail offers, and then it is the user's: it waits only for its beginning. */
  let fills = $state(false);
  $effect.pre(() => {
    if (place.doing !== "result") fills = false;
    else if (fresh) fills = true;
  });

  function close() {
    place.doing = null;
    refused.delete(row.number);
  }
  /** For a press, and called when it is done: what became of the task is said at the top, over the form
   * that was pressed. What he has opened since then, in this task or in another one, stays as it is. */
  function closer(then: Doing = null) {
    const [mine, number, at] = [place, row.number, place.opened];
    return () => {
      refused.delete(number);
      if (mine.opened !== at) return;
      mine.doing = then;
      view?.parentElement?.scrollTo(0, 0);
    };
  }
  async function act(what: () => Promise<unknown>) {
    busy = true;
    problem = "";
    await what().catch((why) => (problem = troubleWords(why)));
    busy = false;
  }

  const notArrived = () => act(async () => detail && (await bridge.giveBack(runOf(detail))));
  /** After a refusal the page has to show what is on the disk now. */
  const withSeen = (press: (seen: bridge.ChangedFile[]) => Promise<unknown>) => () =>
    act(async () => {
      try {
        await press([...stale, ...since]);
      } catch (why) {
        const mine = row;
        const now = await bridge.task(mine.number).catch(() => null);
        if (now && row === mine) detail = now;
        throw why;
      }
    });
  const accept = withSeen((seen) => bridge.accept(row.number, seen));
  const proveAgain = withSeen((seen) => bridge.proveAgain(row.number, seen));
  const unfollow = () => act(() => bridge.unfollow(row.number));
  const prove = (n: number) =>
    withSeen(async (seen) => {
      const text = proofs[n] ?? "";
      await bridge.prove(row.number, { accept: n, text }, seen);
      if (proofs[n] === text) proofs[n] = "";
    })();
  const proveBy = (n: number, ran: number) =>
    withSeen(async (seen) => {
      await bridge.proveBy(row.number, n, ran, seen);
      if (picking === n) picking = null;
    })();
  /** He has looked himself, and it is so. */
  const confirm = (n: number) => withSeen((seen) => bridge.prove(row.number, { accept: n, text: toConfirm(n).join("\n") }, seen))();
  const doStop = () =>
    act(async () => {
      const done = closer();
      if (detail) await stop(host, detail);
      done();
    });
  const doAgain = () =>
    act(async () => {
      const [done, text] = [closer(), note];
      if ((await bridge.again(row.number, to ?? row.session, text)) === "Changed" && note === text) note = "";
      done();
    });
  /** The same for a result: after it comes the way to the lead session, if there is one. */
  function saving() {
    const [mine, at, done] = [place, place.opened, closer(lead !== null && !ofLead ? "toLead" : null)];
    return () => {
      if (mine.opened === at) mine.marked = null;
      done();
    };
  }
</script>

{#snippet files(all: bridge.ChangedFile[])}
  <ul>{#each all as one (one.path)}<li>{[one.path, changedWords(one), byWhom(one)].filter(Boolean).join(" · ")}</li>{/each}</ul>
{/snippet}

<article data-task-open={row.number} bind:this={view}>
  <h3>{taskName(row.number, row.name)}</h3>
  <p class="state" data-group={row.group}>{stateOf(row)}</p>
  {#if row.question}<p class="question" data-is="question"><b>{row.state === "Interrupted" ? W.asked : W.question}:</b> {row.question}</p>{/if}
  {#if row.why.length}
    <h4>{W.whyNot}</h4>
    <ul data-is="why">{#each row.why as why}<li>{whyNot(why, rowOf)}</li>{/each}</ul>
  {/if}

  {#if detail && task}
    {#if handing}
      <Text text={assignment(detail)} to={session} hint={W.handHint} action={W.handOverNow} waits={!fresh} refused={refused.get(row.number)} cancel={close}
        give={async (text) => { const done = closer(); if (await hand(host, row.number, row.session, text)) done(); }} />
    {:else if form === "result"}
      {#if fills}<ResultForm {detail} marked={place.marked} {saving} cancel={close} />{/if}
    {:else if form === "toLead" && lead !== null}
      <Text text={report(detail, sessionWords(session))} to={tasks.sessions.get(lead)} hint={W.toLeadHint} action={W.toLeadNow} waits={!fresh} cancel={close}
        give={async (text) => { const done = closer(); if (detail) await handToLead(host, detail, lead, text); done(); }} />
    {:else if form === "again"}
      <section class="give">
        <label>{W.worker}
          <select data-field="to" value={to ?? row.session} onchange={(e) => (to = +e.currentTarget.value)}>
            {#each sessionsOf(row.project) as one (one.number)}<option value={one.number}>{sessionWords(one)}</option>{/each}
          </select>
        </label>
        <label>{W.note}<textarea data-field="note" rows="2" bind:value={note}></textarea></label>
        {#if unsaved}<p data-is="goes">{W.unsavedGoes}</p>{/if}
        <p class="actions">
          <button data-control="main" data-do="again-now" disabled={busy} onclick={doAgain}>{W.againNow}</button>
          <button data-control="quiet" data-do="cancel" onclick={close}>{W.cancel}</button>
        </p>
      </section>
    {:else if form === "stop"}
      <section class="give">
        {#if running}<p>{W.stopHint}</p>{/if}
        <p class="actions">
          <button data-control="main" data-tone="danger" data-do="stop-now" disabled={busy} onclick={doStop}>{W.stopSure}</button>
          <button data-control="quiet" data-do="cancel" onclick={close}>{W.cancel}</button>
        </p>
      </section>
    {:else}
      {#if row.group === "handed"}<p class="soft">{W.handedHint}</p>{/if}
      <p class="actions">
        {#if canHand(row)}<button data-control={next === "hand-over" ? "main" : "quiet"} data-do="hand-over" onclick={() => (place.doing = "handOver")}>{W.handOver}</button>{/if}
        {#if running}<button data-control={next === "go" ? "main" : "quiet"} data-do="go" onclick={() => host.go({ project: row.project, session: row.session, task: row.number })}>{W.openSession}</button>{/if}
        {#if row.group === "handed"}<button data-control="quiet" data-do="not-arrived" disabled={busy || !fresh} onclick={notArrived}>{W.notArrived}</button>{/if}
        {#if canReturn && row.group !== "handed"}
          <button data-control={next === "result" ? "main" : "quiet"} data-do="result" onclick={() => (place.doing = "result")}>{lead !== null && !ofLead ? W.toLead : W.giveResult}</button>
        {/if}
        {#if row.state === "Review"}
          <button data-control={next === "accept" ? "main" : "quiet"} data-do="accept" disabled={busy || detail.gaps.length > 0} onclick={accept}>{W.take}</button>
          <button data-control={next === "result" ? "main" : "quiet"} data-do="result" onclick={() => (place.doing = "result")}>{W.changeResult}</button>
        {/if}
        {#if (row.state === "Review" || row.state === "Done") && task.outcome}
          <button data-control="quiet" data-do="to-lead" disabled={lead === null || ofLead} title={lead === null ? W.noLead : ofLead ? W.ofLead : ""} onclick={() => (place.doing = "toLead")}>{W.toLead}</button>
        {/if}
        {#if canAgain}<button data-control={next === "again" ? "main" : "quiet"} data-do="again" onclick={() => ((to = null), (place.doing = "again"))}>{W.again}</button>{/if}
        {#if running || row.state === "Queued"}<button data-control="quiet" data-do="stop" onclick={() => (place.doing = "stop")}>{W.stop}</button>{/if}
      </p>
      {#if unsaved}
        <p class="before" data-is="unsaved">{unsavedWords(unsaved.at)}</p>
        <!-- No button leads to it now, but it is still his. -->
        {#if !toResult}<p class="text" data-is="unsaved-text">{unsaved.what.text}</p>{/if}
      {/if}
      {#if detail.toldLead !== null}<p class="soft" data-is="sent">{sentWords(detail.toldLead, isFromBefore(detail.toldLead))}</p>{/if}
    {/if}
    {#if problem || (refused.has(row.number) && !handing)}<p role="alert">{problem || refused.get(row.number)}</p>{/if}
    {#if stale.length && (row.state === "Review" || row.state === "Done")}
      <section class="stale" data-is="stale">
        <p><b>{W.stale}</b></p>
        {@render files(stale)}
        <p class="actions">
          <button data-control={next === "prove-again" ? "main" : "quiet"} data-do="prove-again" disabled={busy || !fresh} onclick={proveAgain}>{W.provedAgain}</button>
          {#if host.changes}<button data-control="quiet" data-do="see-changes" onclick={host.changes}>{W.seeChanges}</button>{/if}
          <button data-control="quiet" data-do="unfollow" disabled={busy} title={W.unfollowHint} onclick={unfollow}>{W.unfollow}</button>
        </p>
      </section>
    {/if}
    <!-- Of an accepted task a press speaks for them too. -->
    {#if since.length && (row.state === "Review" || stale.length)}
      <section class="stale" data-is="since">
        <p><b>{W.since}</b></p>
        {@render files(since)}
        {#if host.changes && !stale.length}<p class="actions"><button data-control="quiet" data-do="see-changes" onclick={host.changes}>{W.seeChanges}</button></p>{/if}
      </section>
    {/if}
    {#if detail.later.length && row.state === "Review"}
      <section class="stale" data-is="later">
        <p><b>{W.later}</b></p>
        <ul>{#each detail.later as file}<li>{file}</li>{/each}</ul>
        <p class="soft">{W.laterHint}</p>
      </section>
    {/if}
    {#if row.state === "Review" && detail.gaps.length}
      <p data-is="missing"><b>{W.missing}</b> {detail.gaps.map((gap) => gapWords(gap, task.accept)).join("; ")}</p>
    {/if}

    <h4>{W.goal}</h4>
    <p class="text" data-is="goal">{task.goal}</p>
    <h4>{W.who}</h4>
    <p data-is="who">{sessionWords(session)}{row.session === lead ? ` (${W.lead})` : ""}</p>
    {#if task.note}<h4>{W.note}</h4><p class="text">{task.note}</p>{/if}
    <h4>{W.expected}</h4>
    <p class="text">{task.expected}</p>
    <h4>{W.allowed}</h4>
    {#if task.files.length}<ul>{#each task.files as file}<li>{file}</li>{/each}</ul>{:else}<p>{W.onlyReads}</p>{/if}
    {#if task.own_copy}<p class="soft">{W.ownCopy}</p>{/if}
    {#if detail.depends.length}
      <h4>{W.stands}</h4>
      <ul>{#each detail.depends as on (on.number)}<li>{taskName(on.number, on.name)} ({shortState(on.state, rowOf(on.number)?.group)})</li>{/each}</ul>
    {/if}
    {#if task.outcome}
      <h4>{W.result}</h4>
      <p class="text" data-is="outcome">{task.outcome.text}</p>
      <h4>{W.changedFiles}</h4>
      {#if task.outcome.files.length}
        <ul data-is="changed">
          {#each task.outcome.files as file}
            {let apart = $derived(apartOf(file))}
            <li class={{ bad: detail.outside.includes(file) }}>{file}{detail.outside.includes(file) ? ` ✕ ${W.outside}` : ""}{#if apart}<span class="apart">{" · "}{apart.by_size ? W.bySize : W.notFollowed}</span>{/if}</li>
          {/each}
        </ul>
      {:else}<p>{W.noChanges}</p>{/if}
      {#if notFollowed}<p class="soft" data-is="not-followed">{notFollowed}</p>{/if}
    {/if}
    <h4>{W.conditions}</h4>
    <ol data-is="conditions">
      {#each task.accept as accept, n (n)}
        <li>
          {accept}
          {#if task.outcome}
            {#each checksOf(n) as one (one.id)}
              {#if one.ran && !one.ran.good}<p class="text bad" data-is="failed-check">✕ {checkWords(one)}</p>
              {:else if one.kind === "Before"}<p class="text soft" data-is="from-before">{checkWords(one)}</p>
              {:else if isOld(one.id)}<p class="text old">◷ {checkWords(one)} {W.old}</p>
              {:else if holds(n)}<p class="text proof">✓ {checkWords(one)}</p>
              {:else}<p class="text soft">{checkWords(one)}</p>{/if}
              {#if one.kind === "Before"}<p class="soft">{W.fromBefore}</p>
              {:else if one.ran?.good}
                <p class="soft" data-is="only-seen">{W.onlySeen}{#if decidesOf(one.id).length}{" "}<b>{decidesWords(decidesOf(one.id))}</b>{/if}</p>
              {/if}
            {:else}
              <p class="bad">✕ {W.noProof}</p>
              {#if commandOf(accept) && row.state === "Review"}<p class="soft" data-is="not-seen">{ranOf(accept) ? W.seenElsewhere : W.notSeen}</p>{/if}
            {/each}
            {#each saidOf(n) as one}<p class="text" data-is="said">{saidWords(one.text)}{holds(n) ? "" : ` ${W.unchecked}`}</p>{/each}
            {#if row.state === "Review"}
              <p class="actions">
                {#if toConfirm(n).length && !holds(n)}
                  <button data-control={next === "prove" && n === unchecked ? "main" : "quiet"} data-do="confirm" disabled={busy || !fresh} onclick={() => confirm(n)}>{W.confirm}</button>
                {/if}
                <input data-field="more-proof" placeholder={W.ownHint} aria-label="{W.ownFor}: {accept}" bind:value={proofs[n]} />
                <button data-control={next === "prove" && n === unchecked && !toConfirm(n).length ? "main" : "quiet"} data-do="prove" disabled={busy || !proofs[n]?.trim()} onclick={() => prove(n)}>{W.addProof}</button>
                {#if detail.runs.length}<button data-control="quiet" data-do="pick" aria-expanded={picking === n} onclick={() => (picking = picking === n ? null : n)}>{W.pick}</button>{/if}
              </p>
              {#if detail.forgot && !detail.runs.length && !holds(n)}<p class="soft" data-is="forgot">{W.forgot}</p>{/if}
              {#if picking === n && detail.runs.length}
                <div class="runs" data-is="runs">
                  <p class="soft">{W.pickHint}{detail.forgot ? ` ${W.forgot}` : ""}</p>
                  <ul>
                    {#each detail.runs as ran (ran.id)}
                      <li>
                        <code>{ran.command}</code> <span class={ran.good ? "apart" : "bad"}>{runWords(ran)}</span>
                        <!-- One that ended with an error proves nothing. -->
                        {#if ran.good && isUndone(ran)}<span class="bad">{W.undone}</span>
                        {:else if ran.good}<button data-control="quiet" data-do="prove-by" disabled={busy || !fresh} onclick={() => proveBy(n, ran.id)}>{W.picked}</button>{/if}
                      </li>
                    {/each}
                  </ul>
                </div>
              {/if}
            {/if}
          {/if}
        </li>
      {/each}
    </ol>
  {:else if problem}<p role="alert">{problem}</p>{/if}
</article>

<style>
  h3 {
    margin: 0;
    font-size: 1.1em;
    overflow-wrap: anywhere;
  }

  h4 {
    margin: 12px 0 2px;
    color: var(--s);
    font-size: 0.9em;
    font-weight: 600;
  }

  p,
  ul,
  ol {
    margin: 2px 0;
    overflow-wrap: anywhere;
  }

  ul,
  ol {
    padding-left: 22px;
  }

  .text {
    white-space: pre-wrap;
  }

  .question {
    padding: 6px 10px;
    border-left: 3px solid var(--wait, light-dark(#855f00, #cca700));
    white-space: pre-wrap;
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .old {
    color: var(--wait, light-dark(#855f00, #cca700));
  }

  .apart {
    color: var(--s);
  }

  .runs {
    max-height: 16em;
    margin: 4px 0;
    padding: 4px 10px;
    overflow-y: auto;
    border: 1px solid var(--l);
    border-radius: 6px;
  }

  .runs code {
    white-space: pre-wrap;
  }

  .stale {
    margin: 8px 0;
    padding: 6px 10px;
    border-left: 3px solid var(--wait, light-dark(#855f00, #cca700));
  }

  .proof {
    color: var(--good, light-dark(#007100, #73c991));
  }
</style>
