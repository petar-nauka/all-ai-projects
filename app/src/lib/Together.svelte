<!-- „Заедно“ in the row of a project: the three ways in which several sessions work on one thing, each with a sentence. -->
<script lang="ts">
  import { O } from "../../../panels/table/src/opinionWords";
  import Sign from "../../../theme/signs/Sign.svelte";
  import { W } from "./words";

  type Way = "tasks" | "table" | "opinions";
  interface Props {
    /** What of it stands beside the sessions now. */
    seen: "tasks" | "table" | undefined;
    choose: (way: Way) => void;
  }
  let { seen, choose }: Props = $props();

  let at = $state.raw<{ right: number; top: number } | null>(null);
  let opener: HTMLElement;
  /** The press began while it was open: that has closed it, and the click is not to open it again. */
  let wasOpen = false;

  const ways = $derived([
    { way: "tasks", words: W.project.beside.tasks, about: W.project.tasksAbout },
    { way: "table", words: W.project.beside.table, about: W.project.tableAbout },
    { way: "opinions", words: O.alone, about: W.project.opinionsAbout },
  ] as const);

  function open(e: MouseEvent) {
    if (wasOpen && e.detail) return;
    const { right, bottom } = opener.getBoundingClientRect();
    at = { right, top: bottom + 4 };
  }
  function show(menu: HTMLElement) {
    menu.showPopover();
    const { width, height } = menu.getBoundingClientRect();
    menu.style.left = `${Math.max(4, Math.min(at!.right - width, innerWidth - width - 4))}px`;
    menu.style.top = `${Math.max(4, Math.min(at!.top, innerHeight - height - 4))}px`;
    menu.querySelector("button")?.focus();
  }
  function keys(e: KeyboardEvent & { currentTarget: HTMLElement }) {
    const all = [...e.currentTarget.querySelectorAll("button")];
    const now = all.indexOf(document.activeElement as HTMLButtonElement);
    const to = { ArrowDown: now + 1, ArrowUp: now - 1, Home: 0, End: -1 }[e.key];
    if (e.key === "Tab") at = null;
    if (to === undefined) return;
    e.preventDefault();
    all.at(to % all.length)?.focus();
  }
  function take(way: Way) {
    at = null;
    opener.focus();
    choose(way);
  }
</script>

<button
  bind:this={opener}
  data-control="quiet"
  data-do="together"
  aria-haspopup="menu"
  aria-expanded={!!at}
  aria-pressed={!!seen}
  title={W.project.togetherHint}
  onpointerdown={() => (wasOpen = !!at)}
  onclick={open}><Sign name="together" />{W.project.together}<span aria-hidden="true">▾</span></button
>
{#if at}
  <div {@attach show} popover="auto" role="menu" tabindex="-1" aria-label={W.project.together} onkeydown={keys} ontoggle={(e) => e.newState === "closed" && (at = null)}>
    {#each ways as { way, words, about } (way)}
      <button role="menuitemcheckbox" aria-checked={seen === way} tabindex="-1" data-row data-do={way} onclick={() => take(way)}>
        <b>{words}</b>
        <small>{about}</small>
      </button>
    {/each}
  </div>
{/if}

<style>
  div {
    position: fixed;
    inset: auto;
    width: 340px;
    max-width: calc(100vw - 8px);
    margin: 0;
    padding: 4px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-float-corner);
    background: var(--float);
    box-shadow: var(--f-float-shadow);
    color: var(--text);
  }
  div > * {
    display: grid;
    gap: 2px;
    width: 100%;
    padding: 7px 10px;
    border: 0;
    border-radius: var(--f-small-corner);
    background: none;
    color: inherit;
    font-size: 14px;
    text-align: left;
    white-space: normal;
    cursor: pointer;
  }
  div > :hover {
    background: var(--hover);
  }
  div > :focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }
  div > [aria-checked="true"] {
    background: var(--chosen);
    color: var(--on-chosen);
  }
  b {
    font-weight: 600;
  }
  small {
    color: var(--soft);
    font-size: 13px;
    line-height: 17px;
  }
  [aria-checked="true"] small {
    color: inherit;
  }
</style>
