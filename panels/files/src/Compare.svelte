<!-- What a session changed in a file, or what it proposes for it, beside the text from before.
     Nothing of it reaches the text of the tab before a press, and nothing at all the disk. -->
<script lang="ts">
  import { MergeView } from "@codemirror/merge";
  import { EditorState, Text } from "@codemirror/state";
  import { EditorView } from "@codemirror/view";
  import { onMount, untrack } from "svelte";
  import type { Doc, Docs } from "./docs.svelte";
  import { compared } from "./look";
  import { applied } from "./proposal";
  import { when, W } from "./words";

  let { docs, doc }: { docs: Docs; doc: Doc } = $props();

  interface Sides {
    from: Text;
    to: Text;
    /** Asked when they are drawn: a comparison is not made again for another language. */
    heads: () => [string, string];
    /** Why the proposal cannot be taken, or `null`. */
    why: (() => string) | null;
  }

  const proposal = $derived(doc.face === "proposal" ? (doc.proposals[0] ?? null) : null);
  const text = (all: string) => Text.of(all.split("\n"));

  function disk(): Sides {
    const now = doc.state.doc;
    const { unsaved } = doc;
    return { from: doc.before ?? now, to: now, heads: () => [W.compare.before, unsaved ? W.compare.nowUnsaved : W.compare.now], why: null };
  }
  function offered(p: NonNullable<typeof proposal>): Sides {
    const now = doc.state.doc;
    const to = doc.as === "text" ? applied(now, p) : null;
    const { unsaved, as } = doc;
    const heads = (): [string, string] => [unsaved ? W.compare.yourUnsaved : W.compare.inFile, W.compare.proposal];
    if (to) return { from: now, to, heads, why: null };
    const why = () =>
      as === "failed"
        ? W.compare.notOpen
        : as !== "text"
          ? W.compare.onlyView
          : p.instead
            ? W.compare.moved(p.instead.line)
            : W.compare.changedSince;
    if (p.instead) return { from: text(p.instead.text), to: text(p.text), heads: () => [W.compare.excerptWas, W.compare.proposalForIt], why };
    return { from: now, to: text(p.text), heads, why };
  }

  let place = $state<HTMLElement>();
  let box: HTMLElement;
  let merge: MergeView | null = null;
  let sides = $state.raw<Sides | null>(null);
  /** How many places differed at first, and differ now that some were left as they were. */
  let places = $state(0);
  let left = $state(0);
  const back = $derived(places - left);
  /** The text changed while it was looked at, and the parts had to be chosen anew. */
  let anew = $state(false);
  let copied = $state<string | null>(null);

  /** One part goes back to what stands on the left. */
  function control() {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = "→";
    button.title = proposal ? W.compare.leaveOut : W.compare.putBack;
    button.setAttribute("aria-label", button.title);
    button.dataset.part = "";
    button.dataset.control = "sign";
    // The package takes a part when any button of the mouse goes down, and does not hear the keyboard.
    button.onmousedown = (e) => {
      if (e.isTrusted) e.stopPropagation();
    };
    button.onclick = () => button.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    return button;
  }

  function show(parent: HTMLElement, now: Sides) {
    const side = (label: string) => [compared(label), EditorState.tabSize.of(4)];
    const count = EditorView.updateListener.of((u) => {
      if (!u.docChanged) return;
      left = merge!.chunks.length;
      box.focus(); // the button that was pressed is gone
    });
    const [before, after] = now.heads();
    merge = new MergeView({
      a: { doc: now.from, extensions: side(before) },
      b: { doc: now.to, extensions: [side(after), count] },
      parent,
      collapseUnchanged: { margin: 3, minSize: 8 },
      diffConfig: { scanLimit: 500, timeout: 1000 },
      ...(!now.why && { revertControls: "a-to-b" as const, renderRevertControl: control }),
    });
    // The package draws the buttons in a place of this name by itself, over the forms of the theme.
    const arrows = parent.querySelector(".cm-merge-revert");
    if (arrows) arrows.className = "back";
    places = left = merge.chunks.length;
  }

  // Made again when the text or the proposal is no longer the same.
  $effect(() => {
    void [doc.edits, doc.as, doc.face, doc.unsaved];
    const parent = place;
    const now = proposal ? offered(proposal) : disk();
    if (!parent) return;
    return untrack(() => {
      if (sides && back) anew = true;
      sides = now;
      show(parent, now);
      return () => {
        merge?.destroy();
        merge = null;
      };
    });
  });

  // Not on a button: an Enter that was meant for the text must not take or refuse anything.
  onMount(() => box.focus());

  function again() {
    if (!place || !sides) return;
    merge?.destroy();
    anew = false;
    show(place, sides);
    box.focus();
  }

  const take = () => sides && merge && docs.take(doc, proposal ? sides.from : sides.to, merge.b.state.doc);
  const undo = () => sides && docs.take(doc, sides.to, sides.from);
  const away = () => (doc.face = "text");

  // On the window: after a part was taken, or a button went away, the focus may be nowhere.
  function keys(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented) return;
    const at = document.activeElement;
    if (at !== document.body && !box.contains(at)) return;
    e.preventDefault();
    away();
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(proposal!.text);
      copied = W.compare.copied;
    } catch {
      copied = W.compare.notCopied;
    }
  }
