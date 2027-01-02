<!-- The menu of a row, on the right button, on „⋯“ and on the key for a menu. It lies over the
  page, and a press outside it or Escape closes it and does nothing else. -->
<script lang="ts" module>
  /** `apart`: a line stands before it. */
  export type Item = { id: string; words: string; hint?: string; danger?: boolean; apart?: boolean };
</script>

<script lang="ts">
  type Props = { at: { x: number; y: number }; label: string; items: Item[]; /** Words under the last one, which do nothing. */ foot?: string; choose: (id: string) => void; close: () => void };
  let { at, label, items, foot = "", choose, close }: Props = $props();

  function show(menu: HTMLElement) {
    menu.showPopover();
    const { width, height } = menu.getBoundingClientRect();
    menu.style.left = `${Math.max(4, Math.min(at.x, innerWidth - width - 4))}px`;
    menu.style.top = `${Math.max(4, Math.min(at.y, innerHeight - height - 4))}px`;
    menu.querySelector("button")?.focus();
  }

  function keys(e: KeyboardEvent & { currentTarget: HTMLElement }) {
    const all = [...e.currentTarget.querySelectorAll("button")];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[e.key];
    if (e.key === "Tab") close();
    if (to === undefined && e.key !== "Tab") return;
    e.preventDefault();
    all.at((to ?? 0) % all.length)?.focus();
  }
</script>

<div
  {@attach show}
  popover="auto"
  role="menu"
  tabindex="-1"
  aria-label={label}
  onkeydown={keys}
  oncontextmenu={(e) => e.preventDefault()}
  ontoggle={(e) => e.newState === "closed" && close()}
>
  {#each items as item (item.id)}
    {#if item.apart}<hr />{/if}
    <button role="menuitem" tabindex="-1" class={{ danger: item.danger }} data-menu={item.id} onclick={() => choose(item.id)}>
      <span>{item.words}</span>{#if item.hint}<kbd>{item.hint}</kbd>{/if}
    </button>
  {/each}
  {#if foot}<p>{foot}</p>{/if}
</div>

<style>
  div {
    position: fixed;
    inset: auto;
    min-width: 200px;
    margin: 0;
    padding: 4px;
    border: 1px solid var(--float-line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 8px;
    background: var(--float, light-dark(#ffffff, #1f1f1f));
    box-shadow: 0 4px 16px var(--shadow, rgb(0 0 0 / 30%));
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    outline: none;
  }

  p {
    margin: 0;
    padding: 4px 10px;
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-size: 12px;
  }

  hr {
    margin: 4px 10px;
    border: 0;
    border-top: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
  }

  button {
    display: flex;
    justify-content: space-between;
    gap: 24px;
    width: 100%;
    min-height: 28px;
    padding: 4px 10px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: var(--hover, light-dark(#f2f2f2, #2a2d2e));
  }

  button:focus {
    background: var(--chosen, light-dark(#e4e6f1, #37373d));
    color: var(--on-chosen, light-dark(#3b3b3b, #cccccc));
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: -2px;
  }

  /* Its colour is read on the ground of the menu, so it gets a line and no ground. */
  .danger,
  .danger:is(:hover, :focus) {
    background: none;
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .danger:hover {
    outline: 1px solid;
    outline-offset: -1px;
  }

  kbd {
    color: inherit;
    font: inherit;
    opacity: 0.8;
  }
</style>
