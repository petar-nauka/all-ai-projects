<!-- Why Claude Code goes on with nothing until the person says who approves, and the two answers. Either
  one starts it again in the same conversation. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Paid } from "desk-talk/view";
  import type { Top, Who } from "./bridge";
  import { W } from "./words";

  let { is, top, paid, approves, children }: { is: string; top: Top; paid?: Paid; approves: (who: Who) => void; children: Snippet } = $props();
</script>

<div class="card" data-problem={is} role="alert">
  <p>{@render children()}</p>
  <div class="buttons">
    <button data-control="main" data-do="who-person" title={W.card.goOnPersonHint} disabled={paid?.busy} onclick={() => approves("person")}>{paid?.words ? W.card.goOnPersonPaid : W.card.goOnPerson}</button>
    {#if top.who === "claude" || top.askedWho === "claude"}
      <button data-control="quiet" data-do="who-claude" onclick={() => approves("claude")}>{W.card.goOnClaude}</button>
    {/if}
  </div>
</div>
