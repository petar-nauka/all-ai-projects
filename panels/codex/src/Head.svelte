<!-- One line above the conversation: the state, the account and the model. All the rest is
  behind „Подробности“; what asks for attention is never there. Without `line` only what is
  behind it is drawn: the window has the line. -->
<script lang="ts">
  import { around } from "desk-words";
  import type { Above } from "./above.svelte";
  import type { Limit, Top, Who } from "./bridge";
  import { talkKeys } from "./keys";
  import { fillOf } from "desk-talk/words";
  import { creditsOf, limitOf, readAt, W } from "./words";

  let { top, above, waiting, line, askAgain }: { top: Top; above: Above; waiting: number; line: boolean; askAgain: () => void } = $props();


  /** „Работи“ only when Codex has said that the turn began. */
  const turn = $derived.by(() => {
    if (!top.turn) return W.turn.none;
    if (top.turn === "stops") return W.turn.stops;
    if (waiting) return W.turn.waits;
    return top.turn === "works" ? W.turn.works : W.turn.sent;
  });

  function who(one: Who): [string, string | null][] {
    if (one.kind === "nobody") return [[W.account.label, W.account.nobody]];
    if (one.kind === "apiKey") return [[W.account.label, W.account.apiKey]];
    if (one.kind === "other") return [[W.account.label, one.name]];
    return [[W.account.email, one.email], [W.account.plan, one.plan], [W.account.workspace, one.workspace]];
  }

  const about = $derived(top.version ? W.version(top.version) : top.rests ? W.versionRests : W.versionSilent);
  /** Whose limit it is: not said while there is only one, without a name. */
  function usedOf(one: Limit) {
    const much = [limitOf(one), one.credits ? W.limits.credits(creditsOf(one.credits)) : "", readAt([one])].filter(Boolean).join(" · ");
    const name = one.name || ((top.limits?.all.length ?? 0) > 1 ? one.id : "");
    return name ? W.limits.usedOf(name, much) : W.limits.used(much);
  }

  const protection = $derived(around(W.protection));
  const strange = $derived(Object.values(top.unknown).reduce((a, b) => a + b, 0));
</script>

{#if line}
  <div class="line">
    <b class="state" data-is="state" data-mark={above.state?.mark} role="status">{above.state?.words}</b>
    <!-- The model goes whole when there is no room for both. -->
    <span class="names">
      {#if above.account}
        <span class={["name", { bad: above.account.warns }]} data-is="account" title={above.account.words}>{above.account.words}</span>
      {/if}
      {#if above.model}<span class="name soft" data-is="model" title={W.lastModel}>{above.model}</span>{/if}
    </span>
    <button data-control="quiet" data-do="past" aria-label={W.past} aria-haspopup="dialog" aria-expanded={above.pastOpen} title={W.pastWhat(talkKeys.told("codex.earlier"))} onclick={() => (above.pastOpen = !above.pastOpen)}><span>{W.pastShort}<span class="more">{W.pastRest}</span></span></button>
    <button data-control="quiet" data-do="details" aria-expanded={above.details} onclick={() => (above.details = !above.details)}>{W.details}</button>
    {#if above.canEnd}
      <button data-control="quiet" data-do="end" title={W.endWhat} onclick={() => above.askToEnd()}>{W.end}</button>
    {/if}
    {#if above.canStart}
      <button data-control="main" data-do="start" onclick={() => above.start()}>{W.startAgain}</button>
    {/if}
  </div>
{/if}

<div class="details" hidden={!above.details}>
  <p>
    <span data-is="process">{W.process.label} <b>{above.process}</b></span>
    {#if top.server.stage === "alive"}
      <span data-is="conversation">{W.conversation.label} <b>{W.conversation[top.state ?? "none"]}</b></span>
      <span data-is="turn">{W.turn.label} <b>{turn}</b></span>
    {/if}
  </p>
  {#if top.account}
    <p data-is="account-whole">
      {#each who(top.account) as [name, value] (name)}
        <span>{name}: {#if value}<b>{value}</b>{:else}<i>{W.account.notGiven}</i>{/if}</span>{" "}
      {/each}
    </p>
  {/if}
  <p>{top.conversation?.model ? W.withModel(about, top.conversation.model) : about}</p>
  {#if top.fill}<p data-is="fill">{W.fill(fillOf(top.fill))}</p>{/if}
  {#if top.limits}
    <div data-is="limits-whole">
      {#if top.limits.none}
        <p>{W.limits.noneWhole}</p>
      {/if}
      {#each top.limits.all as one (one.id)}
        {#if limitOf(one) || one.credits}
          <p>{usedOf(one)}</p>
        {/if}
      {/each}
      {#if top.limits.why}<p>{W.limits.notRead(top.limits.why)}</p>{/if}
      <p class="soft">{W.limits.whence}</p>
    </div>
  {/if}
  {#if top.conversation}
    <p>{W.folder} <code>{top.conversation.folder}</code></p>
    <p>{W.whenAsks} <code>{JSON.stringify(top.conversation.approvals)}</code></p>
    <p>{protection.before}<code>{JSON.stringify(top.conversation.sandbox)}</code>{protection.after}</p>
    <p>{W.number} <code>{top.conversation.id}</code></p>
  {/if}
  {#if top.usesProject !== undefined}
    <p data-is="uses-project">
      {top.usesProject ? W.trust.used : W.trust.notUsed}
      <button data-control="quiet" data-do="trust-again" disabled={!!top.turn || !!top.askedApproves} title={W.trust.againWhat} onclick={askAgain}>{W.trust.change}</button>
    </p>
  {/if}
  <p data-is="unknown">{W.strange} <b>{strange}</b></p>
  {#each Object.entries(top.unknown) as [name, times] (name)}<p class="soft"><code>{name}</code> × {times}</p>{/each}
</div>

<style>
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px var(--control-space, 4px);
    min-width: 0;
  }

  .state {
    flex-shrink: 0;
    margin-right: 4px;
  }

  .state::before {
    content: "";
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 6px;
    border-radius: 50%;
    background: var(--s);
  }

  .state[data-mark="good"]::before {
    background: var(--good, var(--accent, light-dark(#0b6b55, #83dcbd)));
  }

  .state[data-mark="wait"]::before {
    background: var(--wait, var(--b));
  }

  .state[data-mark="bad"]::before {
    background: var(--b);
  }

  /* One line of them is seen: what does not fit beside the account falls below it, out of sight. */
  .names {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: 0 10px;
    min-width: 40px;
    height: 1lh;
    overflow: hidden;
  }

  .name {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* What asks for attention is read whole. */
  .names:has(.bad) {
    height: auto;
  }

  .bad {
    color: var(--b);
    white-space: normal;
  }

  /* So that the head stays one line. The name of the button is whole for a screen reader. */
  @container head (max-width: 560px) {
    .more {
      display: none;
    }
  }

  .details {
    max-height: 40vh;
    overflow-y: auto;
    font-size: 0.93em;
  }

  .line + .details {
    margin-top: 6px;
  }

  .details span {
    margin-right: 14px;
  }
</style>
