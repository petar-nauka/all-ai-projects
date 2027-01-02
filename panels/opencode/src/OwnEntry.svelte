<!-- What only a conversation with OpenCode has in it: a step with a tool that is neither a command nor a
  change, a helper with what it did, what was stopped after a turn, and what was held back. -->
<script lang="ts">
  import Formatted from "desk-talk/Formatted.svelte";
  import { visible } from "desk-talk/visible";
  import { count } from "desk-words";
  import type { Own } from "./bridge";
  import { didOf, helperIs, isEnv, stepOf, W } from "./words";

  let { entry, link }: { entry: Own; link: (address: string) => void } = $props();
</script>

{#if entry.kind === "step" && entry.tool === "read" && entry.status === "failed" && isEnv(entry.about)}
  <p class="did" data-is="env-not-read">{W.envNotRead} <code>{visible(entry.about)}</code></p>
{:else if entry.kind === "step" && entry.shut}
  <p class="did" data-is="not-searched">{W.notSearched} <code>{visible(entry.about)}</code></p>
{:else if entry.kind === "step"}
  <p class={["did", { bad: entry.status === "failed" }]} data-is="step" data-status={entry.status}>
    {didOf(entry.tool)}{#if entry.status !== "completed"}{" "}({stepOf(entry.status)}){/if}{#if entry.about}{": "}<code>{visible(entry.about)}</code>{/if}
  </p>
{:else if entry.kind === "helper"}
  <div class="did" data-is="helper" data-state={entry.state}>
    <p>{W.own.helper(visible(entry.title))}: <b class={{ bad: entry.state === "failed" }}>{helperIs(entry.state)}</b>{#if entry.why}{" "}{visible(entry.why)}{/if}</p>
    {#if entry.steps.length}
      <details>
        <summary>{W.own.steps(count(entry.steps.length, W.own.step, W.own.steps_))}</summary>
        {#each entry.steps as step, n (n)}<p><code>{visible(step)}</code></p>{/each}
      </details>
    {/if}
    {#if entry.text}
      <details>
        <summary>{W.own.said}</summary>
        <Formatted text={entry.text} {link} />
      </details>
    {/if}
  </div>
{:else if entry.kind === "heldBack"}
  <p class="did bad" data-is="held-back" data-why={entry.why}>
    {W.own.held[entry.why]}{#if entry.place}{" "}<code>{visible(entry.place)}</code>{/if}
  </p>
{:else}
  <p class="did" data-is="stopped-rest">{W.own.stoppedRest}</p>
{/if}

<style>
  code {
    font: 13px "Cascadia Mono", Consolas, monospace;
    overflow-wrap: anywhere;
  }
</style>
