<!-- Over a session that has asked for a helper in the last 24 hours: how many times and what it cost.
  It leads to the page of the helpers. -->
<script lang="ts">
  import { helped } from "./helperBridge";
  import { cost, H, number } from "./helperWords";
  import { told } from "./now.svelte";

  /** `session`: the name by which the window starts it. */
  let { session, open }: { session: string; open: () => void } = $props();

  let now = $state.raw<{ of: string; count: number; cost: number }>();
  told.begin();
  const works = $derived(told.now.helpers.running.some((run) => run.session === session));
  const ended = $derived(told.now.helpers.ended.filter((one) => one.session === session).at(-1)?.number);
  $effect(() => {
    void works;
    void ended;
    const of = session;
    let last = true;
    void helped(of).then((it) => last && (now = { of, ...it }), () => undefined);
    return () => (last = false);
  });
</script>

{#if now?.of === session && now.count}
  <button type="button" data-control="quiet" data-do="helpers" title={H.soFarTitle} onclick={open}>{H.soFar(number(now.count), cost(now.cost))}</button>
{/if}
