<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { Doc, Docs } from "./docs.svelte";
  import { follow } from "./links";
  import { render } from "./markdown";
  import { parentOf } from "./paths";
  import { Pictures } from "./pictures";
  import { W } from "./words";

  let { docs, doc }: { docs: Docs; doc: Doc } = $props();

  /** Letters. A longer text is not drawn: the window would stop while it is made. */
  const MOST = 1_000_000;
  let page: HTMLElement;
  let html = $state("");
  let says = $state("");
  let drawn: Doc | null = null;

  $effect(() => {
    const now = doc;
    void [now.edits, now.stamp];
    const draw = () => {
      const long = now.state.doc.length > MOST;
      html = long ? "" : render(now.state.doc.toString());
      if (long) says = W.preview.long;
      else if (drawn !== now) says = "";
      if (drawn !== now) page.scrollTop = 0;
      drawn = now;
    };
    if (untrack(() => drawn) !== now) return draw();
    const later = setTimeout(draw, 150);
    return () => clearTimeout(later);
  });

  let pictures: Pictures;
  $effect(() => {
    void doc;
    const mine = (pictures = new Pictures(docs.root));
    return () => mine.forget();
  });
  $effect(() => {
    void html;
    const [now, folder] = [pictures, untrack(() => parentOf(doc.path))];
    // The words are on the page only after this.
    void tick().then(() => now.place(page, folder));
  });

  function used(e: Event) {
    const link = (e.target as Element).closest<HTMLElement>("[data-link]");
    if (!link || (e instanceof KeyboardEvent && e.key !== "Enter")) return;
    e.preventDefault();
    says = "";
    void follow(docs, link.dataset.link ?? "", parentOf(doc.path)).then((words) => (says = words || says));
  }
</script>

<section aria-label={W.preview.title(doc.name)}>
  {#if says}<p class="says" role="alert">{says}</p>{/if}
  <!-- The keys and the clicks are those of the links inside. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div class="page" role="document" tabindex="0" bind:this={page} onclick={used} onkeydown={used}>
    <!-- Made by markdown.ts, where every tag of the text is text. -->
    {#key doc}{@html html}{/key}
  </div>
</section>

<style>
  section {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    border-left: 1px solid var(--line);
  }
  .says {
    margin: 0;
    padding: 6px 16px;
    overflow-wrap: anywhere;
    background: var(--chosen);
  }
  .page {
    flex: 1;
    min-height: 0;
    padding: 8px 22px 40px;
    overflow: auto;
    outline-offset: -2px;
    overflow-wrap: break-word;
    font-size: calc(1em + var(--files-letters-more, 0px));
    line-height: 1.6;
  }
  .page :global {
    h1,
    h2,
    h3,
    h4 {
      margin: 1.2em 0 0.4em;
      line-height: 1.25;
    }
    h1 {
      font-size: 1.7em;
    }
    h2 {
      font-size: 1.35em;
      padding-bottom: 4px;
      border-bottom: 1px solid var(--line);
    }
    h3 {
      font-size: 1.12em;
    }
    p,
    ul,
    ol,
    table,
    pre,
    blockquote {
      margin: 0 0 0.9em;
    }
    li > ul,
    li > ol {
      margin: 0;
    }
    [data-link] {
      color: var(--accent);
      text-decoration: underline;
      cursor: pointer;
    }
    .picture {
      padding: 1px 8px;
      border: 1px dashed var(--line);
      border-radius: 6px;
      color: var(--soft);
    }
    .picture:has(img) {
      padding: 0;
      border: 0;
    }
    img {
      max-width: 100%;
      vertical-align: middle;
    }
    code {
      padding: 1px 4px;
      border-radius: 4px;
      font: 0.9em "Cascadia Mono", Consolas, monospace;
      background: var(--page);
    }
    pre {
      padding: 10px 12px;
      overflow: auto;
      border: 1px solid var(--line);
      border-radius: 8px;
      background: var(--page);
    }
    pre code {
      padding: 0;
    }
    blockquote {
      margin-left: 0;
      padding-left: 14px;
      border-left: 3px solid var(--line);
      color: var(--soft);
    }
    table {
      display: block;
      overflow: auto;
      border-collapse: collapse;
    }
    th,
    td {
      padding: 4px 10px;
      border: 1px solid var(--line);
    }
    hr {
      border: 0;
      border-top: 1px solid var(--line);
    }
  }
</style>
