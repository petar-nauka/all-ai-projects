<!-- The trial window: a row of thirty tabs as the window has them, and a list that stands. Beside
  them what the window would be told. The part comes by the name of the package. -->
<script lang="ts">
  import { ordered, stepTo } from "desk-order";
  import Sign from "../../../../theme/signs/Sign.svelte";
  import { formsSwitch } from "../../../files/trial/forms";
  import Menu, { type Item } from "../../../projects/src/Menu.svelte";
  import { lookSwitch } from "../../../terminal/trial/src/look";
  import { FIRST, made, type Thing } from "./made.svelte";

  const stays = (id: string) => id === FIRST;
  const tabs = ordered({ item: "data-tab", stays, name: made.nameOf, move: (id, to) => made.move("tabs", id, to) });
  const steps = ordered({ item: "data-step", stands: true, name: made.nameOf, move: (id, to) => made.move("steps", id, to) });

  let menu = $state.raw<{ id: string; tab: boolean; x: number; y: number } | null>(null);
  const items = $derived.by((): Item[] => {
    if (!menu) return [];
    const { id, tab } = menu;
    const order = (tab ? made.tabs : made.steps).map((one) => one.id);
    const can = (by: -1 | 1) => stepTo(order, id, by, stays) !== null;
    return [
      { id: "choose", words: "Избери" },
      ...(can(-1) ? [{ id: "back", words: tab ? "Премести наляво" : "По-нагоре", hint: `Ctrl+Shift+${tab ? "←" : "↑"}` }] : []),
      ...(can(1) ? [{ id: "on", words: tab ? "Премести надясно" : "По-надолу", hint: `Ctrl+Shift+${tab ? "→" : "↓"}` }] : []),
    ];
  });
  function choose(what: string) {
    const { id, tab } = menu!;
    menu = null;
    if (what === "choose") made.choose(id);
    else void (tab ? tabs : steps).step(id, what === "back" ? -1 : 1);
  }

  const idAt = (e: Event) => {
    const found = (e.target as Element).closest<HTMLElement>("[data-tab],[data-step]");
    return found && { id: (found.dataset.tab ?? found.dataset.step)!, tab: "tab" in found.dataset };
  };
  function press(e: MouseEvent) {
    const at = idAt(e);
    if (at) made.choose(at.id);
  }
  function twice(e: MouseEvent) {
    const at = idAt(e);
    if (at) made.hear(`двойно натискане върху „${made.nameOf(at.id)}“`);
  }
  function right(e: MouseEvent) {
    e.preventDefault();
    const at = idAt(e);
    if (at) menu = { ...at, x: e.clientX, y: e.clientY };
  }
  /** The arrows alone go from item to item, as in the window. */
  function keys(e: KeyboardEvent & { currentTarget: HTMLElement }) {
    if (e.ctrlKey || e.shiftKey || e.altKey) return;
    const at = idAt(e);
    if (e.key === "Enter" && at) made.choose(at.id);
    const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[e.key];
    if (!by) return;
    e.preventDefault();
    const all = [...e.currentTarget.querySelectorAll<HTMLElement>("[data-tab],[data-step]")];
    all[all.indexOf((e.target as Element).closest<HTMLElement>("[data-tab],[data-step]")!) + by]?.focus();
  }
  // For the script.
  Object.assign(window, { made });
</script>