</script>

<svelte:window onkeydown={keys} />

<div class="compare" data-compare={proposal ? "proposal" : "disk"} role="region" tabindex="-1" aria-labelledby="compare-head" bind:this={box}>
  <div class="say">
    {#if proposal}
      <strong id="compare-head">{proposal.instead ? W.compare.proposesExcerpt(proposal.by) : W.compare.proposesFile(proposal.by)}</strong>
      {#if sides?.why}
        <span class="bad" data-why role="alert">{sides.why()} {W.compare.notApplied}</span>
      {:else if !places}
        <span>{W.compare.same}</span>
      {:else}
        <span>{W.compare.whatAccepted}</span>
      {/if}
      {#if proposal.dropped}
        <span data-dropped>{W.compare.dropped(proposal.dropped)}</span>
      {/if}
      {#if doc.proposals.length > 1}<span data-more>{doc.proposals.length === 2 ? W.compare.oneMore : W.compare.more(doc.proposals.length - 1)}</span>{/if}
    {:else}
      <strong id="compare-head">{doc.changed ? W.compare.changedAt(when(doc.changed)) : W.compare.changed}</strong>
      <span>{W.compare.whatPutBack}</span>
    {/if}
    {#if anew}<span class="bad" data-anew role="alert">{W.compare.anew}</span>{/if}
  </div>
  <div class="ways">
    {#if !proposal}
      <button data-control="main" data-way="keep" onclick={take}>{back ? W.compare.keepRest : W.compare.keep}</button>
      <button data-control="quiet" data-way="before" onclick={undo}>{W.compare.previous}</button>
    {:else if sides?.why}
      <button data-control="quiet" data-way="copy" onclick={copy}>{W.compare.copy}</button>
      <button data-control="quiet" data-way="refuse" onclick={() => docs.refuse(doc)}>{W.compare.close}</button>
    {:else}
      {#if places}<button data-control="main" data-way="accept" disabled={!left} onclick={take}>{back ? W.compare.acceptRest : W.compare.accept}</button>{/if}
      <button data-control="quiet" data-way="refuse" onclick={() => docs.refuse(doc)}>{W.compare.refuse}</button>
    {/if}
    <button data-control="quiet" data-way="text" title="Esc" onclick={away}>{W.compare.back}</button>
    <span class="count" role="status" data-places={left}>
      {#if copied}{copied}
      {:else if back}{proposal ? W.compare.leftOut(back, places) : W.compare.putBackSoFar(back, places)}
      {:else if places && !sides?.why}{W.compare.places(places)}{#if places > 1}{" "}{proposal ? W.compare.arrowLeavesOut : W.compare.arrowPutsBack}{/if}{/if}
    </span>
    {#if back}<button data-control="quiet" data-way="again" onclick={again}>{W.compare.again}</button>{/if}
  </div>
  {#if sides}
    <div class="heads">{#each sides.heads() as head, n (n)}<b>{head}</b>{/each}</div>
  {/if}
  <div class="both" bind:this={place}></div>
</div>

<style>
  /* In a low window it scrolls: the buttons and a part of the texts keep their height. */
  .compare {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: auto;
  }
  .compare > :not(.both) {
    flex: none;
  }
  .compare:focus {
    outline: none;
  }
  .say {
    display: grid;
    gap: 2px;
    padding: 10px 14px 4px;
  }
  .say span,
  .count {
    font-size: 13px;
    color: var(--soft);
  }
  .say .bad {
    color: var(--bad);
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--control-space);
    padding: 6px 14px 10px;
  }
  .ways :is([data-way="text"], [data-way="again"]) {
    --control-ink: var(--soft);
    --control-edge: transparent;
  }
  .count {
    margin: 0 6px;
  }
  .heads {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 34px;
    padding: 5px 14px;
    border-block: 1px solid var(--line);
    font-size: 13px;
  }
  .both {
    flex: 1 0 0;
    min-height: 100px;
    overflow: auto;
  }
  /* Between the two texts: the arrows. */
  .both :global(.back) {
    position: relative;
    flex: none;
    width: 34px;
    border-inline: 1px solid var(--line);
  }
  .both :global(.back button) {
    position: absolute;
    left: 4px;
    margin-top: 3px; /* for the ring of the keyboard, where the first line is another */
  }
</style>
