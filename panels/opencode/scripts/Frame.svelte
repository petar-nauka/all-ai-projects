<!-- In place of the frame that every conversation has, for `pages.mjs`: what this panel puts in it, and the line with the buttons
  that start, to which the frame hands `paid`. -->
<script>
  import Earlier from "desk-talk/Earlier.svelte";

  let { head, own, last, notices, beside, below, talk, who, paid, deaf } = $props();
</script>

{@render head()}
{#if talk.top.rests || talk.top.earlier}<Earlier top={talk.top} {who} {paid} start={() => {}} />{/if}
{#each talk.entries as entry, at (at)}{@render own(entry, () => {})}{/each}
{@render last()}
{@render notices(() => {})}
{#each talk.waiting as one (one.number)}{@render beside(one)}{/each}
{@render below()}
{#if deaf}<p>{deaf.line} {deaf.add}</p>{/if}
