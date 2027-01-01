<!-- Over a session: the message that waits for the end of its turn, or why it did not go; and what became of
  one that was given a moment ago. -->
<script lang="ts">
  import Sign from "../../../../theme/signs/Sign.svelte";
  import type { Session } from "../desk";
  import { messages } from "./messages.svelte";
  import { M } from "./words";

  let { session }: { session: Session } = $props();

  const held = $derived(messages.held.get(session.id));
  const said = $derived(messages.said.get(session.id));
  const why = $derived(held?.why ? M.said[held.why] : M.waiting);
</script>

{#if held}
  <div class="message" data-what="message-waits" data-why={held.why}>
    <p role="status" title="{why} {held.text}">{why} <span>{held.text}</span></p>
    {#if held.why}<button data-control="quiet" data-do="message-now" disabled={held.goes} onclick={() => messages.pressed(messages.now(session))}>{M.now}</button>{/if}
    <button data-control="quiet" data-do="message-drop" disabled={held.goes} onclick={() => messages.pressed(messages.drop(session.id))}>{M.drop}</button>
  </div>
{/if}
{#if said}
  <div class="message" data-what="message-said">
    <p role="status">{said}</p>
    <button data-control="sign" data-do="message-read" aria-label={M.close} title={M.close} onclick={() => messages.pressed(messages.hush(session.id))}><Sign name="close" /></button>
  </div>
{/if}

<style>
  .message {
    display: flex;
    flex: none;
    align-items: center;
    gap: var(--control-space);
    padding: 4px 14px;
    border-bottom: 1px solid var(--line);
    font-size: 13px;
  }
  p {
    flex: 1;
    min-width: 0;
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  [data-what="message-said"] p {
    white-space: normal;
  }
  span {
    color: var(--soft);
  }
</style>
