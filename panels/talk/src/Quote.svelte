<!-- „Цитирай“ beside the text of an answer that is selected, and the key that does the same. It gives
  the passage to the line for writing. -->
<script lang="ts">
  import { talkKeys } from "./keys.svelte";
  import { passages } from "./quote";
  import { W } from "./words";

  type Given = {
    /** The conversation: what is selected elsewhere is not of it. */
    list: HTMLElement | undefined;
    give: (passage: string) => void;
  };
  let { list, give }: Given = $props();

  /** Where the button stands, in pixels of the page. */
  let at = $state.raw<{ x: number; y: number } | null>(null);
  let place = $state<HTMLElement>();

  /** The selected part of the one answer that has any. A selection over two of them is no passage. */
  function selected() {
    const selection = getSelection();
    if (!list || !selection?.rangeCount || selection.isCollapsed) return null;
    const range = selection.getRangeAt(0);
    if (!list.contains(range.startContainer) && !list.contains(range.endContainer)) return null;
    const found = [...list.querySelectorAll(".answer :is(.page, .exact)")].flatMap((place) => {
      const says = passages.get(place);
      if (!says || !range.intersectsNode(place)) return [];
      const inside = document.createRange();
      inside.selectNodeContents(place);
      if (place.contains(range.startContainer)) inside.setStart(range.startContainer, range.startOffset);
      if (place.contains(range.endContainer)) inside.setEnd(range.endContainer, range.endOffset);
      return inside.toString().trim() ? [{ inside, says }] : [];
    });
    return found.length === 1 ? found[0]! : null;
  }

  function look() {
    const box = list?.getBoundingClientRect();
    const end = box && [...(selected()?.inside.getClientRects() ?? [])].filter((one) => one.width && one.bottom > box.top && one.top < box.bottom).at(-1);
    at = box && end ? { x: Math.min(end.right, box.right - 100), y: Math.min(end.bottom + 4, box.bottom - 34) } : null;
  }

  function quote() {
    const now = selected();
    const passage = now?.says(now.inside);
    if (passage) give(passage);
  }

  /** In another place the same key can be of another command, while the text here is still selected. */
  function elsewhere(at: EventTarget | null) {
    return at instanceof Element && !at.contains(list!) && !list!.closest("section")?.contains(at);
  }
  function pressed(e: KeyboardEvent) {
    if (talkKeys.find(e) !== "talk.quote" || !selected() || elsewhere(e.target)) return;
    e.preventDefault();
    e.stopPropagation();
    if (!e.repeat) quote();
  }

  // Above everything: the window can have parts between which a fixed place is not one of the page.
  $effect(() => place?.showPopover());
  $effect(() => {
    if (!list) return;
    const scrolls = list;
    scrolls.addEventListener("scroll", look, { passive: true });
    return () => scrolls.removeEventListener("scroll", look);
  });
</script>

<svelte:window onkeydowncapture={pressed} onresize={look} />
<svelte:document onselectionchange={look} />

{#if at}
  <div class="quote" popover="manual" bind:this={place} style:left="{Math.max(4, at.x)}px" style:top="{Math.max(4, at.y)}px">
    <!-- With the mouse the selection stays: nothing else gets the keyboard before the press is done. -->
    <button
      data-control="quiet"
      data-do="quote"
      aria-keyshortcuts={talkKeys.aria("talk.quote")}
      title={W.quoteHint(talkKeys.told("talk.quote"))}
      onpointerdown={(e) => e.preventDefault()}
      onmousedown={(e) => e.preventDefault()}
      onclick={quote}>{W.quote}</button
    >
  </div>
{/if}

<style>
  .quote {
    position: fixed;
    inset: auto;
    margin: 0;
    padding: 0;
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
    border: 1px solid var(--float-line, var(--line, light-dark(#d9dde3, #343a43)));
    box-shadow: 0 2px 8px var(--shadow, rgb(0 0 0 / 0.25));
  }
</style>
