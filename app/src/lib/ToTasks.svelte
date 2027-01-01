<!-- What a session wrote, taken to the tasks at the user's press: from the lead session as a
  proposal, from a session with a task as its result. Only the marked part; with nothing marked,
  of a conversation its whole last answer, and of a terminal its last proposal. -->
<script lang="ts">
  import { lastLines } from "desk-terminal-panel";
  import { language } from "../../../words/both.ts";
  import type { Project, Session } from "./desk";
  import { BEGIN, END, lastAnswer, lastProposal, markedIn } from "./marked";
  import { room } from "./room.svelte";
  import { isBusy } from "./talks";
  import { FORMS, notRunning, placeOf, showAnswer, showProposal, taskOf, troubleWords } from "./tasks";
  import { placeOf as terminalOf } from "./terminals";
  import { W } from "./words";

  let { project, session }: { project: Project; session: Session } = $props();

  let bar = $state<HTMLElement>();
  let marked = $state("");
  let problem = $state("");
  /** What was missing in the terminal at the press. */
  let missing = $state<"all" | "end">();
  /** The user was told that a second press takes away what is there. */
  let sure = $state(false);

  const task = $derived(taskOf(session.id));
  const offers = $derived(!room.noTasks(project.id) && !!room.work && (session.lead || !!task));
  const talk = $derived(room.talks.get(session.id));
  /** A whole answer, when nothing is marked and none is being written now. */
  const whole = $derived(talk !== undefined && !isBusy(talk));
  /** A proposal says itself where it begins and ends, so in a terminal nothing need be marked. */
  const found = $derived(talk === undefined);
  const hintOfProposal = $derived(!marked && found ? W.take.proposalHint : "");
  const hint = $derived(
    marked
      ? W.take.markedHint
      : whole
        ? W.take.wholeHint(session.program)
        : talk !== undefined
          ? W.take.writesHint(session.program)
          : W.take.nothingHint,
  );

  // The terminal ends its marking after the mouse is up.
  function look() {
    if (!bar) return;
    setTimeout(() => {
      const now = bar?.parentElement ? markedIn(bar.parentElement) : "";
      if (now !== marked) [marked, problem, missing, sure] = [now, "", undefined, false];
    });
  }

  const take = () => (bar?.parentElement ? markedIn(bar.parentElement, true) || (whole ? lastAnswer(bar.parentElement) : "") : "");

  async function act(what: (text: string) => Promise<string>, text = take()) {
    const said = text ? await what(text).catch(troubleWords) : whole ? W.take.noAnswer : W.take.markFirst;
    [problem, missing] = [said, undefined];
  }

  /** More than the terminal keeps, so all of it. */
  const ALL = 10_000;
  const says = $derived(missing === "all" ? W.take.noProposal(BEGIN[language()], END[language()]) : missing === "end" ? W.take.noEnd(END[language()]) : problem);
  const latest = async () => lastProposal(await lastLines(terminalOf(session.id), ALL), Object.values(FORMS));
  // What is missing at the press can come after it.
  $effect(() => {
    if (!missing) return;
    const said = missing;
    const again = setInterval(async () => {
      const last = await latest();
      if (missing === said) missing = "missing" in last ? last.missing : undefined;
    }, 1000);
    return () => clearInterval(again);
  });
  async function create() {
    let text = take();
    if (!text && found) {
      const last = await latest();
      if ("missing" in last) return void ([problem, missing] = ["", last.missing]);
      text = last.text;
    }
    await act(propose, text);
  }

  const propose = async (text: string) => {
    const place = placeOf(project.id);
    if (!sure && place.shown?.drafts.length && (place.shown.changed || place.shown.drafts.some((d) => d.session !== null))) {
      sure = true;
      return W.take.replaces;
    }
    sure = false;
    room.showTasks(project.id);
    await showProposal(project.id, text);
    return "";
  };

  const back = () =>
    act(async (text) => {
      const place = placeOf(project.id);
      // What the user has written there would stay, and this text would not be seen.
      if (room.beside.get(project.id) === "tasks" && place.doing === "result" && place.chosen === task?.number)
        return W.take.filling;
      if (!showAnswer(session.id, text)) return notRunning();
      room.showTasks(project.id);
      return "";
    });

  // The press must not take the marking away, nor the keyboard from the session.
  const stay = (e: MouseEvent) => e.preventDefault();
</script>

<svelte:window onmouseup={look} onkeyup={look} />
<svelte:document onselectionchange={look} />

{#if offers}
  <p class="bar" data-what="to-tasks" bind:this={bar}>
    {#if session.lead}
      <button data-control="quiet" data-do="create-tasks" disabled={!marked && !whole && !found} title={hintOfProposal || hint} onmousedown={stay} onclick={create}>{W.take.proposal}</button>
    {/if}
    {#if task}
      <button data-control="quiet" data-do="answer-to-lead" disabled={!marked && !whole} title={hint} onmousedown={stay} onclick={back}>{W.take.toLead}</button>
      <span class="soft">{W.take.task(task.number, task.name)}</span>
    {/if}
    {#if says}<span class="bad" role="alert">{says}</span>{/if}
  </p>
{/if}

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    margin: 0;
    padding: 5px 14px;
    border-top: 1px solid var(--line);
    font-size: 13px;
  }
  .soft {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
</style>
