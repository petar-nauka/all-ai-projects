<script lang="ts">
  import { type OpenFile, TerminalPanel } from "desk-terminal-panel";
  import { onMount, type Snippet, untrack } from "svelte";
  import { pieces } from "../../../words/both.ts";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { openAddress, type Project } from "./desk";
  import ProcessButtons from "./ProcessButtons.svelte";
  import { room } from "./room.svelte";
  import { type Plain, plainStanding, terminalOf } from "./terminals";
  import { W } from "./words";

  let { project, one, fold }: { project: Project; one: Plain; fold: Snippet } = $props();

  const terminal = $derived((void room.round(one.place), terminalOf(one)));
  let problem = $state("");

  async function start() {
    problem = await room.startPlain(one);
  }

  /** Kept by WebView2 in the data folder. */
  const READ = "plain-terminal-note-read";
  let noted = $state(localStorage.getItem(READ) === "yes");

  // Before anything else asks: what is asked of the first tab is not asked of the next one.
  const keyboard = untrack(() => room.takeKeyboard(one.place));
  /** Never from the session beside this one. */
  const mayTake = () => keyboard !== false && room.tabOf(project) === one.place;
  onMount(() => {
    if (!mayTake() || one.rests) return;
    // Asked for from a file: a new terminal can take the keyboard only when it is drawn, and by then
    // it would find it in a place to write in, and leave it there.
    if (keyboard) (document.activeElement as HTMLElement | null)?.blur();
    terminal.focus();
  });

  // The project now knows what was started in it last.
  const stage = $derived(one.rests ? null : terminal.stage);
  $effect(() => {
    if (stage && stage !== "starting") untrack(() => room.refresh(project.id));
  });

  /** Only after a press on its tab, so that Enter starts it. */
  const first = (button: HTMLElement) => {
    if (keyboard) button.focus();
  };

  const openFile = (file: OpenFile) => room.openFile(project.id, file);

  function read() {
    localStorage.setItem(READ, "yes");
    noted = true;
    terminal.focus();
  }
</script>

<article aria-label={one.name}>
  <div class="line">
    <span class="about" title={W.plain.about(plainStanding(one))}>{W.plain.about(plainStanding(one))}</span>
    {#if one.rests}
      <button data-control="main" data-do="start" title={W.plain.startHint} onclick={start} {@attach first}>{W.plain.start}</button>
    {:else}
      <ProcessButtons {terminal} works />
    {/if}
    {@render fold()}
  </div>
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  {#if !noted}
    <div class="note" data-what="plain">
      {#each pieces(2, W.plain.real) as piece, i (i)}{#if typeof piece === "number"}<code>{["claude", "codex"][piece]}</code>{:else}{piece}{/if}{/each}
      <button data-control="quiet" data-do="noted" onclick={read}>{W.plain.noted}</button>
    </div>
  {/if}
  {#key room.round(one.place)}
    <div class="terminal">
      <TerminalPanel program={one.place} place={one.place} head={false} waits={one.rests} earlier="above" {openAddress} {openFile}>
        {#snippet sign(name, size)}<Sign {name} {size} />{/snippet}
      </TerminalPanel>
    </div>
  {/key}
</article>

<style>
  article {
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .note {
    margin: 8px 14px;
    padding: 8px 12px;
    border-radius: var(--f-note-corner);
    background: var(--page);
    font-size: 14px;
  }
  .bad {
    margin: 0;
    padding: 6px 14px;
    color: var(--bad);
  }
  .terminal {
    flex: 1;
    min-height: 140px;
  }
</style>
