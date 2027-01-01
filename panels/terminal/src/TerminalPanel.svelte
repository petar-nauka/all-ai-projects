<!--
  A terminal with one program. `program` is a name from the list on the Rust side. `place`
  names this terminal: a panel that leaves the page and comes back with the same name finds
  its program still running. Only `closeTerminal(place)` ends it. With `head={false}` the panel
  has no line of its own above the terminal: the window shows what stood there and has the same
  buttons, through `terminalAt(place, program)`.

  With `waits` the program does not start when the panel is first shown: the text from before
  the closing stands there until `start()`. `earlier` says what becomes of that text then, and
  with `keep={false}` nothing of this terminal is written.

  With `pictures` the program here is given pictures: one that is pasted is kept as a file, and
  its path is pasted; one that is dropped from Windows is pasted by its own path.

  `endsToo` is asked at each question before the end of the program: what the window adds to it.

  With `openAddress` an address of the web is marked under the mouse while Ctrl is held; a press asks
  first, and only the answer "open" calls it. With `openFile` the path of a file in the folder of
  the terminal is marked too, and a press calls it at once. The panel opens nothing itself.

  The buttons say what they are with `data-control`, and `theme/controls.css`, which the window
  loads, draws them. `sign` is what the window draws on the one that hides a message; without it
  that one keeps its cross.
-->
<script lang="ts">
  import { pieces } from "desk-words";
  import { untrack } from "svelte";
  import { terminalAt } from "./places";
  import Sign, { type Signs } from "./Sign.svelte";
  import { dayAndHour } from "./kept";
  import type { Keeping, Openers } from "./screen.svelte";
  import { ENDED_BY_DESK, INTERRUPTED } from "./starts";
  import { W } from "./words";

  type Given = { program: string; place: string; head?: boolean; waits?: boolean; pictures?: boolean; sign?: Signs; endsToo?: () => Promise<string> } & Partial<Keeping> & Openers;
  let { program, place, head = true, waits = false, keep = true, earlier = "away", pictures = false, sign, endsToo, openAddress, openFile }: Given = $props();
  const screen = $derived(terminalAt(place, program));
  $effect.pre(() => screen.keeps({ keep, earlier }));
  $effect.pre(() => screen.takes(pictures));
  $effect.pre(() => screen.warnsBy(endsToo));
  $effect.pre(() => screen.opens({ openAddress, openFile }));

  const lines = $derived(screen.pasting.trimEnd().split(/\r\n|\r|\n/).length);

  function ended(code: number | null) {
    if (code === ENDED_BY_DESK) return W.stage.endedHere;
    if (code === INTERRUPTED) return W.stage.interrupted;
    return W.stage.ended(codeOf(code));
  }

  /** Windows writes the codes of a crash as large numbers, known by their hexadecimal form. */
  const codeOf = (code: number | null) => (code !== null && code > 0xffff ? `0x${code.toString(16).toUpperCase()}` : `${code}`);

  const said = $derived(screen.waiting || screen.stage === "failed" ? W.stage.waits : screen.stage === "ended" ? ended(screen.code) : W.stage[screen.stage]);

  /** Where the terminal is in its place: the mark is drawn over it. */
  let frame = $state<HTMLElement>();
  const origin = $derived.by(() => {
    const drawn = screen.mark && frame?.querySelector(".xterm-screen");
    if (!drawn || !frame) return null;
    const [a, b] = [drawn.getBoundingClientRect(), frame.getBoundingClientRect()];
    return { left: a.x - b.x, top: a.y - b.y, high: b.height };
  });
  const hint = $derived.by(() => {
    const target = screen.mark?.target;
    if (!target) return "";
    if ("link" in target) return W.link.hint;
    const { path, line, column } = target.file;
    if (!line) return W.file.hint(path);
    return column ? W.file.hintSign(path, line, column) : W.file.hintLine(path, line);
  });

  function answer(yes: boolean) {
    screen.asked = null;
    if (yes) void screen.end();
    else screen.focus();
  }
</script>

