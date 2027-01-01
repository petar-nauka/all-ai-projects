<!-- One question, for a secret or for a helper. It never takes the keyboard by itself. Its buttons work a second after it is seen,
  and the two that say yes only after the end of what is asked was on the screen. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Asked } from "./asked";
  import type { By, Question, Said } from "./bridge";
  import Command from "./Command.svelte";
  import HelperTask from "./HelperTask.svelte";
  import Password from "./Password.svelte";
  import { leftWords, mixedIn, mixedWords, othersWords, placeWords, W } from "./words";

  type Props = {
    question: Asked;
    others: number;
    covered: boolean;
    problem: string;
    answer: (said: Said) => void;
    next: () => void;
    fold: () => void;
    /** He said yes and „Тайни“ is locked. `gone`: the session waits no more. */
    opening?: { gone: boolean; hello: boolean; give: (by: By) => Promise<void>; close: () => void };
  };
  let { question, others, covered, problem, answer, next, fold, opening }: Props = $props();
  const own = $props.id();

  /** So long is it on the screen before a press can be an answer to it. */
  const SEEN = 1000;
  let long = $state(false);
  const ready = $derived(long && !covered);
  let read = $state(false);
  let timer: ReturnType<typeof setTimeout>;
  function arm() {
    long = false;
    clearTimeout(timer);
    timer = setTimeout(() => (long = true), SEEN);
  }
  let clock = $state(Date.now());
  onMount(() => {
    const ticks = setInterval(() => (clock = Date.now()), 5000);
    return () => (clearTimeout(timer), clearInterval(ticks));
  });
  // Also when a box over it has closed: the second press of a double one would land here.
  $effect(() => {
    if (!covered) arm();
  });

  /** Under the command stands a point. When it is seen, the command was seen to its end. */
  function end(point: HTMLElement) {
    const sight = new IntersectionObserver((all) => {
      if (!all.some((one) => one.isIntersecting)) return;
      read = true;
      sight.disconnect();
    });
    sight.observe(point);
    return () => sight.disconnect();
  }

  const mixed = $derived(question.secret ? mixedIn(question.secret.command) : []);
  const left = $derived(question.until - clock);
  let answered = false;
  function press(said: Said) {
    if (answered || !ready || (said !== "no" && !read)) return;
    answered = true;
    answer(said);
  }
  // What was refused by the window may be pressed again.
  $effect(() => {
    if (problem) untrack(() => (answered = false));
  });
  // Back from the password: he may say something else.
  $effect(() => {
    if (!opening) untrack(() => (answered = false));
  });
  /** A key that is held down says nothing: it was meant for something else. */
  const once = (e: KeyboardEvent) => e.repeat && (e.key === "Enter" || e.key === " ") && e.preventDefault();
</script>

<!-- A press that brings the window in front is not an answer. -->
<svelte:window onfocus={arm} />
<svelte:document onvisibilitychange={arm} />

{#snippet withSecret({ project, folder, code, warnings, command, files }: Question)}
  <p data-place>{placeWords(project)} <code data-text>{folder}</code></p>
  {#if code}<p class="code" data-warning>{warnings[0]}</p>{/if}
  <p class="soft">{W.command}:</p>
  <Command {command} />
  {@render endOfIt()}
  {#if mixed.length}<p class="mixed" data-mixed-words>{mixedWords(mixed)}</p>{/if}
  {#each files as file, i (i)}<p data-file>{file}</p>{/each}
  {#each warnings.slice(code ? 1 : 0) as warning, i (i)}<p class="soft" data-warning>{warning}</p>{/each}
{/snippet}
{#snippet endOfIt()}<span class="end" data-end-of-command {@attach end}></span>{/snippet}

<!-- The keyboard stays where it was also when a button is pressed with the mouse. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
  class="question"
  data-question={question.number}
  data-ready={ready}
  data-read={read}
  aria-labelledby="{own}-title"
  onkeydown={once}
  onmousedown={(e) => (e.target as Element).closest("[data-text],input") || e.preventDefault()}
>
  <header>
    <h2 id="{own}-title" data-title>{question.title}</h2>
    {#if !opening}<button type="button" data-control="quiet" data-do="fold" onclick={fold}>{W.fold}</button>{/if}
    {#if others && !opening}
      <p class="others"><span data-others>{othersWords(others)}</span> <button type="button" data-control="quiet" data-do="next" onclick={next}>{W.next}</button></p>
    {/if}
  </header>

  <!-- With the keyboard on it the arrows move it. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class="body" role="region" aria-label={question.label} tabindex="0" data-body>
    {#if question.secret}
      {@render withSecret(question.secret)}
    {:else if question.helper}
      <HelperTask question={question.helper} end={endOfIt} />
    {/if}
    {#if !opening?.gone}<p class="soft" data-left>{leftWords(left)}</p>{/if}
  </div>

  <footer>
    {#if opening}
      <Password {...opening} {problem} />
    {:else}
      {#if problem}<p class="problem" role="alert" data-problem>{problem}</p>{/if}
      {#if !read}<p data-to-the-end>{question.toTheEnd}</p>{/if}
      <div class="ways">
        <button type="button" data-control="main" data-do="once" aria-disabled={ready && read ? undefined : true} onclick={() => press("once")}>{question.yes}</button>
        {#if question.untilTheEnd}
          <button type="button" data-control="quiet" data-do="until-the-end" aria-disabled={ready && read ? undefined : true} aria-describedby="{own}-until" onclick={() => press("untilTheEnd")}>{W.untilTheEnd}</button>
        {/if}
        <button type="button" data-control="quiet" data-do="no" aria-disabled={ready ? undefined : true} onclick={() => press("no")}>{question.no}</button>
      </div>
      {#if question.without}<p class="soft" data-without>{question.without}</p>{/if}
      {#if question.untilTheEnd}<p class="soft" id="{own}-until" data-until>{question.untilTheEnd}</p>{/if}
    {/if}
  </footer>
</section>

<style>
  .question {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border: 1px solid var(--float-line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: var(--f-secret-use-box, 10px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--float, light-dark(#ffffff, #1f1f1f));
    box-shadow: var(--f-secret-use-shadow, 0 8px 28px var(--shadow, rgb(0 0 0 / 30%)));
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    /* Only in a place that is too low even for the answers. */
    overflow: auto;
  }

  header {
    display: grid;
    flex: none;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: baseline;
    padding: 8px 6px 4px 14px;
  }

  h2 {
    margin: 0;
    font-size: 1.05em;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .others,
  .soft {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  .others {
    grid-column: 1 / -1;
    font-size: 0.93em;
  }

  .body {
    display: grid;
    flex: 0 1 auto;
    align-content: start;
    gap: 5px;
    min-height: 60px;
    padding: 2px 14px 8px;
    overflow: auto;
    overscroll-behavior: contain;
  }

  .body:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: -2px;
  }

  .body code {
    font: 0.93em/1.4 Consolas, "Cascadia Mono", monospace;
    user-select: text;
  }

  .end {
    height: 1px;
    margin-top: -5px;
  }

  .code {
    font-weight: 600;
  }

  .mixed {
    color: var(--wait, light-dark(#855f00, #cca700));
    font-weight: 600;
  }

  footer {
    display: grid;
    flex: none;
    gap: 4px;
    padding: 7px 14px 8px;
    border-top: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 6px var(--control-space);
  }

  footer .soft {
    font-size: 0.9em;
  }

  .problem {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
