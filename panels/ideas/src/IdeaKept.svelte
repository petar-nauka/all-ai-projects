<!-- For four seconds after Enter: that the idea is kept, or for longer why the file did not take it. -->
<script lang="ts">
  import { type IdeasDesk, type Project } from "./ideas.svelte.ts";
  import { W, whyWords } from "./words.ts";

  type Props = { ideas: IdeasDesk; projects: Project[]; see: (project: number | null) => void };
  let { ideas, projects, see }: Props = $props();
  const name = $derived(projects.find((p) => p.id === ideas.told?.project)?.name);
</script>

<div class="told" role="status" data-ideas="told">
  {#if ideas.told}
    <p>
      {name ? W.savedFor(name) : W.saved}
      {#if ideas.told.why}
        {W.waits(1, whyWords(ideas.told.why))}
        <button data-control="quiet" data-do="see" onclick={() => (see(ideas.told?.project ?? null), ideas.hush())}>{W.see}</button>
      {/if}
    </p>
  {/if}
</div>

<style>
  /* Where the field was: he looks there, and it lies over no line that somebody types in. */
  .told {
    position: fixed;
    top: 70px;
    left: 50%;
    max-width: min(560px, calc(100vw - 40px));
    translate: -50% 0;
    pointer-events: none;
  }
  button {
    pointer-events: auto;
  }
  p {
    margin: 0;
    padding: 8px 14px;
    border: 1px solid var(--float-line);
    border-radius: var(--f-ideas-box, 10px);
    background: var(--float);
    color: var(--text);
    box-shadow: var(--f-ideas-shadow, 0 8px 28px var(--shadow));
  }
</style>
