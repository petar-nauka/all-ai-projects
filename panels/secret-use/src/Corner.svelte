<!-- The corner of the window for the secrets and the helpers: the question that waits, a quiet line for each command
  that runs with one and each task that is with a model, and what was refused. It lies over a part of its place and never takes the
  keyboard: he goes on working under it. Over the page of the uses it is the question alone. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { type Asked, askedNow } from "./asked";
  import * as bridge from "./bridge";
  import type { By, Ended, Note, Run, Said } from "./bridge";
  import Command from "./Command.svelte";
  import type { HelperEnded, HelperRun } from "./helperBridge";
  import { cost, H, howWords, noteWords, number, worksWords } from "./helperWords";
  import { notOpened } from "./lockWords";
  import { told } from "./now.svelte";
  import QuestionCard from "./Question.svelte";
  import { aloud, endedWords, othersWords, sinceWords, troubleWords, W } from "./words";

  /** `questions`: over the page of the uses, which shows the rest itself. */
  let { only }: { only?: "questions" } = $props();

  /** So long a line stays after its command has ended, or he would not see a short one at all. */
  const STAYS = 8000;

  let corner: HTMLElement;
  let clock = $state(Date.now());
  onMount(() => told.begin());

  // ---------------------------------------------------------------- the questions

  const questions = $derived(askedNow(told.now));
  let chosen = $state<number>();
  /** He said yes and „Тайни“ is locked: its box stays in front until he has typed the password or closes
   * it, also when the session is gone. */
  let opening = $state.raw<{ question: Asked; said: Said; hello: boolean }>();
  /** The password is on its way: that the question went away with it is no news. */
  let giving = $state(false);
  const gone = $derived(!!opening && !giving && !questions.some((q) => q.number === opening?.question.number));
  const front = $derived(opening?.question ?? questions.find((q) => q.number === chosen) ?? questions[0]);
  let folded = $state(false);
  let problem = $state.raw<{ number: number; words: string }>();
  $effect(() => {
    if (!questions.length) folded = false;
  });
  function next() {
    const at = questions.findIndex((q) => q.number === front?.number);
    chosen = questions[(at + 1) % questions.length]?.number;
  }
  const waiting = $derived(questions.length > 0);
  /** A box of the window is open: under it a question is neither seen nor heard nor answered. */
  let covered = $state(false);
  $effect(() => {
    if (!waiting) return;
    const look = () => (covered = document.querySelector("dialog:modal") !== null);
    look();
    const timer = setInterval(look, 100);
    return () => clearInterval(timer);
  });
  async function answer(question: Asked, said: Said, by?: By) {
    const { number } = question;
    problem = undefined;
    // Before the answer: with it the box goes, and nobody would know that the keyboard was in it. While he
    // types the password it stays, for what he types next is still for the field.
    if (!opening) giveBack();
    giving = !!opening;
    try {
      const heard = await bridge.answer(number, said, by);
      if (heard === "locked" || heard === "lockedWithHello") {
        opening = { question, said, hello: heard === "lockedWithHello" };
        // The key of his answer may still be down: when it is up, the keyboard is to stay in the field.
        waits = false;
      }
      else if (opening && heard === "given") close();
    } catch (why) {
      problem = { number, words: notOpened(why) ?? troubleWords(why) };
    }
    giving = false;
  }
  function close() {
    giveBack();
    opening = problem = undefined;
  }

  // ---------------------------------------------------------------- the reader of the screen

  /** Each question is said once, when it comes, wherever it stands in the row; after the box, if one is
   * open, for nothing under it is read aloud. */
  let said = $state.raw({ words: "", count: 0 });
  const heard = new Set<number>();
  $effect(() => {
    const now = questions;
    if (covered && now.length) return;
    untrack(() => {
      const fresh = now.filter((q) => !heard.has(q.number));
      fresh.forEach((q) => heard.add(q.number));
      const words = fresh.map((q) => aloud(q.title, now.length)).join(" ");
      if (words || !now.length) said = { words, count: said.count + 1 };
    });
  });

  // ---------------------------------------------------------------- the keyboard

  /** Where it was before it came here, for example in a terminal. */
  let before: HTMLElement | undefined;
  function focused({ target }: FocusEvent) {
    const now = target as HTMLElement;
    // A box of the window gives the keyboard back by itself, and then it is gone.
    if (!corner?.contains(now) && !now.closest("dialog:modal")) before = now;
  }
  /** A key is down here. Until it is up it goes nowhere else, or its repeats would be typed there. */
  let down = false;
  let waits = false;
  function toBefore() {
    const now = document.activeElement;
    if ((!now || now === document.body || corner?.contains(now)) && before?.isConnected) before.focus();
  }
  function giveBack() {
    if (!corner.contains(document.activeElement)) return;
    if (down) waits = true;
    else toBefore();
  }
  function release() {
    down = false;
    if (waits) toBefore();
    waits = false;
  }
  function key(e: KeyboardEvent) {
    down = true;
    if (e.key !== "Escape") return;
    // No answer: only the way back. It is not for what lies under the corner either.
    e.preventDefault();
    e.stopPropagation();
    if (opening) close();
    else giveBack();
  }
  /** For a key of the window: brings the keyboard to the question. False when there is none. */
  export function reach() {
    const first = ["[data-body]", "[data-do=unfold]", "button"].map((one) => corner?.querySelector<HTMLElement>(one)).find(Boolean);
    first?.focus();
    return !!first;
  }

  // ---------------------------------------------------------------- what runs, and what has just ended

  /** Also set back when the list goes: from under the mouse it goes without a word to the page. */
  let over = $state(false);
  const ended = $derived(told.now.ended.filter((one) => clock - one.at < STAYS));
  const helped = $derived(told.now.helpers.ended.filter((one) => clock - one.at < STAYS));
  const works = $derived(told.now.helpers.running.length + told.now.helpers.waiting.length > 0);
  $effect(() => {
    void told.now;
    clock = Date.now();
  });
  $effect(() => {
    // Under the mouse nothing goes away.
    if ((!ended.length && !helped.length) || over) return;
    const timer = setInterval(() => (clock = Date.now()), 500);
    return () => clearInterval(timer);
  });
  /** The seconds of what is with a model now. They go on under the mouse too. */
  let now = $state(Date.now());
  $effect(() => {
    if (!told.now.helpers.running.length) return;
    now = Date.now();
    const timer = setInterval(() => (now = Date.now()), 500);
    return () => clearInterval(timer);
  });
  /** By session and secret: what he took back while a line is still here. */
  let taken = $state.raw<ReadonlySet<number>>(new Set());
  async function takeBack(run: Run) {
    giveBack();
    await bridge.takeBack(run.session, run.secrets.map((s) => s.number));
    taken = new Set([...taken, run.number]);
  }
  const lasted = (one: Ended) => Math.max(0, Math.floor((one.at - one.since) / 1000));
  const seconds = (run: HelperRun, at: number) => H.seconds(number(Math.max(0, Math.floor((at - run.since) / 1000))));
  const helpedWords = ({ end }: HelperEnded) => [howWords(end.how), H.seconds(number(end.seconds)), cost(end.cost)].join(" ");
  const notes = $derived(told.now.notes.filter((note) => !note.read));
  const act = (what: Promise<unknown>) => (giveBack(), void what.catch(() => undefined));
