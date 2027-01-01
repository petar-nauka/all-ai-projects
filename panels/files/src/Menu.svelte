<!-- A small menu at a place of the window. A press elsewhere or Esc closes it. After Esc the
  browser gives the keyboard back to where it was; after a press it stays where the press was. -->
<script lang="ts">
  import { onMount } from "svelte";

  interface Given {
    /** With `why` the line is pale and says it. It still takes the keyboard, so that it is read. */
    items: { id: string; words: string; key?: string; off?: boolean; why?: string }[];
    x: number;
    y: number;
    label: string;
    pick: (id: string) => void;
    close: () => void;
  }
  let { items, x, y, label, pick, close }: Given = $props();
  let menu: HTMLElement;
  const all = () => [...menu.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];

  onMount(() => {
    menu.showPopover();
    place();
    all()[0]?.focus();
  });

  /** Whole in the window, also near its end. */
  function place() {
    menu.style.left = `${Math.max(4, Math.min(x, innerWidth - menu.offsetWidth - 4))}px`;
    menu.style.top = `${Math.max(4, Math.min(y, innerHeight - menu.offsetHeight - 4))}px`;
  }

  // A reason can come after the menu is open, and makes it higher.
  $effect(() => {
    void items;
    place();
  });

  function keys(e: KeyboardEvent) {
    const buttons = all();
    const at = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[e.key];
    if (e.key === "Tab") e.preventDefault();
    if (to === undefined) return;
    e.preventDefault();
    buttons.at(to % buttons.length)?.focus();
  }
</script>

<div
  bind:this={menu}
  popover="auto"
  role="menu"
  tabindex="-1"
  aria-label={label}
  onkeydown={keys}
  ontoggle={(e) => e.newState === "closed" && close()}
  oncontextmenu={(e) => e.preventDefault()}
>
  {#each items as { id, words, key, off, why } (id)}
    <button role="menuitem" data-menu={id} disabled={off} aria-disabled={why ? true : undefined} onclick={() => why || pick(id)}>
      <span>{words}{#if why}<small>{why}</small>{/if}</span>{#if key}<span class="key">{key}</span>{/if}
    </button>
  {/each}
</div>

<style>
  div {
    position: fixed;
    inset: auto;
    margin: 0;
    min-width: 170px;
    padding: 4px;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 8px;
    color: var(--text);
    background: var(--float, var(--card));
    box-shadow: 0 4px 16px var(--shadow, #0003);
  }
  button {
    display: flex;
    justify-content: space-between;
    gap: 24px;
    width: 100%;
    padding: 5px 10px;
    border: 0;
    border-radius: 5px;
    color: inherit;
    background: none;
    font-size: 14px;
    text-align: left;
    cursor: pointer;
  }
  button:is(:hover, :focus):not(:disabled) {
    outline: none;
    color: var(--on-chosen, inherit);
    background: var(--chosen);
  }
  button:disabled,
  button[aria-disabled] {
    color: var(--soft);
    cursor: default;
  }
  /* Pale under the keyboard and the mouse too: a line around it says where they are. */
  button[aria-disabled]:is(:hover, :focus):not(:disabled) {
    color: var(--soft);
    background: none;
    box-shadow: inset 0 0 0 1px var(--soft);
  }
  small {
    display: block;
    max-width: 260px;
    font-size: 12px;
  }
  .key {
    color: var(--soft);
  }
</style>
