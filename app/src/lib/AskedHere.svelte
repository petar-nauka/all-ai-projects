<!-- A request below its row in „Общ преглед“, whole, with „Веднъж“ and „Откажи“. What the row cannot say whole
  has no „Веднъж“ and opens the session. The press gives back what stood here, and Rust answers only when
  exactly that still waits. -->
<script lang="ts">
  import { visible } from "desk-talk/visible";
  import { W } from "desk-talk/words";
  import { onMount, untrack } from "svelte";
  import { answerHere, type OnRow } from "./answerHere";
  import { A } from "./answerHereWords";

  let { answer, question, session, open, give = answerHere }: { answer: OnRow; question: string | null; session: number; open: () => void; give?: typeof answerHere } = $props();
  const seen = $derived(answer.seen);
  const who = $derived(answer.who);
  const is = $derived(JSON.stringify(seen));

  /** So long does it stand still in one place before a press can be an answer to it. */
  const STILL = 1000;
  const LOOK = 200;
  let box = $state<HTMLElement>();
  let still = $state(false);
  /** What was answered here and has not gone yet. */
  let given = $state<string | null>(null);
  let problem = $state("");
  const ready = $derived(still && given !== is);

  let timer: ReturnType<typeof setTimeout>;
  function arm() {
    still = false;
    clearTimeout(timer);
    timer = setTimeout(() => (still = true), STILL);
  }
  let stood: [number, number] | undefined;
  /** Whether it is elsewhere than at the last look. The rows come and go by themselves. */
  function moved() {
    const now = box?.getBoundingClientRect();
    const was = stood;
    stood = now && [now.left, now.top];
    return !!now && !!was && Math.hypot(now.left - was[0], now.top - was[1]) > 1;
  }
  onMount(() => {
    const looks = setInterval(() => moved() && arm(), LOOK);
    return () => (clearInterval(looks), clearTimeout(timer));
  });
  // Another request, or the same one with something new in it, has not been read yet.
  $effect(() => {
    void is;
    untrack(arm);
  });

  async function press(allows: boolean) {
    if (moved()) return arm();
    if (!ready || (allows && !answer.may)) return;
    const what = is;
    given = what;
    problem = "";
    try {
      await give(session, $state.snapshot(seen), allows);
    } catch (why) {
      problem = String(why);
      if (given === what) given = null;
      arm();
    }
  }
  /** A key that is held down says nothing: it was meant for something else. */
  const once = (e: KeyboardEvent) => e.repeat && (e.key === "Enter" || e.key === " ") && e.preventDefault();
</script>

<!-- A press that brings the window in front is not an answer. -->
<svelte:window onfocus={arm} />
<svelte:document onvisibilitychange={arm} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section bind:this={box} data-asked={session} data-ready={ready} aria-label={W.request[seen.kind](who)} onkeydown={once}>
  <p class="what">{W.request[seen.kind](who)}{#if seen.helper}{" "}<span class="warn" data-is="helper">{A.helper(who)}</span>{/if}</p>
  {#if seen.command}
    <pre data-is="command">{visible(seen.command)}</pre>
  {:else if seen.kind === "files" && seen.files.length}
    <ul data-is="files">
      {#each seen.files as file, i (i)}<li><code>{visible(file)}</code></li>{/each}
      {#if seen.others}<li>{A.others(seen.others)}</li>{/if}
    </ul>
  {:else if seen.kind === "files"}
    <p class="warn">{W.request.noChanges(who)}</p>
  {:else if question}
    <p class="cut"><code>{visible(question)}</code></p>
  {/if}
  {#if seen.folder}<p class="soft">{W.request.folder} <code>{visible(seen.folder)}</code></p>{/if}
  {#if seen.reason}<p class="soft">{W.request.reason(who, visible(seen.reason))}</p>{/if}
  {#if seen.why}<p class="warn" data-is="why">{A[seen.why]}</p>{/if}
  {#if seen.ends}
    <p class={seen.behind ? "warn" : "soft"} data-is="ends">{seen.behind ? A.endsAll(who, seen.behind) : A.ends(who)}</p>
  {:else if seen.behind}
    <p class="soft" data-is="behind">{A.behind(seen.behind)}</p>
  {/if}
  {#if problem}<p class="warn" role="alert">{problem}</p>{/if}
  <div class="buttons">
    {#if answer.may}<button data-control="main" data-do="once" aria-disabled={!ready} title={A.onceHint} onclick={() => press(true)}>{A.once}</button>{/if}
    <button data-control="quiet" data-do="deny" aria-disabled={!ready} title={seen.ends ? A.ends(who) : W.request.denyHint(who)} onclick={() => press(false)}>{A.deny}</button>
    {#if !answer.may}<button data-control="quiet" data-do="open" onclick={open}>{seen.kind === "files" ? A.changes : A.open}</button>{/if}
  </div>
</section>

<style>
  section {
    padding: 2px 12px 8px calc(20px + 1.2em);
    border-bottom: 1px solid var(--line);
  }
  p {
    margin: 2px 0;
    overflow-wrap: anywhere;
  }
  /* Whole: what does not fit in a line goes on in the next one, and nothing is cut. */
  pre {
    margin: 4px 0;
    padding: 6px 8px;
    background: var(--card);
    border: 1px solid var(--line);
    font: 13px/1.45 "Cascadia Mono", Consolas, monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  ul {
    margin: 4px 0;
    padding: 0;
    list-style: none;
    overflow-wrap: anywhere;
  }
  .soft {
    color: var(--soft);
  }
  .warn {
    color: var(--bad);
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--control-space);
    margin-top: 6px;
  }
</style>