{#snippet mark(one: Thing)}
  {#if one.waits}<span class="mark" title="Сесии, които чакат">? {one.waits}</span>{/if}
{/snippet}

<nav {@attach (place) => (lookSwitch(place), formsSwitch(place))}>
  <button data-control="quiet" data-do="again" onclick={() => made.again()}>Подреди отначало</button>
</nav>
<main>
  <div class="tabs" role="tablist" aria-label="Табове" tabindex="-1" {@attach tabs.row} onclick={press} ondblclick={twice} oncontextmenu={right} onkeydown={keys}>
    {#each made.tabs as one (one.id)}
      <div class="tab" role="tab" tabindex={one.id === made.chosen ? 0 : -1} aria-selected={one.id === made.chosen} data-tab={one.id}>
        <span>{one.name}</span>{@render mark(one)}
        <button data-control="sign" data-do="close" tabindex="-1" aria-label="Затвори „{one.name}“" title="Затвори" onclick={(e) => (e.stopPropagation(), made.close(one.id))}><Sign name="close" /></button>
      </div>
    {/each}
  </div>
  <div class="under">
    <div class="steps" role="listbox" aria-label="Списък" tabindex="-1" {@attach steps.row} onclick={press} ondblclick={twice} oncontextmenu={right} onkeydown={keys}>
      {#each made.steps as one, n (one.id)}
        <div class="step" role="option" aria-selected="false" tabindex={n ? -1 : 0} data-step={one.id}><span>{one.name}</span>{@render mark(one)}</div>
      {/each}
    </div>
    <article>
      <h2>Какво щеше да чуе прозорецът</h2>
      <p data-is="told">{made.told.at(-1) ?? "Още нищо. Хвани таб или ред от списъка и го премести."}</p>
      <ol reversed>
        {#each made.told.slice(-12, -1).toReversed() as one, n (made.told.length - n)}<li>{one}</li>{/each}
      </ol>
      <p>„Общ преглед“ стои на мястото си. Всички имена тук са измислени.</p>
      <p>С клавиатурата: Ctrl+Shift и стрелка. Esc отказва, докато влачиш.</p>
      <label><input type="checkbox" data-do="refuses" bind:checked={made.refuses} /> Прозорецът отказва</label>
      <label><input type="checkbox" data-do="slow" bind:checked={made.slow} /> Прозорецът се бави</label>
    </article>
  </div>
</main>
{#if menu}
  {#key menu}<Menu at={menu} label="Още за „{made.nameOf(menu.id)}“" {items} {choose} close={() => (menu = null)} />{/key}
{/if}

<style>
  :global(#app),
  main {
    display: flex;
    flex-direction: column;
  }

  nav {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 14px;
    padding: 6px 10px;
    font-size: 13px;
  }

  nav :global(select) {
    padding: 1px 5px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 5px;
    background: var(--card, light-dark(#ffffff, #1f1f1f));
    color: inherit;
  }

  main {
    flex: 1;
    min-height: 0;
  }

  .tabs {
    display: flex;
    flex: none;
    gap: 2px;
    padding: 4px 8px 0;
    overflow-x: auto;
    scrollbar-width: none;
    border-bottom: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    background: var(--side, light-dark(#f8f8f8, #181818));
    outline: none;
  }

  .tab,
  .step {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    white-space: nowrap;
    cursor: pointer;
    user-select: none;
  }

  .tab {
    flex: none;
    height: 34px;
    padding: 0 4px 0 12px;
    border-radius: 6px 6px 0 0;
  }

  .tab[aria-selected="true"] {
    background: var(--chosen, light-dark(#e4e6f1, #37373d));
    color: var(--on-chosen, light-dark(#3b3b3b, #cccccc));
    font-weight: 600;
  }

  .tab:hover:not([aria-selected="true"]),
  .step:hover {
    background: var(--hover, light-dark(#f2f2f2, #2a2d2e));
  }

  .tab:focus-visible,
  .step:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: -2px;
  }

  .mark {
    padding: 0 5px;
    border: 1px solid currentcolor;
    border-radius: 8px;
    font-size: 12px;
    font-weight: 600;
    line-height: 16px;
  }

  .under {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  .steps {
    flex: none;
    width: 260px;
    height: 240px;
    margin: 12px;
    overflow-y: auto;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: 6px;
    outline: none;
  }

  .step {
    justify-content: space-between;
    min-height: 28px;
    padding: 0 10px;
  }

  article {
    flex: 1;
    min-width: 0;
    padding: 12px 18px;
    overflow: auto;
  }

  article label {
    display: block;
  }

  h2 {
    margin: 0 0 6px;
    font-size: 1.05em;
  }

  p {
    margin: 0 0 6px;
  }

  [data-is="told"] {
    padding: 6px 10px;
    border: 1px solid var(--line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 6px;
  }

  ol {
    margin: 0 0 12px;
    color: var(--soft, light-dark(#616161, #a6a6a6));
    font-size: 13px;
  }
</style>
