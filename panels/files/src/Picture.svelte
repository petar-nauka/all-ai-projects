<script lang="ts">
  import { untrack } from "svelte";
  import { explain, picture } from "./bridge";
  import type { Doc, Docs } from "./docs.svelte";
  import { drawing } from "./page";
  import { size } from "./paths";
  import { shown } from "./pictures";
  import { W } from "./words";

  /** A picture file, or an SVG whose text is open. */
  let { docs, doc }: { docs: Docs; doc: Doc } = $props();

  let now = $state.raw<{ url: string; wide: number; high: number; bytes: number } | null>(null);
  let says = $state("");
  /** In its own size, a point of the picture for a point of the page. */
  let real = $state(false);
  let place: HTMLElement;
  /** Without the scrollbars, which come and go: `clientWidth` does not tell when they do. */
  let room = $state.raw<DOMRectReadOnly>();
  const [width, height] = $derived([room?.width ?? 0, room?.height ?? 0]);
  const fits = $derived(!!now && now.wide <= width && now.high <= height);
  const scale = $derived(!now || real ? 1 : Math.min(1, width / now.wide, height / now.high));

  let of: Doc | null = null;
  let turn = 0;
  const drop = () => now && URL.revokeObjectURL(now.url);

  $effect(() => {
    void [doc.edits, doc.stamp];
    const of = doc;
    untrack(() => void show(of));
  });
  $effect(() => () => {
    turn++;
    drop();
  });

  async function show(next: Doc) {
    const mine = ++turn;
    if (of !== next) {
      of = next;
      drop();
      [now, says, real] = [null, "", false];
      place.scrollTo(0, 0);
    }
    try {
      const blob = next.picture ? drawing(await picture(docs.root, next.path), false) : drawing(next.state.doc.toString(), true);
      const { src: url, naturalWidth: wide, naturalHeight: high } = await shown(blob);
      if (mine !== turn) return URL.revokeObjectURL(url);
      drop();
      now = { url, wide, high, bytes: blob.size };
      says = "";
    } catch (e) {
      // What was there stays: a program that is still writing is often seen in the middle.
      if (mine === turn) says = typeof e === "string" ? e : explain(e);
    }
  }
</script>

<section aria-label={W.picture.title(doc.name)}>
  <div class="line">
    <span data-facts>
      <b>{doc.name}</b>{#if now}{" · "}{W.picture.points(now.wide, now.high)}{" · "}{size(now.bytes)}{/if}
    </span>
    {#if now && (!fits || real)}
      <button data-control="quiet" data-do="size" aria-pressed={real} onclick={() => (real = !real)}>{real ? W.picture.fit : W.picture.real}</button>
    {/if}
    {#if !doc.picture}<span class="soft">{W.picture.noScripts}</span>{/if}
  </div>
  {#if says}<p class="says" role="alert">{says}</p>{/if}
  <!-- It scrolls, so the keys must reach it. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div class={["place", { real }]} role="group" aria-label={W.picture.word} tabindex="0" bind:this={place} bind:contentRect={room}>
    {#if now}
      <!-- The button above does the same for the keys. -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
      <img
        class={{ more: !fits || real }}
        src={now.url}
        alt={doc.name}
        style:width={`${now.wide * scale}px`}
        style:height={`${now.high * scale}px`}
        onclick={() => (!fits || real) && (real = !real)}
      />
    {/if}
  </div>
</section>

<style>
  section {
    height: 100%;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 12px;
    min-height: 37px;
    padding: 4px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
  }
  .soft {
    color: var(--soft);
  }
  .says {
    margin: 0;
    padding: 6px 14px;
    overflow-wrap: anywhere;
    background: var(--chosen);
  }
  .place {
    flex: 1;
    min-height: 0;
    display: grid;
    place-content: safe center;
    overflow: hidden;
    outline-offset: -2px;
  }
  .place.real {
    overflow: auto;
  }
  /* Where the picture is see-through: greys on which both black and white are seen, in the light
   * and in the dark theme. */
  img {
    display: block;
    max-width: none;
    background: repeating-conic-gradient(#8a8a8a 0 25%, #777 0 50%) 0 0 / 16px 16px;
  }
  .more {
    cursor: zoom-in;
  }
  .real .more {
    cursor: zoom-out;
  }
</style>
