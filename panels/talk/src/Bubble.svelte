<!-- What the person sent, and what became of it. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Person } from "./view";
  import { W } from "./words";

  type Given = { sent: Person["sent"]; who: string; children: Snippet; [data: `data-${string}`]: unknown };
  let { sent, who, children, ...data }: Given = $props();
</script>

<div class="person" data-speaks={W.you} data-heard={W.youSaid} {...data}>
  {@render children()}
  {#if sent.how === "sending"}<span class="soft">{W.sent.sending}</span>{/if}
  {#if sent.how === "refused"}<span class="bad">{W.sent.refused(who, sent.why)}</span>{/if}
  {#if sent.how === "unsure"}<span class="bad">{W.sent.unsure(who)}</span>{/if}
</div>

<style>
  .person {
    position: relative;
    align-self: var(--f-talk-yours-place, flex-end);
    max-width: var(--f-talk-yours-wide, 80%);
    padding: var(--f-talk-yours-pad, 6px 12px);
    border-left: var(--f-talk-yours-line, 0 none);
    border-bottom: var(--f-talk-row-line, 0 none);
    border-radius: var(--f-talk-yours-corner, 10px);
    corner-shape: var(--f-talk-curve, round);
    background: var(--f-talk-yours-ground, var(--chosen, light-dark(#dff2ea, #21392f)));
    color: var(--f-talk-yours-ink, var(--on-chosen, inherit));
    font: var(--f-talk-yours-letters, inherit);
  }

  /* Only heard, as before an answer. */
  .person::before {
    content: attr(data-heard);
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* The name at the left of a look that draws a record. It was heard already. */
  .person::after {
    content: attr(data-speaks) / "";
    display: var(--f-talk-name, none);
    position: absolute;
    inset: var(--f-talk-name-at, 0 auto auto 0);
    color: var(--soft, light-dark(#59626e, #a3acb8));
    font: var(--f-talk-name-letters, inherit);
    letter-spacing: var(--f-talk-name-space, normal);
    text-transform: var(--f-talk-name-case, none);
  }

  .person :global(.text) {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
