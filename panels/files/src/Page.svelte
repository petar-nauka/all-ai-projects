<script lang="ts">
  import { untrack } from "svelte";
  import { explain, openPage } from "./bridge";
  import type { Doc, Docs } from "./docs.svelte";
  import { follow } from "./links";
  import { EMPTY, PageMaker, SANDBOX, type Drawn } from "./page";
  import { parentOf } from "./paths";
  import { W } from "./words";

  let { docs, doc }: { docs: Docs; doc: Doc } = $props();

  let frame: HTMLIFrameElement;
  /** The page of the frame is there. Goes up when it was loaded anew. */
  let loaded = $state(0);
  let says = $state("");
  let links: Drawn["links"] = new Map();
  let near: IntersectionObserver | null = null;
  let drawn: Doc | null = null;
  /** The file whose page stands in the frame. */
  let inFrame: Doc | null = null;
  let turn = 0;

  let maker: PageMaker;
  $effect(() => {
    void doc;
    const mine = (maker = new PageMaker(docs.root));
    return () => mine.forget();
  });

  $effect(() => {
    const now = doc;
    void [now.edits, now.stamp];
    if (!loaded) return;
    if (untrack(() => drawn) !== now) {
      says = "";
      return void draw(now);
    }
    const later = setTimeout(() => void draw(now), 150);
    return () => clearTimeout(later);
  });
  $effect(() => () => {
    turn++;
    near?.disconnect();
  });

  async function draw(now: Doc) {
    const mine = ++turn;
    drawn = now;
    const text = now.truncated ? "" : now.state.doc.toString();
    const next = await maker.draw(text, now.path);
    const inside = frame?.contentDocument;
    if (mine !== turn || !inside) return;
    if (now.truncated) says = W.page.long;
    const other = inFrame !== now;
    inFrame = now;
    const [x, y] = other ? [0, 0] : [frame.contentWindow!.scrollX, frame.contentWindow!.scrollY];
    links = next.links;
    inside.replaceChild(inside.adoptNode(next.page.documentElement), inside.documentElement);
    frame.contentWindow!.scrollTo({ left: x, top: y, behavior: "instant" });
    if (other) frame.contentWindow!.focus();
    near?.disconnect();
    const seen = (near = new IntersectionObserver(
      (all) => {
        for (const { target, isIntersecting } of all) {
          if (!isIntersecting) continue;
          seen.unobserve(target);
          void next.later.get(target)?.();
        }
      },
      { root: inside, rootMargin: "800px" },
    ));
    for (const one of next.later.keys()) seen.observe(one);
  }

  function ready() {
    const inside = frame.contentDocument;
    if (inside?.URL !== "about:srcdoc") {
      // Nothing in the page can bring the frame elsewhere. If something does, it comes back.
      frame.srcdoc = EMPTY;
      return;
    }
    inside.addEventListener("click", pressed);
    inside.addEventListener("auxclick", pressed);
    inside.addEventListener("submit", (e) => e.preventDefault());
    // The keys of the window work while the page has the focus.
    inside.addEventListener("keydown", (e) => {
      const again = new KeyboardEvent("keydown", { ...copied(e), bubbles: true, cancelable: true });
      window.dispatchEvent(again);
      if (again.defaultPrevented) e.preventDefault();
    });
    drawn = inFrame = null;
    loaded++;
  }
  const copied = ({ key, code, ctrlKey, shiftKey, altKey, metaKey, repeat }: KeyboardEvent) => ({ key, code, ctrlKey, shiftKey, altKey, metaKey, repeat });

  function pressed(e: MouseEvent) {
    const link = (e.target as Element).closest?.("a,area");
    if (!link) return;
    e.preventDefault();
    const address = links.get(link);
    if (address === undefined || e.button !== 0) return;
    says = "";
    if (address.startsWith("#")) {
      const inside = frame.contentDocument!;
      let name = address.slice(1);
      try {
        name = decodeURIComponent(name);
      } catch {
        // A percent sign that stands for itself.
      }
      if (!name) frame.contentWindow!.scrollTo(0, 0);
      else (inside.getElementById(name) ?? inside.getElementsByName(name)[0])?.scrollIntoView();
    } else {
      void follow(docs, address, parentOf(doc.path)).then((words) => (says = words));
    }
  }

  async function outside() {
    says = "";
    try {
      await openPage(docs.root, doc.path);
    } catch (e) {
      says = `${doc.name}: ${explain(e)}`;
    }
  }
</script>

<section aria-label={W.page.title(doc.name)}>
  <div class="line" data-line>
    <span>
      {W.page.noScripts}
      {#if doc.unsaved}{W.page.unsaved}{/if}
    </span>
    <span class="out"><button data-control="quiet" data-do="browser" title={W.page.browserTitle} onclick={outside}>{W.page.browser}</button>
    <span class="soft">{W.page.scriptsThere}</span></span>
  </div>
  {#if says}<p class="says" role="alert">{says}</p>{/if}
  <iframe bind:this={frame} sandbox={SANDBOX} srcdoc={EMPTY} title={W.page.title(doc.name)} referrerpolicy="no-referrer" onload={ready}></iframe>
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
    padding: 6px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
  }
  .out {
    display: inline-flex;
    align-items: center;
    gap: 12px;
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
  /* As in a browser: a page that says nothing of its colours is black on white. */
  iframe {
    flex: 1;
    min-height: 0;
    width: 100%;
    border: 0;
    background: #fff;
    color-scheme: light;
  }
</style>
