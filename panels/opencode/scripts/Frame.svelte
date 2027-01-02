<!-- In place of the frame that every conversation has, for `pages.mjs`: what this panel puts in it, and the line with the buttons
  that start, to which the frame hands `paid`. -->
<script>
  import Earlier from "desk-talk/Earlier.svelte";
  import EntryView from "desk-talk/EntryView.svelte";
  import RequestCard from "desk-talk/RequestCard.svelte";

  let { head, own, wants, last, notices, beside, untilEnd, below, talk, who, paid, deaf } = $props();
</script>

{@render head()}
{#if talk.top.rests || talk.top.earlier}<Earlier top={talk.top} {who} {paid} start={() => {}} />{/if}
{#each talk.entries as entry, at (at)}{#if entry.kind === "request"}<EntryView {entry} {who} over link={() => {}} {wants} />{:else}{@render own(entry, () => {})}{/if}{/each}
{@render last()}
{@render notices(() => {})}
{#each talk.waiting as one (one.number)}
  {#snippet more()}{@render beside(one)}{/snippet}
  <RequestCard request={one} {who} wanted={wants(one)} session={untilEnd(one)} decide={() => {}} {more} />
{/each}
{@render below()}
{#if deaf}<p>{deaf.line} {deaf.add}</p>{/if}
