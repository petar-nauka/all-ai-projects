<!-- The two ways out for a file that is not shown here as what it is: a table, a document, a PDF. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { explain, howOpens, openFile, showInFolder } from "./bridge";
  import { notDone, whyNot, type Known } from "./outside";
  import { W } from "./words";

  let { root, path }: { root: number; path: string } = $props();

  let known = $state<Known>(null);
  let problem = $state<string | null>(null);
  const why = $derived(whyNot(known));

  $effect(() => {
    const [of, file] = [root, path];
    let here = true;
    untrack(() => (known = problem = null));
    void howOpens(of, file).then((what) => here && (known = what));
    return () => (here = false);
  });

  async function go(way: typeof openFile) {
    const file = path;
    problem = null;
    try {
      await way(root, file);
    } catch (e) {
      if (file === path) problem = notDone(file, explain(e));
    }
  }
</script>

<button data-control="quiet" data-do="outside" disabled={!!why} title={why} onclick={() => go(openFile)}>{W.outside.open}</button>
<button data-control="quiet" data-do="show" onclick={() => go(showInFolder)}>{W.outside.show}</button>
{#if why}<span data-why>{why}</span>{/if}
{#if problem}<span class="bad" data-outside role="alert">{problem}</span>{/if}

<style>
  .bad {
    color: var(--bad);
  }
</style>
