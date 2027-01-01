<script lang="ts">
  import { onMount } from "svelte";
  import type { FoundLine } from "./bridge";
  import type { ProjectFiles } from "./index";
  import { nameOf, parentOf } from "./paths";
  import { W } from "./words";

  let { files }: { files: ProjectFiles } = $props();

  const search = $derived(files.inside);
  let input: HTMLInputElement;
  let chosen = $state("");
  let soon: ReturnType<typeof setTimeout> | undefined;

  onMount(() => {
    input.select();
    return () => clearTimeout(soon);
  });

  function typed() {
    clearTimeout(soon);
    // One letter is on nearly every line. It is looked for only with Enter.
    if (search.text.trim().length !== 1) soon = setTimeout(() => search.start(), 300);
    else search.stop();
  }

  function start(e: SubmitEvent) {
    e.preventDefault();
    clearTimeout(soon);
    void search.start();
  }

  function open(path: string, { number, column, hit }: FoundLine) {
    chosen = `${path}:${number}`;
    void files.docs.open(path, { number, column, length: hit.length });
  }
</script>

<div class="inside" role="search" aria-label={W.inside.title}>
  <form onsubmit={start}>
    <input
      data-inside
      placeholder={W.inside.placeholder}
      aria-label={W.inside.field}
      autocomplete="off"
      spellcheck="false"
      bind:this={input}
      bind:value={search.text}
      oninput={typed}
      onkeydown={(e) => e.key === "Escape" && (search.open = false)}
    />
    {#if search.running}
      <button type="button" data-control="quiet" data-do="stop" onclick={() => search.stop()}>{W.inside.stop}</button>
    {/if}
    <button type="button" data-control="quiet" data-do="tree" onclick={() => (search.open = false)}>{W.inside.toTree}</button>
  </form>
  <p role="status">{search.says || W.inside.hint}</p>
  <div class="found">
    {#each search.found as file (file.path)}
      <h3 title={file.path}>{nameOf(file.path)} <small>{parentOf(file.path)}</small></h3>
      {#each file.lines as line (line.number)}
        <button
          class={["line", { chosen: chosen === `${file.path}:${line.number}` }]}
          data-hit={`${file.path}:${line.number}`}
          onclick={() => open(file.path, line)}
        >
          <span class="number">{line.number}</span><span class="words">{line.before}<mark>{line.hit}</mark>{line.after}</span>
        </button>
      {/each}
      {#if file.more}<p>{W.inside.moreLines}</p>{/if}
    {/each}
  </div>
</div>

<style>
  .inside {
    position: absolute;
    inset: 0;
    z-index: 1;
    display: flex;
    flex-direction: column;
    background: var(--side, var(--card));
  }
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    padding: 8px 10px 0;
    --control-ink: var(--soft);
    --control-edge: transparent;
  }
  input {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--field-line, var(--line));
    border-radius: 6px;
    font-size: 14px;
    color: var(--on-field, var(--text));
    background: var(--field, var(--page));
  }
  @container style(--field-hint) {
    input::placeholder {
      color: var(--field-hint);
    }
  }
  .line:hover {
    background: var(--hover, var(--chosen));
  }
  p {
    margin: 0;
    padding: 4px 10px 8px;
    font-size: 13px;
    color: var(--soft);
  }
  .found {
    flex: 1;
    min-height: 0;
    overflow: auto;
    border-top: 1px solid var(--side-line, var(--line));
  }
  h3 {
    margin: 0;
    padding: 8px 10px 2px;
    overflow: hidden;
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    font-weight: 400;
    color: var(--soft);
  }
  .line {
    display: flex;
    gap: 8px;
    width: 100%;
    padding: 2px 10px;
    border: 0;
    outline-offset: -2px;
    text-align: left;
    font-size: 13px;
    color: var(--on-side, var(--text));
    background: none;
    cursor: pointer;
  }
  .line.chosen {
    background: var(--chosen);
    color: var(--on-chosen, var(--text));
  }
  .number {
    flex: none;
    min-width: 28px;
    text-align: right;
    color: var(--soft);
  }
  .line.chosen:focus {
    color: var(--on-chosen-focus, var(--text));
    background: var(--chosen-focus, var(--chosen));
  }
  .line.chosen:focus .number {
    color: var(--on-chosen-focus, var(--soft));
  }
  .words {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  mark {
    color: inherit;
    background: var(--editor-found-other, color-mix(in srgb, #d9a400 38%, transparent));
  }
</style>
