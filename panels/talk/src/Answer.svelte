<!-- An answer: drawn as formatted text, with the exact text one press away. -->
<script lang="ts">
  import { copy, copyWritten } from "./copy";
  import Formatted from "./Formatted.svelte";
  import { blocks } from "./markdown";
  import { codeQuoted, passages } from "./quote";
  import Sign, { type Signs } from "./Sign.svelte";
  import type { Answer } from "./view";
  import { asWritten, visible } from "./visible";
  import { answeredBy, W } from "./words";

  let { entry, who, speaks, over, link, sign }: { entry: Answer; who: string; speaks: string; over: boolean; link: (address: string) => void; sign?: Signs } = $props();

  /** Letters. A longer text is shown as it was written: the window would stop while it is drawn. */
  const MOST = 1_000_000;
  let asked = $state(false);
  const long = $derived(entry.text.length > MOST);
  const exact = $derived(asked || long);

  /** A passage of the exact text. What is taken out of a block of code gets a fence of its own. */
  function exactly(place: HTMLElement) {
    passages.set(place, (selected) => {
      const before = document.createRange();
      before.setStart(place, 0);
      before.setEnd(selected.startContainer, selected.startOffset);
      const at = asWritten(before.toString(), entry.text).length;
      const passage = asWritten(selected.toString(), entry.text);
      const block = long ? undefined : blocks(entry.text).find((one) => one.code !== undefined && one.from <= at && at + passage.trimEnd().length <= one.to);
      const whole = block && entry.text.slice(block.from, block.to).trim();
      if (!whole || whole === passage.trim()) return passage.trim();
      return codeQuoted(passage, /^[`~]{3,}[ \t]*([^\s`]*)/.exec(whole)?.[1] ?? "");
    });
  }

  /** What the last press on „Копирай“ did, for a moment. */
  let copied = $state("");
  let quiet: ReturnType<typeof setTimeout> | undefined;
  function give() {
    copied = copy(entry.text) ? W.copied : W.notCopied;
    clearTimeout(quiet);
    quiet = setTimeout(() => (copied = ""), 1500);
  }
</script>

<article class="answer" data-over={over} data-speaks={speaks} data-heard={W.itSaid(speaks)}>
  {#if exact}
    {#if long}<p class="soft">{W.answer.long}</p>{/if}
    <pre class="exact" {@attach exactly} oncopy={(e) => copyWritten(e, entry.text)}>{visible(entry.text)}</pre>
  {:else}
    <Formatted text={entry.text} {over} {link} />
  {/if}
  {#if over && entry.text}
    <div class="under">
      <button data-control={sign ? "sign" : "quiet"} data-do="copy" aria-label={W.answer.copy} title={W.answer.copyHint(who)} onclick={give}><Sign name="copy" {sign} words={W.copy} /></button>
      <span class="copied" data-is="copied" role="status">{copied}</span>
      {#if !long}
        <button data-control="quiet" data-do="exact" title={asked ? W.answer.formattedHint : W.answer.exactHint(who)} onclick={() => (asked = !asked)}>{asked ? W.answer.formatted : W.answer.exact}</button>
      {/if}
      {#if entry.by}<span class="soft" data-is="by">{answeredBy(entry.by)}</span>{/if}
    </div>
  {/if}
</article>

<style>
  .answer {
    position: relative;
    min-width: 0;
    padding: var(--f-talk-row-pad, 0);
    border-bottom: var(--f-talk-row-line, 0 none);
  }

  /* As before what the person sent: `Bubble.svelte`. */
  .answer::after {
    content: attr(data-speaks) / "";
    display: var(--f-talk-name, none);
    position: absolute;
    inset: var(--f-talk-name-at, 0 auto auto 0);
    color: var(--soft, light-dark(#59626e, #a3acb8));
    font: var(--f-talk-name-letters, inherit);
    letter-spacing: var(--f-talk-name-space, normal);
    text-transform: var(--f-talk-name-case, none);
  }

  /* Only heard: on the screen the place and the colour say who speaks. Nobody selects or copies it. */
  .answer::before {
    content: attr(data-heard);
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .exact {
    margin: 0;
    font: 13px/1.5 "Cascadia Mono", Consolas, monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .under {
    --control-ink: var(--soft, light-dark(#59626e, #a3acb8));
    --control-edge: transparent;
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0 var(--control-space, 4px);
    margin: 2px 0 0 -6px;
    font-family: var(--f-talk-under-family, inherit);
    font-size: var(--f-talk-under-size, 0.87em);
    user-select: none;
  }

  .under .soft {
    margin-left: 6px;
  }

  /* It stays one line while its words have room. First the empty space in it gives, then it goes to
   * the left, where the look has a place there; only then who answered goes on a second line, whole.
   * A line breaks by the least that its parts take, and what is left over they get back: so with room,
   * and on two lines, it is drawn as if nothing could give. */
  @supports (max-width: calc-size(max-content, size + 1px)) {
    .under {
      --give: var(--f-talk-under-give, 0);
      --aside: var(--f-talk-under-aside, 0px);
      --pad: var(--control-pad, 10px);
      --least-pad: calc(var(--pad) - var(--give) * max(0px, var(--pad) - 4px));
      --side: max(24px, var(--control-height, 24px));
      --space: var(--control-space, 4px);
      column-gap: 0;
    }

    .under::before,
    .under::after {
      content: "";
    }

    /* The last that gives: what is left over is for it first. */
    .under::before {
      flex: 1000 0 0;
      max-width: var(--aside);
    }

    .under > :global([data-do="copy"]) {
      margin-left: calc(-1 * var(--aside));
    }

    /* Never under 24 wide. */
    .under > :global([data-do="copy"][data-control="sign"]) {
      flex: 1 0 calc(var(--side) - var(--give) * (var(--side) - 24px));
      max-width: var(--side);
    }

    .under > :global([data-do="exact"]) {
      --control-pad: var(--least-pad);
      flex: 1 0 auto;
      max-width: calc-size(max-content, size + 2 * (var(--pad) - var(--least-pad)));
      margin-left: var(--space);
    }

    /* The space before who answered. */
    .under::after {
      flex: 1 0 calc(var(--space) - var(--give) * max(0px, var(--space) - 2px));
      order: 1;
      max-width: var(--space);
    }

    .under .soft {
      order: 2;
    }
  }

  /* Above the button that was pressed: nothing beside it moves. */
  .copied {
    position: absolute;
    bottom: calc(100% + 2px);
    left: 0;
    pointer-events: none;
  }

  .copied:not(:empty) {
    padding: 1px 8px;
    border: 1px solid var(--float-line, var(--line, light-dark(#d9dde3, #343a43)));
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
  }
</style>
