<!-- What only a conversation with Codex has in it: a review that was asked for, what it found, and
  what Codex decided on a request of its own. -->
<script lang="ts">
  import Bubble from "desk-talk/Bubble.svelte";
  import { visible } from "desk-talk/visible";
  import type { Own } from "./bridge";
  import FindingsView from "./FindingsView.svelte";
  import type { OpenFile } from "./open";
  import { decidedOf, reviewedOf, W } from "./words";

  let { entry, link, openFile }: { entry: Own; link: (address: string) => void; openFile?: OpenFile } = $props();
</script>

{#if entry.kind === "review"}
  <Bubble sent={entry.sent} who="Codex" data-is="review">
    <p class="text">{W.reviewed.asked(visible(reviewedOf(entry.of)))}</p>
  </Bubble>
{:else if entry.kind === "findings"}
  <FindingsView {entry} {link} {openFile} />
{:else if entry.decided}
  {const said = $derived(decidedOf(entry.decided))}
  <!-- What it did not allow was not done: that is what the person looks for. -->
  <p class={["did", { bad: !said.allowed }]} data-is="decided" data-how={entry.decided.how}>
    {said.head} <code>{visible(entry.decided.about)}</code>
    {#if entry.decided.why}<br /><span class="soft">{W.decided.why(visible(entry.decided.why))}</span>{/if}
  </p>
{:else}
  <p class="did bad">{W.reviewedItself}</p>
{/if}
