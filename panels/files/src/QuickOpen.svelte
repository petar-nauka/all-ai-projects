<script lang="ts">
  import { onMount } from "svelte";
  import { explain, type Hit, search } from "./bridge";
  import type { ProjectFiles } from "./index";
  import { nameOf, parentOf } from "./paths";
  import { W } from "./words";

  let { files, close }: { files: ProjectFiles; close: () => void } = $props();

  const MOST = 200;
  let dialog: HTMLDialogElement;
  let words = $state("");
  let hits = $state.raw<Hit[]>([]);
  let at = $state(0);
  let word = $state(W.quick.type);
  let running: ReturnType<typeof search> | null = null;

  onMount(() => {
    dialog.showModal();
    return () => running?.cancel();
  });

  async function look() {
    running?.cancel();
    running = null;
    at = 0;
    if (!words.trim()) {
      hits = [];
      word = W.quick.type;
      return;
    }
    word = W.quick.searching;
    let found: Hit[] = [];
    let full = false;
    const mine = search(files.root, words, (part) => {
      if (running !== mine || full) return;
      found = found.concat(part.filter((h) => h.kind === "file"));
      full = found.length >= MOST;
      hits = found.slice(0, MOST);
      if (full) {
        mine.cancel();
        word = W.quick.first(MOST);
      }
    });
    running = mine;
    try {
      const { unreadable, whole } = await mine.ended;
      if (running !== mine || full) return;
      hits = found;
      const said = found.length ? W.quick.found(found.length) : whole && W.quick.none;
      word = [said, !whole && W.notWhole, unreadable && W.quick.unreadable(unreadable)].filter(Boolean).join(" ");
    } catch (e) {
      if (running === mine) word = explain(e);
    }
  }

  function open(hit: Hit | undefined) {
    if (!hit) return;
    void files.docs.open(hit.path);
    close();
  }

  function keys(e: KeyboardEvent) {
    if (e.key === "Enter") open(hits[at]);
    else if (e.key === "ArrowDown") at = Math.min(hits.length - 1, at + 1);
    else if (e.key === "ArrowUp") at = Math.max(0, at - 1);
    else return;
    e.preventDefault();
    document.getElementById(`desk-hit-${at}`)?.scrollIntoView({ block: "nearest" });
  }
</script>

<dialog bind:this={dialog} onclose={close} aria-label={W.quick.title}>
  <input
    placeholder={W.quick.title}
    aria-label={W.quick.field}
    role="combobox"
    aria-expanded="true"
    aria-controls="desk-hits"
    aria-activedescendant={hits.length ? `desk-hit-${at}` : undefined}
    autocomplete="off"
    spellcheck="false"
    bind:value={words}
    oninput={look}
    onkeydown={keys}
  />
  <ul id="desk-hits" role="listbox" aria-label={W.quick.list}>
    {#each hits as hit, i (hit.path)}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <li id={`desk-hit-${i}`} role="option" aria-selected={i === at} onclick={() => open(hit)}>
        <span>{nameOf(hit.path)}</span> <small>{parentOf(hit.path)}</small>
      </li>
    {/each}
  </ul>
  <p role="status">{word}</p>
</dialog>

<style>
  dialog {
    width: min(640px, 90vw);
    margin: 10vh auto auto;
    padding: 10px;
    border: 1px solid var(--float-line, var(--line));
    border-radius: 10px;
    color: var(--text);
    background: var(--float, var(--card));
    box-shadow: 0 12px 40px var(--shadow, #0005);
  }
  dialog::backdrop {
    background: var(--shadow, #0003);
  }
  input {
    width: 100%;
    padding: 8px 10px;
    border: 1px solid var(--field-line, var(--line));
    border-radius: 6px;
    color: var(--on-field, var(--text));
    background: var(--field, var(--page));
  }
  @container style(--field-hint) {
    input::placeholder {
      color: var(--field-hint);
    }
  }
  ul {
    max-height: 50vh;
    margin: 8px 0 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }
  li {
    padding: 5px 10px;
    border-radius: 6px;
    cursor: pointer;
  }
  li:hover {
    background: var(--hover, var(--chosen));
  }
  li[aria-selected="true"] {
    color: var(--on-chosen-focus, inherit);
    background: var(--chosen-focus, var(--chosen));
  }
  small,
  p {
    color: var(--soft);
  }
  li[aria-selected="true"] small {
    color: var(--on-chosen-focus, var(--soft));
  }
  p {
    margin: 8px 10px 0;
    font-size: 13px;
  }
</style>
