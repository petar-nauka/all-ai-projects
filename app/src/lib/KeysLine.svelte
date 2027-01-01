<!-- The keys worth knowing, in one line under the projects. A command without a key is not in it. -->
<script lang="ts">
  import { inForce } from "../../../panels/keys/src/force.svelte";
  import { pieces } from "../../../words/both.ts";
  import { F } from "./firstWords";
  import { P } from "./pageWords";

  /** To „Първи стъпки“, for who wants to see them again. */
  let { first }: { first?: () => void } = $props();

  const LINE = [
    ["tabs.next", "nextTab"],
    ["window.quick", "quick"],
    ["window.overview", "overview"],
    ["window.edge", "edge"],
    ["window.waiting", "waiting"],
    ["window.changes", "changes"],
    ["window.secrets", "secrets"],
    ["sessions.new", "newSession"],
    ["sessions.next", "next"],
    ["sessions.previous", "previous"],
    ["sessions.menu", "menu"],
    ["messages.menu", "messages"],
    ["window.idea", "idea"],
  ] as const;

  const told = $derived(LINE.map(([id, does]) => ({ key: inForce.keys.shown(id), words: P.keysLine[does] })).filter(({ key }) => key));
  /** „Ctrl+Shift+“, while the nine numbers have the same keys before them. */
  const numbers = $derived.by(() => {
    const all = Array.from({ length: 9 }, (_, i) => inForce.keys.shown(`sessions.${i + 1}`));
    const held = all[0]!.slice(0, -1);
    return all.every((key, i) => key === `${held}${i + 1}`) ? held : null;
  });
</script>

<footer>
  {#each told as { key, words } (words)}<kbd>{key}</kbd> {words}{" · "}{/each}
  {#if numbers !== null}{#each pieces(2, P.keysLine.byNumber) as piece, at (at)}{#if typeof piece === "number"}<kbd>{piece ? "9" : `${numbers}1`}</kbd>{:else}{piece}{/if}{/each}{" · "}{/if}
  {P.keysLine.dragging}
  {#if first}<button data-control="quiet" data-do="first-steps" onclick={first}>{F.title}</button>{/if}
</footer>

<style>
  footer {
    color: var(--soft);
    font-size: 13px;
  }
  kbd {
    font: inherit;
    font-weight: 600;
  }
</style>
