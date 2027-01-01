<!-- The commands of Claude Code, over the line for writing while it begins with `/`. The list is its
  own, from the start of the program. The keyboard stays in the line: its keys come here first,
  through `key`. -->
<script lang="ts">
  import { tick } from "svelte";
  import type { ClaudeTalk } from "./talk.svelte";
  import { commandsFor, terminalOnly, W, wholeName } from "./words";

  let { talk }: { talk: ClaudeTalk } = $props();
  const id = $props.id();
  let place: HTMLElement;

  const text = $derived(talk.draft.text);
  const all = $derived(talk.alive ? (talk.top?.commands ?? []) : []);
  /** The text for which the list was closed with Esc. */
  let closed = $state<string | null>(null);
  const found = $derived(all.length && closed !== text ? commandsFor(text, all) : null);
  /** By its name, so that new letters do not move it to another one. null: nothing was chosen yet. */
  let moved = $state<string | null>(null);
  const at = $derived(Math.max(0, found?.findIndex((one) => one.name === moved) ?? 0));
  // The next list begins at its first row, and not where the arrows were in this one.
  $effect(() => {
    if (!found) moved = null;
  });
  const chosen = $derived(found?.[at]);
  const barred = $derived(terminalOnly(text, all));

  const line = () => place.closest(".write")?.querySelector("textarea");

  function pick(name: string) {
    talk.draft.text = `/${name} `;
    void tick().then(() => {
      const end = talk.draft.text.length;
      line()?.focus();
      line()?.setSelectionRange(end, end);
    });
  }

  /** Whether the key was for the list. */
  export function key(e: KeyboardEvent): boolean {
    if (!found?.length || !chosen || e.target !== line() || e.isComposing || e.ctrlKey || e.altKey || e.metaKey) return false;
    if (e.key === "Escape") {
      closed = text;
      return true;
    }
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) {
      moved = found[(at + step + found.length) % found.length]!.name;
      void tick().then(() => place.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" }));
      return true;
    }
    if (e.shiftKey || (e.key !== "Enter" && e.key !== "Tab")) return false;
    // A name that is written whole is sent with Enter, as any other text.
    if (e.key === "Enter" && wholeName(text, found, moved)) return false;
    pick(chosen.name);
    return true;
  }
</script>

<div class="place" bind:this={place}>
  {#if found}
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div class="commands" data-is="commands-list" role="listbox" id="{id}-list" aria-label={W.commands.list} onmousedown={(e) => e.preventDefault()}>
      {#each found as one (one.name)}
        <button class="command" data-row role="option" tabindex="-1" data-command={one.name} aria-selected={one === chosen} onclick={() => pick(one.name)}>
          <b>/{one.name}</b> {#if one.hint}<span class="soft">{one.hint}</span>{/if}
          {#if one.terminal}<span class="warn">{W.commands.forTerminal}</span>{/if}
          <small>{one.description}</small>
        </button>
      {:else}
        <p class="soft">{W.commands.none}</p>
      {/each}
    </div>
  {/if}
  <!-- For whoever does not see the list. -->
  <p class="heard" role="status">{found?.length && chosen ? (chosen.terminal ? W.commands.heardTerminal : W.commands.heard)(found.length, chosen.name, chosen.description) : ""}</p>
  {#if barred && !found}<p class="warn" data-is="terminal-only" role="status">{W.commands.barred(barred)}</p>{/if}
</div>

<style>
  .place {
    display: contents;
  }

  .commands {
    position: absolute;
    z-index: 2;
    bottom: calc(100% - 4px);
    left: 12px;
    box-sizing: border-box;
    width: min(420px, calc(100% - 24px));
    max-height: var(--most);
    padding: 6px;
    overflow-y: auto;
    border: 1px solid var(--float-line, var(--l));
    border-radius: 8px;
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
    box-shadow: 0 4px 16px rgb(0 0 0 / 20%);
  }

  .command {
    display: block;
    width: 100%;
    padding: 5px 8px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }

  .command[aria-selected="true"] {
    border-color: var(--accent, light-dark(#0b6b55, #83dcbd));
    background: var(--hover, var(--page, light-dark(#f4f5f7, #17191d)));
  }

  .command small {
    display: block;
    color: var(--s);
    overflow-wrap: anywhere;
  }

  .heard {
    position: absolute;
    width: 1px;
    height: 1px;
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
  }

  .warn {
    margin: 0;
  }
</style>
