<!--
  A conversation with any program: what the person and the program said, what waits for the person,
  and the line for writing. The panel of a program gives it a `Talk` with its maker and, in the
  snippets, what only that program has. `program` is a name from the list on the Rust side, and
  `who` is the program as the person calls it: it stands in every sentence about it. `speaks` is the
  name that is heard before an answer, when it is another one.
  With `waits` nothing starts by itself: what was kept from before the closing is shown, and the
  program starts at „Продължи“ or „Пусни“. With `keep={false}` nothing of it is written on the disk
  and nothing from before is shown. Both count when the place is first shown.
  The forms of the buttons are those of `project-desk/theme/controls.css`, which the window
  loads. `sign` is what the window draws on three of them, by its name; without it they keep
  their words.
-->
<script lang="ts" generics="T extends Top, Own extends Kind">
  import { flushSync, tick, untrack, type Snippet } from "svelte";
  import Earlier from "./Earlier.svelte";
  import EntryView from "./EntryView.svelte";
  import LinkCard from "./LinkCard.svelte";
  import QuestionCard from "./QuestionCard.svelte";
  import RequestCard from "./RequestCard.svelte";
  import Quote from "./Quote.svelte";
  import type { Signs } from "./Sign.svelte";
  import { type Talk, type Waiting, waits } from "./talk.svelte";
  import { type Folds, type Work, worksOf } from "./turns";
  import { isCommon, type Kind, type Paid, type Request, starts, type Top, type Wanted } from "./view";
  import { W } from "./words";
  import WorkLine from "./WorkLine.svelte";
  import Write, { type Parts } from "./Write.svelte";

  type Then = (what: () => void) => void;
  type Given = {
    talk: Talk<T, Own>;
    who: string;
    speaks?: string;
    program: string;
    waits?: boolean;
    /** Only to be read: the window lets nothing start here now, and says itself why. */
    reads?: boolean;
    /** The window hears each start first; it may be paid. */
    paid?: Paid;
    keep?: boolean;
    sign?: Signs;
    /** The line above the conversation, and whether it is shown. */
    head?: Snippet;
    headed?: boolean;
    /** Something that lies over the conversation, which is then not reached by the keyboard. It gets
     * the height that is left for it. */
    cover?: Snippet<[number]>;
    covered?: boolean;
    /** Whether the panel asks before it ends the process. */
    asked?: boolean;
    /** What the window adds to that question, asked each time. */
    endsToo?: () => Promise<string>;
    /** An entry of a kind that only this program has. */
    own?: Snippet<[entry: Own, link: (address: string) => void]>;
    /** The words for a request of a kind that only this program has. */
    wants?: (request: Request) => Wanted | undefined;
    /** What „until the end of the session“ means for this request. Without words it is not offered. */
    untilEnd?: (request: Request) => string | undefined;
    /** The class of an entry that comes whole and is read from its beginning. */
    whole?: string;
    /** After the last entry. */
    last?: Snippet;
    /** One line over the conversation, which stays there while it is read. */
    over?: Snippet;
    /** What stops the conversation, above what waits for the person. After a press there, `then`
     * gives the keyboard back to the line. */
    notices?: Snippet<[Then]>;
    /** In the row of the buttons of what waits: what only this program has there. */
    beside?: Snippet<[one: Waiting, then: Then]>;
    onkeydown?: (e: KeyboardEvent) => void;
    /** With it the work of a turn that ended well is one line. It says what an entry is where the
     * common part cannot know it; `() => undefined` when there is nothing to say. */
    folds?: Folds<Own>;
    /** Whether a passage of an answer can be quoted in the line. */
    quotes?: boolean;
  } & Parts;
  let {
    talk, who, speaks, program, waits: rests = false, reads = false, paid, keep = true, sign, head, headed = !!head, cover, covered = false,
    asked = $bindable(false), endsToo, own, wants, untilEnd, whole, last, over, notices, beside, onkeydown,
    folds, quotes = false, ...parts
  }: Given = $props();
  $effect(() => talk.show(program, untrack(() => ({ waits: rests, keep }))));
  $effect(() => talk.remember());

  const top = $derived(talk.top);

  /** A file from another program is held over this panel. */
  let held = $state(false);
  $effect(() =>
    talk.watchDrops((drag) => {
      const at = drag.is === "gone" ? null : document.elementFromPoint(drag.at[0] / devicePixelRatio, drag.at[1] / devicePixelRatio);
      const here = !!at && panel.contains(at);
      held = here && drag.is === "over";
      if (!here || drag.is !== "dropped") return;
      talk.attach(drag.files.map(({ number, name }) => ({ name, file: async () => new File([await talk.takeDropped(number)], name) })));
      write?.focus();
    }),
  );
  let write = $state<{ focus: () => void; quote: (passage: string) => void }>();
  let list = $state<HTMLElement>();
  let height = $state(0);
  let measured = $state(0);
  const ends = $derived(asked && top?.server.stage === "alive");
  let warning = $state("");
  $effect(() => {
    if (!ends) return;
    let here = true;
    void untrack(() => endsToo?.())?.then((says) => here && (warning = says), () => {});
    return () => ((here = false), (warning = ""));
  });
  const shown = $derived(headed || !!talk.problem || ends);
  const above = $derived(shown ? measured : 0);
  /** The link of an answer that was pressed, until it is decided. */
  let link = $state<string | null>(null);
  const asks = (address: string) => void (link = address);

  const waiting = $derived(talk.waiting);
  /** What the person adds in the middle ends no answer that stands above it. */
  const newest = $derived(talk.entries.findLastIndex((e) => !isCommon(e) || e.kind !== "person" || !e.middle));

  /** What came from another computer stands last, and the program remembers all of it. */
  const wholeCame = $derived.by(() => {
    const last = talk.entries.at(-1);
    return !!last && isCommon(last) && last.kind === "brought" && !!last.whole;
  });

  /** The line of each turn that is folded, by its place, and what is hidden now. */
  const works = $derived(new Map((folds ? worksOf<Own>(talk.entries, !!top?.turn, folds) : []).map((work) => [work.at, work])));
  const hidden = $derived(new Set([...works.values()].flatMap((work) => (talk.opened.has(work.at) ? [] : [...work.hides]))));
  /** Opens or closes a line, which stays where it is on the screen. */
  let still = (line: Element, change: () => void) => void (line && change());
  function turnOver({ at }: Work, e: MouseEvent) {
    const opened = new Set(talk.opened);
    if (!opened.delete(at)) opened.add(at);
    still(e.currentTarget as Element, () => (talk.opened = opened));
  }

  /** A panel in which a request does not fit beside the conversation and the whole line for writing. */
  const LOW = 440;
  const tight = $derived(height > 0 && height < LOW && waiting.length > 0);

  /** After a decision the keyboard is again where one types, and on no other button. */
  export function then(what: () => void) {
    what();
    write?.focus();
  }

  export const focus = () => write?.focus();

  let panel: HTMLElement;
  /** Taken by the line for writing. */
  let writing = $state(0);
  /** In a small panel a request would be below its end. It is brought in sight, one that is longer
   * than the place from its beginning; the keyboard stays. */
  function show(card: HTMLElement) {
    void [tight, writing];
    const top = panel.querySelector("header")?.offsetHeight ?? 0;
    const long = tight && card.offsetHeight > panel.clientHeight - top - writing;
    card.scrollIntoView({ block: long ? "start" : "nearest" });
  }

  /** What the program gives back takes the place of the copy that is read. The first thing in sight that
   * is in both stays where it is on the screen. */
  function hold(list: HTMLElement, low: boolean) {
    if (low) return;
    const top = list.getBoundingClientRect().top;
    /** On the screen: what stands above the list can go too. */
    const from = (e: Element) => e.getBoundingClientRect().top;
    const words = (e: Element) => (e.querySelector(".page, .exact, .text") ?? e).textContent;
    const all = () => [...list.children].map((e) => ({ e, at: from(e), words: words(e) }));
    const was = all();
    return () => {
      const now = all();
      for (const [n, one] of was.entries()) {
        if (one.at + one.e.clientHeight <= top) continue;
        // The beginning can be missing in one of the two: equal words are counted from the end.
        const after = was.slice(n).filter((o) => o.words === one.words).length;
        const same = now.filter((o) => o.words === one.words).at(-after);
        if (same) return void (list.scrollTop += same.at - one.at);
      }
    };
  }

  /** Draws what is older, above what is in sight, and moves nothing of that. */
  let older = () => {};
  $effect(() => {
    if (!talk.first) return;
    const next = setTimeout(() => older());
    return () => clearTimeout(next);
  });

  /** The newest is in sight, unless the person has scrolled up to read. */
  function follow(list: HTMLElement) {
    let low = true;
    let at = 0;
    const near = () => list.scrollHeight - list.scrollTop - list.clientHeight < 40;
    let box = "";
    const measure = () => `${list.clientWidth} ${list.clientHeight}`;
    const look = () => {
      // Moved by a change of its size and not by the person: `down` comes for it.
      if (box !== measure()) return;
      low = near();
      at = list.scrollTop;
    };
    /** The person has moved up, and the page has not been told of it yet. */
    const up = () => {
      if (list.scrollTop < at - 1 && !near()) low = false;
    };
    const down = (records?: unknown[]) => {
      up();
      box = measure();
      if (low) list.scrollTop = list.scrollHeight;
      // Such as what a review found.
      const found = low && whole && records?.some((one) => one instanceof MutationRecord && one.target === list) && list.querySelector(`.${whole}:nth-last-child(1 of .${whole}, .person)`);
      if (found instanceof HTMLElement && found.dataset.read !== "") {
        found.dataset.read = "";
        list.scrollTop += Math.min(0, found.getBoundingClientRect().top - list.getBoundingClientRect().top - 8);
        low = near();
      }
      at = list.scrollTop;
    };
    talk.hold = () => hold(list, low);
    still = (line, change) => {
      const was = line.getBoundingClientRect().top;
      flushSync(change);
      list.scrollTop += line.getBoundingClientRect().top - was;
      low = near();
      at = list.scrollTop;
    };
    older = () => {
      up();
      const one = list.firstElementChild;
      const was = one?.getBoundingClientRect().top ?? 0;
      flushSync(() => talk.older());
      if (!low && one) list.scrollTop += one.getBoundingClientRect().top - was;
      at = list.scrollTop;
    };
    list.addEventListener("scroll", look);
    const changed = new MutationObserver((records) => down(records));
    changed.observe(list, { childList: true, subtree: true, characterData: true });
    const size = new ResizeObserver(() => down());
    size.observe(list);
    return () => {
      changed.disconnect();
      size.disconnect();
    };
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<section class="panel" data-stage={top?.server.stage ?? "none"} data-turn={top?.turn ?? "none"} data-ready={talk.ready} data-tight={tight} style:--writing="{writing}px" style:--head="{above}px" {onkeydown} bind:this={panel} bind:clientHeight={height}>
  {#if shown}
    <header bind:offsetHeight={measured}>
      <!-- Over all else, and what can change in it is under its buttons: nothing that comes or goes
        moves them while someone is about to press. -->
      {#if ends}
        <div class="card" role="alertdialog" aria-label={W.end.title}>
          <p>{W.end.about(who)}</p>
          <div class="buttons">
            <button data-control="main" data-tone="danger" data-do="end-yes" onclick={() => then(() => { asked = false; talk.end(); })}>{W.end.yes}</button>
            <button data-control="quiet" data-do="end-no" onclick={() => then(() => (asked = false))}>{W.end.no}</button>
          </div>
          {#if top?.turn || waiting.length || warning}
            <p class="now">
              {#if warning}<b data-what="warning">{warning}</b>{/if}
              {#if top?.turn}{W.end.turn}{/if}
              {#if waiting.length}{W.end.waiting(waiting.length)}{/if}
            </p>
          {/if}
        </div>
      {/if}
      {#if headed}{@render head?.()}{/if}
      {#if talk.problem}<p class="bad" role="alert">{talk.problem}</p>{/if}
    </header>
  {/if}
  {#if covered}{@render cover?.(Math.max(0, height - above))}{/if}

  <!-- Under a cover nothing is reached by the keyboard. -->
  <div class="covered" inert={covered}>

  {#if top && (top.rests || top.earlier || top.unread || (top.missing && !reads))}
    <Earlier {top} {who} whole={wholeCame} {reads} {paid} start={(fresh) => then(() => starts(paid, () => talk.start(fresh)))} />
  {/if}
  {#if top?.unkept}<p class="unkept warn" data-is="unkept" role="alert">{top.unkept}</p>{/if}

  {@render over?.()}
  <div class="list" bind:this={list} {@attach follow}>
    {#each talk.entries.slice(talk.first) as entry, n (talk.first + n)}
      {const at = $derived(talk.first + n)}
      {const work = $derived(works.get(at))}
      {#if work}<WorkLine {work} open={talk.opened.has(at)} turn={(e) => turnOver(work, e)} />{/if}
      {#if !waits(entry) && !hidden.has(at)}
        {#if isCommon(entry)}
          <EntryView {entry} {who} {speaks} over={(entry.kind === "answer" && entry.finished) || !top?.turn || at < newest} link={asks} {sign} {wants} />
        {:else}
          {@render own?.(entry, asks)}
        {/if}
      {/if}
    {/each}
    {@render last?.()}
  </div>
  {#if quotes && !covered}<Quote {list} give={(passage) => write?.quote(passage)} />{/if}

  <div class="dock">
    {#if link !== null}
      {#key link}
        <LinkCard {link} {who} open={(address) => then(() => { link = null; talk.openLink(address); })} close={() => then(() => (link = null))} />
      {/key}
    {/if}
    {@render notices?.(then)}
    {#each waiting as one (one.number)}
      {#snippet more()}{@render beside?.(one, then)}{/snippet}
      <!-- A change of files is read; everything else is a question, and has a ground of its own in some looks. -->
      <div class={["card", { asks: one.kind !== "request" || one.what !== "files" }]} {@attach show}>
        {#if one.kind === "request"}
          <RequestCard request={one} {who} wanted={wants?.(one)} session={untilEnd?.(one)} decide={(d) => then(() => talk.decide(one.number, d))} {more} />
        {:else if one.kind === "question"}
          <QuestionCard question={one} {who} kept={talk.draft.answers} reply={(a) => then(() => talk.reply(one.number, a))} {more} />
        {:else}
          <h3>{W.cannot.title(who)} <span class="waits">{W.waitsForYou}</span></h3>
          <p>{W.cannot.about} {#if top?.turn}{W.cannot.canStop}{/if}</p>
          <details><summary>{W.cannot.what} <code>{one.method}</code></summary><pre>{JSON.stringify(one.raw, null, 2)}</pre></details>
          {#if top?.turn || beside}
            <div class="buttons">
              {@render more()}
              {#if top?.turn}<button data-control="quiet" data-do="stop-here" disabled={top.turn === "stops"} onclick={() => then(talk.stop)}>{W.request.stop}</button>{/if}
            </div>
          {/if}
        {/if}
      </div>
    {/each}
  </div>

  <Write bind:this={write} {talk} {who} {reads} {...parts} {sign} {tight} {held} bind:space={writing} most={height * 0.4} />
  </div>
</section>

<style>
  /* The colours of the window, and the same ones here in case it has none. */
  .panel {
    --l: var(--line, light-dark(#d9dde3, #343a43));
    --s: var(--soft, light-dark(#59626e, #a3acb8));
    --b: var(--bad, light-dark(#b3261e, #ff9a90));
    --card-line: var(--f-talk-card-line, 2px solid var(--accent, light-dark(#0b6b55, #83dcbd)));
    --ask-line: var(--f-talk-ask-line, var(--card-line));
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    overflow-y: auto;
    scrollbar-color: var(--f-talk-scroll, inherit);
    /* What is brought in sight does not stop behind the head or the line. */
    scroll-padding: 40px 0 110px;
    background: var(--card, light-dark(#ffffff, #20242a));
    color: var(--text, light-dark(#1b1f24, #e7eaee));
  }

  /* In a panel lower than its parts these two stay in sight and the rest is scrolled. */
  header {
    position: sticky;
    z-index: 1;
    top: 0;
    flex-shrink: 0;
    padding: 6px 12px;
    background: inherit;
    border-bottom: 1px solid var(--l);
  }

  header {
    container: head / inline-size;
  }

  .panel header > .card {
    margin: 4px 0 8px;
  }

  .now {
    margin: 6px 0 0;
  }

  .covered {
    display: contents;
  }

  .list {
    display: flex;
    flex: 1 1000 60px;
    flex-direction: column;
    gap: var(--f-talk-gap, 8px);
    min-height: 24px;
    max-height: 100%;
    padding: var(--f-talk-space, 10px 12px);
    overflow-y: auto;
  }

  /* What the program did stands closer together than two who speak. */
  .list > :global(.did) {
    margin-top: var(--f-talk-did-above, 0px);
  }

  .list > :global(.did + .did) {
    margin-top: var(--f-talk-did-next, 0px);
  }

  .list > :global(:is(.did, .soft)) {
    margin-left: var(--f-talk-column, 0px);
  }

  /* In a record the line between two rows is that of the upper one, and what was done has none. */
  .list > :global(:is(.did, .work, .soft) + :is(.person, .answer, .findings)) {
    margin-top: var(--f-talk-did-above, 0px);
    border-top: var(--f-talk-row-line, 0 none);
  }

  .dock {
    flex-shrink: 1;
    max-height: max(60%, 180px);
    overflow-y: auto;
  }

  .dock:has(> :global(.card)) {
    min-height: 90px;
    /* On the last line of the conversation, where the look draws one there. */
    margin-top: var(--f-talk-card-lift, 0);
  }

  .dock > :global(.card:first-child:not([data-problem], [data-hold])) {
    border-top: var(--f-talk-card-over, var(--card-line));
  }

  .dock > :global(.card.asks:first-child) {
    border-top: var(--f-talk-card-over, var(--ask-line));
  }

  /* Whoever reads a long request still sees how to decide it. */
  .dock :global(.card .buttons) {
    position: sticky;
    z-index: 1;
    bottom: 0;
    margin-bottom: calc(-1 * var(--f-talk-card-low, 8px));
    padding: 6px 0 var(--f-talk-card-low, 8px);
    background: var(--f-talk-card-ground, var(--float, var(--card, light-dark(#ffffff, #20242a))));
  }

  .dock :global(.card.asks .buttons) {
    background: var(--f-talk-ask-ground, var(--f-talk-card-ground, var(--float, var(--card, light-dark(#ffffff, #20242a)))));
  }

  /* There is one scroll, that of the panel: the conversation, the request, and the line for
   * writing, which is one row and stays in sight. */
  .panel[data-tight="true"] {
    scroll-padding: 40px 0 var(--writing);

    header {
      padding-block: 4px;
    }

    .list {
      flex: none;
      max-height: none;
      overflow: visible;
    }

    .dock {
      flex: none;
      max-height: none;
      min-height: 0;
      overflow: visible;
    }

    .dock :global(.card) {
      padding: var(--f-talk-card-tight, 4px 10px);
    }

    .dock :global(.card .buttons) {
      bottom: var(--writing);
      margin: 0 0 -4px;
      padding: 4px 0;
    }

    .dock :global(.card .buttons .soft) {
      display: none;
    }

    .dock :global(.card .waits) {
      inset: var(--f-talk-waits-tight, var(--f-talk-waits-at, auto));
    }

    .dock :global(.card p),
    .dock :global(.card pre) {
      margin-block: 0 2px;
    }

    .dock :global(.card pre) {
      padding-block: 3px;
      max-height: none;
    }

    /* What was said in words already is after the buttons. */
    .dock :global([data-request][data-unclear="false"]) {
      display: flex;
      flex-direction: column;
    }

    .dock :global([data-unclear="false"] > .raw) {
      order: 1;
    }
  }

  .unkept {
    margin: 4px var(--f-talk-side, 12px) 0;
  }

  /* These are shared with the cards, the entries and what the panel of a program puts here. */
  .panel :global {
    .card {
      position: relative;
      margin: var(--f-talk-card-space, 0 12px 8px);
      padding: var(--f-talk-card-pad, 8px 12px);
      border: var(--card-line);
      border-bottom: var(--f-talk-card-under, var(--card-line));
      border-radius: var(--f-talk-card-corner, 8px);
      corner-shape: var(--f-talk-curve, round);
      background: var(--f-talk-card-ground, var(--float, none));
      box-shadow: var(--f-talk-card-shadow, none);
    }

    .card.asks {
      border: var(--ask-line);
      border-bottom: var(--f-talk-card-under, var(--ask-line));
      background: var(--f-talk-ask-ground, var(--f-talk-card-ground, var(--float, none)));
      box-shadow: var(--f-talk-ask-shadow, var(--f-talk-card-shadow, none));
    }

    .card[data-problem],
    .card[data-hold] {
      border: 2px solid var(--b);
    }

    :where(p) {
      margin: 0 0 4px;
    }

    h3 {
      margin: 0 0 4px;
      font-size: 1em;
    }

    /* A title of an answer is not one of a card. */
    .page > h3 {
      font-size: var(--f-talk-heading-3, 1em);
    }

    .page > h3:not(:first-child) {
      margin-top: var(--f-talk-heading-3-above, 0);
    }

    .page > h3:not(:last-child) {
      margin-bottom: var(--f-talk-heading-under, 4px);
    }

    .card h3 {
      display: var(--f-talk-card-title, block);
      flex-wrap: wrap;
      align-items: center;
      gap: 0 8px;
    }

    .card.asks h3 {
      padding-left: var(--f-talk-sign-room, 0);
    }

    /* It says nothing more than „чака теб“ beside it, so it is only seen. It stands before the first
     * words, and those of a second row are not under it. */
    .card.asks h3::before {
      content: "?" / "";
      display: var(--f-talk-sign, none);
      place-items: center;
      position: absolute;
      align-self: start;
      margin: var(--f-talk-sign-at, 0);
      width: 20px;
      height: 20px;
      border-radius: 50%;
      background: var(--f-talk-sign-ground, none);
      color: var(--f-talk-sign-ink, inherit);
      font-size: var(--f-talk-sign-size, 13px);
      line-height: 20px;
    }

    .soft {
      color: var(--s);
    }

    .warn,
    .bad {
      color: var(--b);
    }

    .did {
      padding-left: var(--f-talk-did-pad, 10px);
      border-left: var(--f-talk-did-line, 3px solid var(--l));
      color: var(--s);
    }

    .did.bad {
      color: var(--b);
    }

    .waits {
      position: var(--f-talk-waits-place, static);
      inset: var(--f-talk-waits-at, auto);
      order: var(--f-talk-waits-order, 0);
      flex-basis: var(--f-talk-waits-wide, auto);
      padding: var(--f-talk-waits-pad, 0 8px);
      border-radius: var(--f-talk-waits-corner, 9px);
      background: var(--f-talk-waits-ground, var(--button, var(--accent, light-dark(#0b6b55, #83dcbd))));
      color: var(--f-talk-waits-ink, var(--on-button, var(--on-accent, light-dark(#ffffff, #10151c))));
      font: var(--f-talk-waits-letters, inherit);
      font-weight: normal;
      white-space: var(--f-talk-waits-break, inherit);
      letter-spacing: var(--f-talk-waits-space, normal);
      text-transform: var(--f-talk-waits-case, none);
    }

    .card pre {
      max-height: 200px;
      margin: 4px 0;
      padding: 6px 8px;
      overflow: auto;
      border-radius: var(--f-talk-small-corner, 6px);
      background: var(--f-talk-card-code, var(--editor, var(--page, light-dark(#f4f5f7, #17191d))));
      /* In one of the looks this ground is almost that of the card. */
      box-shadow: var(--f-talk-card-code-shadow, inset 0 0 0 1px var(--float-line, transparent));
      font: 13px/1.45 "Cascadia Mono", Consolas, monospace;
      white-space: pre-wrap;
      overflow-wrap: anywhere;
    }

    :where(code) {
      font: 13px "Cascadia Mono", Consolas, monospace;
      overflow-wrap: anywhere;
    }

    summary {
      cursor: pointer;
    }

    .buttons {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: var(--control-space, 4px);
      margin-top: 6px;
    }

    /* On a card with a ground of its own a look may give the quiet buttons one too. */
    .card .buttons {
      --control-ground: var(--f-talk-card-button, none);
    }

    .buttons .soft {
      margin-left: 6px;
    }

    /* The button that answers can have the colour of what waits. How a button looks is said by
     * controls.css: here the names that it reads get another value for this one place. */
    .card.asks .buttons {
      --button: var(--f-talk-ask-button, inherit);
      --button-hover: var(--f-talk-ask-button-over, inherit);
      --button-line: var(--f-talk-ask-button, inherit);
      --on-button: var(--f-talk-ask-button-ink, inherit);
    }
  }
</style>
