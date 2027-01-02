<!-- What the person allowed until the end of the session, over the conversation: how much it is, and one press to see it
  and to take it back. Nothing stands here when nothing was allowed so. -->
<script lang="ts">
  import { visible } from "desk-talk/visible";
  import type { Allowed } from "./bridge";
  import { W } from "./words";

  let { allowed, takeBack }: { allowed: Allowed[]; takeBack: (one: Allowed) => void } = $props();
</script>

{#if allowed.length}
  <details data-is="until-end">
    <summary>{W.untilEnd.count(allowed.length)}</summary>
    <ul>
      {#each allowed as one (JSON.stringify(one))}
        <li>
          {#if one.kind === "command"}<code>{visible(one.command)}</code> <span class="soft">{visible(one.folder)}</span>{:else}{W.untilEnd.searches}{/if}
          <button data-control="quiet" data-do="take-back" title={W.untilEnd.takeBackHint} onclick={() => takeBack(one)}>{W.untilEnd.takeBack}</button>
        </li>
      {/each}
    </ul>
  </details>
{/if}

<style>
  details {
    margin-top: 4px;
  }

  ul {
    margin: 4px 0 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    min-width: 0;
  }

  code,
  span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
