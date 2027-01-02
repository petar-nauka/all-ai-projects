<!-- One task, large, in the order of the questions that he has: what, how much it takes, what changes, what happens if
  not, the steps, the text or the choices, what comes after. -->
<script lang="ts">
  import { copy as toClipboard } from "../../../../panels/talk/src/copy";
  import { onMount, untrack } from "svelte";
  import { dayWords, fits, hourWords, inLine, type Board, type Placed, type Said, shown, signOf, type What } from "./board";
  import BoardText from "./BoardText.svelte";
  import { STILL } from "./boards.svelte";
  import { opens } from "./open";
  import { T } from "./words";

  interface Props {
    board: Board;
    one: Placed;
    /** What he has said of this very text already. */
    said?: ReturnType<Said["get"]>;
    /** The name of the session that gets it. Null: the buttons send nothing. */
    who: string | null;
    words: string;
    write: (words: string) => void;
    /** Null, or why nothing of it goes. */
    press: (what: What) => string | null;
    /** Nothing when there is no other for today. */
    pass?: () => void;
    read: (file: string) => void;
    open: (to: string) => void;
  }
  let { board, one, said, who, words, write, press, pass, read, open }: Props = $props();

  const task = $derived(one.task);
  const topic = $derived(board.topics.find((t) => t.id === task.topic)?.name);
  const path = $derived(board.paths.find((p) => p.task === task.id && task.id));
  const where = $derived([task.where?.label, task.where?.session && `„${task.where.session}“`].filter(Boolean).join(", "));
  const hasText = $derived(!!task.copy.text.trim());
  const source = $derived(task.source && opens(task.source));
  /** The verb in the colour of the program, when the title begins with it. */
  const verb = $derived(task.kind && task.title.startsWith(`${task.kind} `) ? task.kind : "");
  let copied = $state("");

  /** So long does a text stand here before a press can be an answer to it: the second half of a double press is meant
   * for the one before it. As with an answer from „Общ преглед“. */
  let ready = $state(false);
  let timer: ReturnType<typeof setTimeout>;
  function arm() {
    ready = false;
    clearTimeout(timer);
    timer = setTimeout(() => (ready = true), STILL);
  }
  onMount(() => () => clearTimeout(timer));
  const sign = $derived(signOf(task));
  $effect(() => {
    void sign;
    untrack(arm);
  });
  let problem = $state<string | null>(null);
  /** Whether it is on its way. */
  function say(what: What): boolean {
    if (!ready) return false;
    problem = press(what);
    return !problem;
  }
  /** A key that is held down says nothing. */
  const once = (e: KeyboardEvent) => e.repeat && (e.key === "Enter" || e.key === " " && !(e.target instanceof HTMLInputElement)) && e.preventDefault();
  const long = (text: string) => !fits(task.title, { kind: "answer", text });

  function copy() {
    copied = toClipboard(shown(task.copy.text)) ? T.copied : T.notCopied;
    setTimeout(() => (copied = ""), 2500);
  }
  function own(e: SubmitEvent) {
    e.preventDefault();
    if (!who || !words.trim() || long(words)) return;
    // What did not go stays in the field.
    if (say({ kind: "answer", text: words, own: true })) write("");
  }
  const DRAWN: Record<string, string> = { done: "done", you: "turn", "next-you": "mine" };
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<article data-task={one.key} data-when={task.when} data-ready={ready} onkeydown={once}>
  <p class="meta">
    {#if topic}<span>{topic}</span>{/if}
    {#if task.effort}<span>{T.wants(task.effort)}</span>{/if}
    {#if task.due}<span class="due">{T.due(dayWords(task.due))}</span>{/if}
    {#if task.stale}<span class="wait">{T.stale(dayWords(task.stale))}</span>{/if}
  </p>
  <h3>{#if verb}<span class="verb">{verb}</span>{/if}{inLine(task.title).slice(verb.length)}</h3>
  {#if said}<p class="good" data-what="said">{T.said[said.what](hourWords(said.at, Date.now()))}</p>{/if}
  {#if task.why}<p class="why">{shown(task.why)}</p>{/if}
  {#if task.if_not}<p><b>{T.ifNot}</b> <span class="soft">{shown(task.if_not)}</span></p>{/if}
  {#if task.numbers.length}
    <ul class="numbers">{#each task.numbers as { n, t }, i (i)}<li><b>{shown(n)}</b> <span class="soft">{shown(t)}</span></li>{/each}</ul>
  {/if}
  <!-- Those of a choice say where to put the answer, and here it goes by itself. -->
  {#if task.steps.length && !task.choices.length}<ol>{#each task.steps as step, i (i)}<li>{shown(step)}</li>{/each}</ol>{/if}
  {#if where}<p><b>{T.where}</b> <span class="soft">{shown(where)}</span></p>{/if}

  {#each task.choices as choice, i (i)}
    <div class="pick">
      <button data-row data-do="choose" disabled={!who || !!choice.copy.fault || !choice.copy.text.trim() || long(choice.copy.text)} aria-disabled={!ready} onclick={() => say({ kind: "answer", text: choice.copy.text, file: !!choice.copy.from })}>
        <kbd aria-hidden="true">{i + 1}</kbd><b>{shown(choice.label)}</b>{#if choice.best}<em>{T.best}</em>{/if}
      </button>
      <div>
        {#if choice.means}<p>{shown(choice.means)}</p>{/if}
        <BoardText copy={choice.copy} {read} lead={T.willGo} />
        {#if long(choice.copy.text)}<p class="wait" data-what="long">{T.tooLong}</p>{/if}
      </div>
    </div>
  {/each}
  {#if task.because}<p><b>{T.because}</b> <span class="soft">{shown(task.because)}</span></p>{/if}

  {#if (hasText || task.copy.from) && !task.choices.length}
    <div class="ready">
      {#if hasText}
        <p class="act"><button data-control="main" data-do="copy" onclick={copy}>{T.copy}</button><span class="soft" role="status">{copied}</span></p>
      {/if}
      <BoardText copy={task.copy} {read} />
    </div>
  {/if}

  <form onsubmit={own}>
    <input aria-label={T.ownWords} placeholder={T.ownWords} value={words} oninput={(e) => write(e.currentTarget.value)} />
    <button type="submit" data-control={task.choices.length ? "main" : "quiet"} data-do="own" disabled={!who || !words.trim() || long(words)} aria-disabled={!ready}>{T.send}</button>
  </form>
  {#if long(words)}<p class="wait" role="status">{T.tooLong}</p>{/if}
  {#if problem}<p class="wait" role="alert">{problem}</p>{/if}

  {#if task.after}<p class="over"><b>{T.after}</b> <span class="soft">{shown(task.after)}</span></p>{/if}
  {#if path?.stations.length}
    <ol class="path" aria-label={path.name}>
      {#each path.stations as { t, who: whose, when, s }, i (i)}
        <li class={DRAWN[s] ?? "next"}><span>{shown(t)}</span><small>{[whose || (s === "you" || s === "next-you" ? T.you : ""), dayWords(when)].filter(Boolean).map(shown).join(", ")}</small></li>
      {/each}
    </ol>
  {/if}
  {#if task.ask.length}
    <p class="act">
      <b>{T.askMe}</b>
      {#each task.ask as question, i (i)}<button data-control="quiet" data-do="ask" disabled={!who} aria-disabled={!ready} onclick={() => say({ kind: "ask", text: question })}>{shown(question)}</button>{/each}
    </p>
  {/if}
  <p class="act">
    {#if !task.choices.length}
      <button data-control={hasText ? "quiet" : "main"} data-do="done" disabled={!who} aria-disabled={!ready} onclick={() => say({ kind: "done" })}>{pass ? T.finished : T.finishedAlone}</button>
    {/if}
    {#if pass}<button data-control="quiet" data-do="pass" aria-disabled={!ready} onclick={() => ready && pass()}>{T.pass}</button>{/if}
    {#if source}<button data-control="quiet" data-do="source" title={source} onclick={() => open(task.source)}>{T.source}</button>{/if}
  </p>
  {#if who && !task.choices.length}<p class="soft">{T.finishedSays(who)}</p>{/if}
  {#if task.more.length || (task.choices.length && task.steps.length)}
    <details>
      <summary>{T.details}</summary>
      <ul>{#each [...(task.choices.length ? task.steps : []), ...task.more] as row, i (i)}<li>{shown(row)}</li>{/each}</ul>
    </details>
  {/if}
</article>

<style>
  article {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 11px;
    padding: 16px 20px;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  p,
  h3,
  ol,
  ul {
    margin: 0;
    overflow-wrap: anywhere;
  }
  ol,
  ul {
    padding-inline-start: 22px;
  }
  .soft,
  .meta {
    font-size: 13px;
    color: var(--soft);
  }
  .wait {
    color: var(--wait);
  }
  .good {
    color: var(--good);
  }
  .meta,
  .act,
  .numbers {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 14px;
  }
  .act {
    gap: 6px 8px;
  }
  /* A question is as long as the session wrote it. */
  .act > button {
    max-width: 100%;
    white-space: normal;
    overflow-wrap: anywhere;
    text-align: start;
  }
  .numbers {
    padding: 0;
    list-style: none;
  }
  .due {
    padding: 0 7px;
    border: 1px solid var(--soft);
    border-radius: var(--f-small-corner);
  }
  h3 {
    font-size: 24px;
    font-weight: 600;
    line-height: 1.2;
  }
  .verb {
    color: var(--accent);
  }
  .why {
    font-size: 16px;
  }
  .pick {
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
  }
  .pick > button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 13px 4px;
    border: 0;
    border-radius: var(--f-note-corner);
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }
  .pick > button:disabled {
    cursor: default;
  }
  .pick:hover:has(> button:enabled) {
    background: var(--hover);
  }
  .pick > button:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
  .pick > div {
    display: grid;
    gap: 4px;
    padding: 0 13px 9px 43px;
  }
  kbd {
    flex: none;
    min-width: 20px;
    border: 1px solid var(--line);
    border-radius: var(--f-small-corner);
    font-family: inherit;
    font-size: 12px;
    font-weight: 600;
    line-height: 19px;
    text-align: center;
    color: var(--soft);
  }
  em {
    margin-inline-start: auto;
    font-size: 12px;
    font-style: normal;
    font-weight: 600;
    color: var(--accent);
  }
  .ready {
    display: grid;
    gap: 8px;
    padding: 12px 14px;
    border-radius: var(--f-note-corner);
    background: var(--page);
  }
  form {
    display: flex;
    gap: 8px;
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 5px 11px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font-size: 14px;
  }
  .over {
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  .path {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 14px;
    padding: 0;
    list-style: none;
    font-size: 13px;
  }
  .path li {
    flex: 1 1 90px;
    display: grid;
    align-content: start;
    gap: 2px;
    padding-top: 5px;
    border-top: 3px solid var(--line);
  }
  .path .done {
    border-color: var(--soft);
  }
  .path .turn {
    border-color: var(--accent);
    font-weight: 600;
  }
  .path .mine {
    border-top-style: dashed;
    border-color: var(--accent);
  }
  .path small {
    font-weight: 400;
    color: var(--soft);
  }
  summary {
    font-size: 13px;
    cursor: pointer;
  }
</style>