<!-- Not on the section: the terminal itself asks for its colours from inside it. -->
<section data-stage={screen.stage}>
  {#if head}
    <header style:color-scheme={screen.scheme}>
      <span class="stage" role="status">{said}</span>
      {#if screen.left > 0}
        <span class="soft">{screen.left === 1 ? W.leftOne : W.left(screen.left)}</span>
      {/if}
      {#if screen.problem}
        <span class="problem" role="alert">{screen.problem}</span>
      {/if}
      <span class="room"></span>
      <span class="buttons">
        {#if screen.running}
          <button data-control="quiet" data-do="interrupt" title={W.interruptWhat} onclick={() => screen.interrupt()}>{W.interrupt}</button>
        {/if}
        {#if screen.canEnd}
          <button data-control="quiet" data-do="end" title={W.endWhat} onclick={() => screen.askToEnd()}>{W.end}</button>
        {/if}
        {#if screen.canStart}
          <button data-control="main" data-do="start" onclick={() => screen.start()}>{screen.waiting ? W.start : W.startAgain}</button>
        {/if}
      </span>
    </header>
  {/if}
  <div class="place" style:background={screen.ground} bind:this={frame}>
    {#if screen.earlier}
      <div class="earlier" role={"after" in screen.earlier && screen.earlier.after ? "alert" : "note"} style:color-scheme={screen.scheme}>
        <span class="sign" aria-hidden="true">{"problem" in screen.earlier ? "!" : "↺"}</span>
        {#if "problem" in screen.earlier}
          {screen.earlier.problem}
        {:else}
          {const { at, cut, after } = $derived(screen.earlier)}
          {const [day, hour] = $derived(dayAndHour(at))}
          {#if after}
            <b>{after.fate === "stopped" ? W.before.stopped : after.code === null ? W.before.failed : W.before.failedWith(codeOf(after.code))}</b>
            {W.before.startKept(day, hour)}
          {:else}
            <b>{W.before.closing}</b> {W.before.closingKept(day, hour)}
          {/if}
          <!-- What the program started can go on after its end; the head says so then. -->
          {#if !screen.left}{W.before.nothingRuns}{/if}
          {#if cut}{W.before.cut}{/if}
          {#if after?.words}
            {W.before.wrote}
            <pre data-is="said">{after.words}</pre>
          {/if}
        {/if}
      </div>
    {/if}
    <div class={["screen", { marked: screen.mark }]} {@attach (element) => screen.show(element, untrack(() => waits))}></div>
    {#if screen.mark && origin}
      {const { pieces, high } = $derived(screen.mark)}
      {const last = $derived(pieces.at(-1)!)}
      {const below = $derived(origin.top + last.top + 2 * high + 12 < origin.high)}
      {#each pieces as piece (piece.top)}
        <span class="mark" style:left="{origin.left + piece.left}px" style:top="{origin.top + piece.top}px" style:width="{piece.width}px" style:height="{high}px" style:color-scheme={screen.scheme}></span>
      {/each}
      <span class="hint" role="tooltip" style:color-scheme={screen.scheme} style:top={below ? `${origin.top + last.top + high + 4}px` : null} style:bottom={below ? null : `${origin.high - origin.top - pieces[0]!.top + 4}px`} style:left="min({origin.left + last.left}px, 40%)">{hint}</span>
    {/if}
    {#if screen.notice}
      {const refused = $derived(screen.notice.refused)}
      <p class={["notice", { refused, low: screen.notice.low }]} role={refused ? "alert" : "status"} style:color-scheme={screen.scheme}>
        <span class="sign" aria-hidden="true">{refused ? "!" : "✓"}</span>
        <span class="words">{screen.notice.text}</span>
        <button data-control="sign" data-do="hush" title={W.hide} aria-label={W.hideWhat} onclick={() => { screen.hush(); screen.focus(); }}><Sign name="close" {sign} words="×" /></button>
      </p>
    {/if}
    {#if screen.asked !== null && screen.canEnd}
      <div class="question" role="alertdialog" aria-label={W.ending} style:color-scheme={screen.scheme}>
        <p>
          {W.endsAtOnce}
          {#if screen.asked > 0}{screen.asked === 1 ? W.endsOne : W.endsMore(screen.asked)}{/if}
          {W.endsWindows}
          {#if screen.warning}<b data-what="warning">{screen.warning}</b>{/if}
        </p>
        <span class="buttons">
          <button data-control="main" data-tone="danger" data-do="yes" onclick={() => answer(true)}>{W.endAll}</button>
          <button data-control="quiet" data-do="no" onclick={() => answer(false)}>{W.cancel}</button>
        </span>
      </div>
    {:else if screen.pasting}
      <div class="question" role="alertdialog" aria-label={W.pasting} style:color-scheme={screen.scheme}>
        <p>{W.pastes(lines)}</p>
        <span class="buttons">
          <button data-control="main" data-do="yes" onclick={() => screen.paste(true)}>{W.paste}</button>
          <button data-control="quiet" data-do="no" onclick={() => screen.paste(false)}>{W.cancel}</button>
        </span>
      </div>
    {:else if screen.link}
      {const { page, marked } = $derived(screen.link)}
      {const asks = $derived(page.network ? pieces(2, W.link.openNetwork) : pieces(1, W.link.open))}
      <div
        class="question link"
        role="alertdialog"
        aria-label={W.link.card}
        tabindex="-1"
        style:color-scheme={screen.scheme}
        onkeydown={(e) => {
          if (e.key !== "Escape") return;
          e.preventDefault();
          screen.answerLink("no");
        }}
        {@attach (card) => card.querySelector("button")?.focus()}
      >
        <p>
          {#each asks as one}{#if one === 0}<b data-is="host">{page.host}</b>{:else if one === 1}<b data-is="network">{page.network}</b>{:else}{one}{/if}{/each}
          {marked ? W.link.fromBehind : W.link.from}
          {W.link.whole}
        </p>
        <pre data-is="address">{page.href}</pre>
        {#if page.written}
          <p>{W.link.written}</p>
          <pre data-is="written">{page.written}</pre>
        {/if}
        <span class="buttons">
          <button data-control="quiet" data-do="no" onclick={() => screen.answerLink("no")}>{W.link.no}</button>
          <button data-control="quiet" data-do="yes" onclick={() => screen.answerLink("yes")}>{W.link.yes}</button>
          <button data-control="quiet" data-do="copy" onclick={() => screen.answerLink("copy")}>{W.link.copy}</button>
        </span>
      </div>
    {/if}
  </div>
</section>

<style>
  /* The colours of the window, and the same ones here in case it has none. The names --f-terminal-…
     are what a look gives this panel (theme/looks/panels/terminal/README.md); behind each stands
     what is drawn without one. The letters and the rows: letters.ts. */
  section {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
    background: var(--card, light-dark(#ffffff, #20242a));
    color: var(--text, light-dark(#1b1f24, #e7eaee));
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    padding: 4px 8px;
    background: var(--card, light-dark(#ffffff, #20242a));
    color: var(--text, light-dark(#1b1f24, #e7eaee));
  }

  .stage::before {
    content: "";
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 6px;
    border-radius: 50%;
    background: var(--soft, light-dark(#59626e, #a3acb8));
  }

  [data-stage="alive"] .stage::before {
    background: var(--good, light-dark(#18703a, #6fd394));
  }

  [data-stage="unknown"] .stage::before,
  [data-stage="failed"] .stage::before {
    background: var(--bad, light-dark(#b3261e, #ff9a90));
  }

  .soft {
    color: var(--soft, light-dark(#59626e, #a3acb8));
  }

  .problem {
    color: var(--bad, light-dark(#b3261e, #ff9a90));
  }

  .room {
    flex: 1;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 4px var(--control-space);
  }

  .place {
    display: flex;
    flex-direction: column;
    position: relative;
    flex: 1;
    min-height: 0;
    margin: var(--f-terminal-set, 0);
    padding: var(--f-terminal-pad, 6px 0 6px 8px);
    border-radius: var(--f-terminal-corner, 0);
    box-shadow: var(--f-terminal-line, none);
    /* Until the look of the window gives the ground of the terminal: that of xterm.js. */
    background: #0c0c0c;
  }

  .screen {
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  /* The bar for scrolling, as xterm.js makes it: in the colour of the letters, 14 points wide. A look
     can leave its sides empty; it is taken with the mouse in all of its width. */
  .screen :global(.xterm .xterm-scrollable-element > .scrollbar > .slider) {
    box-sizing: border-box;
    padding: var(--f-terminal-bar-space, 0);
    border-radius: var(--f-terminal-bar-corner, 0);
    background-clip: content-box;
  }

  .earlier {
    margin: 0 8px 6px 0;
    padding: 4px 10px;
    border: 1px dashed var(--soft, light-dark(#59626e, #a3acb8));
    border-radius: var(--f-terminal-note-corner, 6px);
    corner-shape: var(--f-terminal-curve, round);
    background: var(--card, light-dark(#ffffff, #20242a));
    color: var(--text, light-dark(#1b1f24, #e7eaee));
  }

  /* The rows under it are what matters: a long message is scrolled. */
  .earlier pre {
    max-height: 8em;
    margin: 4px 0 2px;
    overflow: auto;
    font: 13px/1.4 "Cascadia Mono", Consolas, monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }

  /* Over the rows and not beside them: a terminal of another size is drawn again. */
  .notice {
    position: absolute;
    inset: 8px 8px auto;
    z-index: 20;
    display: flex;
    align-items: center;
    margin: 0;
    padding: 4px 6px 4px 10px;
    border: 1px solid var(--float-line, var(--line, light-dark(#d9dde3, #343a43)));
    border-radius: var(--f-terminal-float-corner, 8px);
    corner-shape: var(--f-terminal-curve, round);
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
    color: var(--text, light-dark(#1b1f24, #e7eaee));
    box-shadow: var(--f-terminal-float-shadow, 0 4px 16px var(--shadow, rgb(0 0 0 / 0.4)));
  }

  .notice.low {
    inset: auto 8px 8px;
  }

  .notice.refused {
    border-color: var(--bad, light-dark(#b3261e, #ff9a90));
  }

  .refused .sign {
    color: var(--bad, light-dark(#b3261e, #ff9a90));
  }

  .words {
    flex: 1;
  }

  .sign {
    margin-right: 4px;
    font-weight: 700;
  }

  .question {
    position: absolute;
    inset: auto 8px 8px;
    /* Above the layers of xterm.js. */
    z-index: 20;
    padding: 10px 12px;
    border: 1px solid var(--float-line, var(--line, light-dark(#d9dde3, #343a43)));
    border-radius: var(--f-terminal-float-corner, 8px);
    corner-shape: var(--f-terminal-curve, round);
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
    color: var(--text, light-dark(#1b1f24, #e7eaee));
    box-shadow: var(--f-terminal-float-shadow, 0 4px 16px var(--shadow, rgb(0 0 0 / 0.4)));
  }

  .question p {
    margin: 0 0 8px;
  }

  /* In a low panel the address can be scrolled; it is never shortened. */
  .link {
    display: flex;
    flex-direction: column;
    max-height: calc(100% - 16px);
    box-sizing: border-box;
    overflow: auto;
  }

  .link pre {
    margin: 0 0 8px;
    padding: 6px 8px;
    border: 1px solid var(--line, light-dark(#d9dde3, #343a43));
    border-radius: var(--f-terminal-small-corner, 6px);
    corner-shape: var(--f-terminal-curve, round);
    font: 13px/1.4 "Cascadia Mono", Consolas, monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .link b {
    overflow-wrap: anywhere;
  }

  .marked :global(.xterm.xterm) {
    cursor: pointer;
  }

  /* The line that xterm.js draws all the time under what a program marked, of whatever kind. */
  .screen :global(.xterm-underline-5:not(.xterm-overline)) {
    text-decoration: none;
  }

  .mark {
    position: absolute;
    z-index: 19;
    box-sizing: border-box;
    border-bottom: 2px solid var(--accent, light-dark(#0b62c4, #7fb6ff));
    pointer-events: none;
  }

  .hint {
    position: absolute;
    z-index: 19;
    max-width: 55%;
    padding: 2px 8px;
    border: 1px solid var(--float-line, var(--line, light-dark(#d9dde3, #343a43)));
    border-radius: var(--f-terminal-small-corner, 6px);
    corner-shape: var(--f-terminal-curve, round);
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
    color: var(--text, light-dark(#1b1f24, #e7eaee));
    overflow-wrap: anywhere;
    pointer-events: none;
  }
</style>