</script>

<svelte:document onfocusin={focused} />
<svelte:window onkeyup={release} onblur={release} />

{#snippet line(run: Run, end?: Ended)}
  <li data-run={run.number} data-ended={end ? "" : undefined}>
    <p><span data-title>{run.title}</span> <small data-when>{end ? endedWords(end.how, lasted(end)) : sinceWords(run.since)}</small></p>
    {#if !end}<button type="button" data-control="quiet" data-do="stop" onclick={() => act(bridge.stop(run.number))}>{W.stop}</button>{/if}
    {#if run.not_asked && !taken.has(run.number)}<button type="button" data-control="quiet" data-do="take-back" onclick={() => act(takeBack(run))}>{W.takeBack}</button>{/if}
    <details><summary>{W.which}</summary><Command command={run.command} /></details>
  </li>
{/snippet}

{#snippet task(run: HelperRun, state: string, stops: boolean)}
  <li data-helper={run.number}>
    <p><span data-title>{worksWords(run)}</span> <small data-when>{state}</small></p>
    {#if stops}<button type="button" data-control="quiet" data-do="stop" onclick={() => act(bridge.stop(run.number))}>{H.stop}</button>{/if}
    <details><summary>{H.whichTask}</summary>{run.firstLine}</details>
  </li>
{/snippet}

{#snippet word(note: Note)}
  <li data-note={note.session} data-closed={note.closed || undefined}>
    <p>{note.helper ? noteWords(note.helper) : note.words}</p>
    {#if note.closed}<button type="button" data-control="quiet" data-do="again" onclick={() => act(bridge.letAskAgain(note.session))}>{W.again}</button>{/if}
    <button type="button" data-control="quiet" data-do="read" onclick={() => act(bridge.dismiss(note.session))}>{W.read}</button>
  </li>
{/snippet}

<!-- A new element each time: the same words twice are two questions, and would not be heard again. -->
<p class="aloud" role="status" data-aloud>{#key said}<span>{said.words}</span>{/key}</p>
<div class="over">
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="corner" bind:this={corner} onkeydown={key}>
  {#if front && folded && !opening}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="folded" data-folded onmousedown={(e) => e.preventDefault()}>
      <p>{front.title}{#if questions.length > 1}{" "}<small>{othersWords(questions.length - 1)}</small>{/if}</p>
      <button type="button" data-control="main" data-do="unfold" onclick={() => (folded = false)}>{W.unfold}</button>
    </div>
  {:else if front}
    {#key front.number}
      <QuestionCard
        question={front}
        others={questions.length - 1}
        opening={opening && { gone, close, hello: opening.hello, give: (by) => answer(opening!.question, opening!.said, by) }}
        {covered}
        problem={problem?.number === front.number ? problem.words : ""}
        answer={(said) => void answer(front, said)}
        {next}
        fold={() => ((folded = true), giveBack())}
      />
    {/key}
  {/if}
  {#if !only && (told.now.running.length || ended.length || notes.length || works || helped.length)}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <ul
      aria-label={W.page}
      onpointerenter={() => (over = true)}
      onpointerleave={() => (over = false)}
      {@attach () => () => (over = false)}
      onmousedown={(e) => (e.target as Element).closest("[data-text]") || e.preventDefault()}
    >
      {#each notes as note (`${note.names} ${note.session}`)}{@render word(note)}{/each}
      {#each told.now.running as run (run.number)}{@render line(run)}{/each}
      {#each told.now.helpers.running as run (run.number)}{@render task(run, seconds(run, now), true)}{/each}
      {#each told.now.helpers.waiting as run (run.number)}{@render task(run, H.waits, true)}{/each}
      {#each ended as one (one.number)}{@render line(one, one)}{/each}
      {#each helped as one (one.number)}{@render task(one, helpedWords(one), false)}{/each}
    </ul>
  {/if}
</div>
</div>

<style>
  /* For the reader of the screen alone. */
  .aloud {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* The whole place, which has a `position`. What is under it can be pressed. */
  .over {
    position: absolute;
    inset: 0;
    z-index: 5;
    container-type: size;
    pointer-events: none;
  }

  /* Above, because a session is written to at the bottom. In a low place it may take more of it, for
     the three answers have to be seen, but never all. */
  .corner {
    position: absolute;
    top: 10px;
    right: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: min(470px, 100cqw - 20px);
    max-height: clamp(min(300px, 100cqh - 60px), 68cqh, 640px);
    font-size: 13.5px;
    line-height: 1.4;
  }

  .corner > :global(*) {
    pointer-events: auto;
  }

  .folded,
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 2px var(--control-space);
    padding: 5px 6px 5px 12px;
    border: 1px solid var(--float-line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: var(--f-secret-use-note, 6px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--float, light-dark(#ffffff, #1f1f1f));
    box-shadow: 0 2px 8px var(--shadow, rgb(0 0 0 / 30%));
    color: var(--text, light-dark(#3b3b3b, #cccccc));
  }

  p {
    flex: 1 1 180px;
    margin: 0;
    overflow-wrap: anywhere;
  }

  small {
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-size: 0.93em;
  }

  ul {
    display: grid;
    /* Beside a question about two of them, and only one where the question needs the room. */
    flex: 0 99 auto;
    gap: 6px;
    min-height: 56px;
    max-height: 112px;
    margin: 0;
    padding: 0 0 4px;
    overflow: auto;
    list-style: none;
  }

  ul:only-child {
    max-height: none;
  }

  @container (max-height: 460px) {
    ul:not(:only-child) {
      max-height: 56px;
    }
  }

  details {
    flex: 1 1 100%;
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-size: 0.93em;
  }

  summary {
    width: fit-content;
    border-radius: 3px;
    cursor: pointer;
  }

  summary:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }
</style>
