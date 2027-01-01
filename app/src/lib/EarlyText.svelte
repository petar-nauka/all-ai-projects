<!-- The place of the keyboard from the press on „Пусни“ until the program can hear. It is not seen while
  it is empty, and not in a start that is over at once. The text goes to the program as one paste, with no
  Enter, and only when the program has said that it understands a paste: typed, it could answer a question. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { earlyAt, given, PATIENCE, PAUSE, rest, SEEN_AFTER } from "./early.svelte";
  import type { Terminal } from "./terminals";
  import { W } from "./words";

  /** `starts`: the button was pressed, and what comes before the terminal is still being asked. */
  let { place, program, terminal, starts }: { place: string; program: string; terminal: Terminal | undefined; starts: boolean } = $props();

  const early = $derived(earlyAt(place));
  const coming = $derived(starts || terminal?.stage === "starting");
  const alive = $derived(!coming && terminal?.stage === "alive");
  let seen = $state(false);
  let late = $state(false);
  let copied = $state<boolean>();
  let field = $state<HTMLTextAreaElement>();
  /** It stays until the keyboard has been handed on: one that goes with it is nowhere again. */
  let holds = $state(false);

  // Only the keyboard that the press has left behind: on its button, or nowhere.
  const takes = (field: HTMLTextAreaElement) => {
    const now = document.activeElement;
    const here = field.closest("article");
    if (untrack(() => coming) && (!now || now === document.body || here?.contains(now))) field.focus();
  };
  /** The old text above hears nothing: a press in it would leave the keyboard where all is lost. */
  const deaf = (e: FocusEvent) => {
    if (coming && field && e.target instanceof Element && e.target.closest(".xterm") && field.closest("article")?.contains(e.target)) field.focus();
  };

  function leaves(text = "") {
    // Also on its buttons: they go with it.
    const had = !!field?.closest(".early")?.contains(document.activeElement);
    early.is(text);
    if (text) return;
    [seen, late, copied, holds] = [false, false, undefined, false];
    if (had) terminal?.focus();
  }

  $effect(() => {
    if (coming) holds = true;
    else if (!alive && !early.text) holds = false;
  });

  // The program is there: at once without a text, else in the first pause of the typing.
  $effect(() => {
    if (!alive || !terminal) return;
    const [to, one, since] = [terminal, early, performance.now()];
    let on = true;
    const give = async () => {
      while (on) {
        const text = given(one.text);
        if (!text) return leaves();
        if (performance.now() - one.last >= PAUSE) {
          const sent = one.text;
          const answer = await to.put(text);
          if (answer === "pasted") {
            // It has gone, also when this view has left the page meanwhile.
            if (!on) return one.is(rest(one.text, sent));
            leaves(rest(one.text, sent));
            continue;
          }
          if (answer === "notRunning") return;
          if (on && performance.now() - since > PATIENCE) late = true;
        }
        await new Promise((r) => setTimeout(r, 50));
      }
    };
    untrack(() => void give());
    return () => (on = false);
  });

  $effect(() => {
    if (!early.text) return void (seen = false);
    // What did not go anywhere is said at once.
    const left = coming || alive ? early.first + SEEN_AFTER - performance.now() : 0;
    const timer = setTimeout(() => (seen = true), Math.max(0, left));
    return () => clearTimeout(timer);
  });

  const says = $derived(
    !coming && !alive
      ? W.early.notRunning(program)
      : late
        ? W.early.late(program)
        : W.early.waits(program),
  );
  const copy = () =>
    navigator.clipboard.writeText(given(early.text)).then(
      () => (copied = true),
      () => (copied = false),
    );
</script>

<svelte:window onfocusin={deaf} />

{#if coming || holds || early.text}
  <div class={["early", { seen }]} data-what="early" data-seen={seen}>
    <div class="card">
      <p role="status">{seen ? says : ""}</p>
      <textarea
        bind:this={field}
        bind:value={() => early.text, (text) => early.is(text)}
        rows={Math.min(6, early.text.split("\n").length)}
        aria-label={W.early.field(program)}
        autocomplete="off"
        spellcheck="false"
        onkeydown={(e) => {
          // The Enter that pressed the button may still be down.
          if (e.key === "Enter" && e.repeat) e.preventDefault();
        }}
        {@attach takes}
      ></textarea>
      {#if seen}
        <div class="does">
          <button type="button" data-control="quiet" data-do="early-copy" onclick={copy}>{W.early.copy}</button>
          <button type="button" data-control="quiet" data-do="early-drop" onclick={() => leaves()}>{W.early.drop}</button>
          <span role="status">{copied === undefined ? "" : copied ? W.early.copied : W.early.notCopied}</span>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  /* It hangs over the foot of the session and moves nothing: with a room of its own the terminal, and the
   * program in it, would change their size twice in a start. */
  .early {
    flex: none;
  }
  /* What the terminal asks or says at its foot has that place, and the text stands above it. In a session
   * too low for both the question lies over the text. */
  :global(article .place > :is(.question, .notice.low)),
  :global(article [data-what="asks-key"]) {
    anchor-name: --terminal-asks;
  }
  .card {
    position: absolute;
    /* The question about a key stands in the page of the session, that is scrolled. */
    position-anchor: --terminal-asks;
    inset: auto 14px calc(anchor(--terminal-asks top, 6px) + 8px);
    z-index: 18;
    display: grid;
    gap: 6px;
    padding: 10px 12px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-float-corner);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-float-shadow);
  }
  /* Not seen, it still has the keyboard. */
  .early:not(.seen) .card {
    opacity: 0;
    pointer-events: none;
  }
  p,
  span {
    margin: 0;
    font: var(--f-small-letters);
    color: var(--soft);
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    resize: none;
    padding: 6px 9px;
    border: 1px solid var(--field-line);
    border-radius: var(--f-note-corner);
    background: var(--field);
    color: var(--on-field);
    font: inherit;
    font-size: 14px;
  }
  .does {
    display: flex;
    align-items: center;
    gap: 6px var(--control-space);
  }
</style>
