<!--
  A conversation with OpenCode and a paid model. `program` is a name from the list on the Rust side.
  `place` names this conversation: a panel that leaves the page and comes back with the same name finds it
  as it was, with the requests that wait. Only `closeConversation(place)` ends it.
  With `head={false}` the panel has no line of its own above the conversation: the window shows what stood
  there and has the same buttons, through `conversationAt(place)`.
  Nothing ever starts by itself: each start is a press, and its button says that it is paid. With `paid`
  the window gives its own words for these buttons and hears of the press first. With `keep={false}`
  nothing of the conversation is written on the disk and nothing from before is shown.
  The forms of the buttons are those of `project-desk/theme/controls.css`, which the window loads. `sign`
  is what the window draws on some of them, by its name; without it they keep their words.
  With `reads` nothing can start: the window says why. `stopped` is why nothing may be sent now to a
  program that works; what it has begun goes on. `first` is what the window says before the first message.
  `warnsOf` is what the window says of a file that the line names with `@`, before it is sent.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Signs } from "desk-talk/Sign.svelte";
  import { type Paid, starts } from "desk-talk/view";
  import { visible } from "desk-talk/visible";
  import { conversationAt } from "./above.svelte";
  import Beside from "./Beside.svelte";
  import CostLine from "./CostLine.svelte";
  import Head from "./Head.svelte";
  import UntilEnd from "./UntilEnd.svelte";
  import OwnEntry from "./OwnEntry.svelte";
  import { OpenCodeTalk } from "./talk.svelte";
  import { folds, restOf, untilEndOf, W, wantedOf } from "./words";
  // The last: what the frame says for its cards and their words wins over a rule of the same weight
  // in the components above.
  import Panel from "desk-talk/Panel.svelte";

  type Given = { program: string; place: string; head?: boolean; reads?: boolean; paid?: Paid; stopped?: string; toOwn?: () => void; keep?: boolean; sign?: Signs; first?: Snippet; warnsOf?: (path: string) => string | null };
  let { program, place, head: line = true, reads = false, paid: given, stopped, toOwn, keep = true, sign, first, warnsOf }: Given = $props();
  const talk = $derived(new OpenCodeTalk(place));
  const above = $derived(conversationAt(place));
  $effect.pre(() => above.shows(talk));
  $effect.pre(() => void (talk.stopped = !!stopped));

  const top = $derived(talk.top);
  const WHO = "OpenCode";
  /** Each start is paid, so its button says it also when the window has no words of its own for it. */
  const paid = $derived<Required<Paid>>({ busy: false, first: () => Promise.resolve(true), ...given, words: given?.words ?? W.paid });
  const deaf = $derived.by(() => {
    if (stopped) return { line: stopped, add: stopped };
    if (top?.turn && !top.wakes) return { line: W.deaf, add: W.deaf, never: true };
  });
  /** What the service refused, when there is something to do about it. */
  const refused = $derived.by(() => {
    if (!top || top.turn || top.last !== "failed") return "";
    const { service, model } = top.paid;
    if (top.why === "authentication_failed") return W.card.noKey(service);
    if (top.why === "billing_error") return W.card.noCredit(service);
    if (top.why === "rate_limit") return W.card.limit(service);
    return top.why === "model_not_found" ? (service === "OpenRouter" ? W.card.nobody(model) : W.card.noModel(model, service)) : "";
  });
</script>

<div class="opencode">
<Panel {talk} who={WHO} {program} waits {reads} {paid} {keep} {sign} headed={line || above.details || !!top?.allowed.length} bind:asked={above.asked} {folds} wants={wantedOf} untilEnd={(one) => untilEndOf(top?.about[one.number]?.session)} quotes {deaf} service={top?.paid.service} {warnsOf}>
  {#snippet head()}
    {#if top}<Head {top} {above} {line} {paid} /><UntilEnd allowed={top.allowed} takeBack={talk.takeBack} />{/if}
  {/snippet}
  {#snippet own(entry, link)}<OwnEntry {entry} {link} />{/snippet}
  {#snippet last()}
    {#if top?.wakes}
      <p class="soft" data-is="wakes" role="status">{W.works.wakes}</p>
    {:else if top?.thinks && top.turn}
      <p class="soft" data-is="thinks">{W.works.thinks}</p>
    {:else if top?.sleeps && !top.turn}
      <p class="soft" data-is="sleeps">{W.works.sleeps}</p>
    {:else if top?.server.stage === "alive" && !talk.written}
      <div class="soft" data-is="first">{@render first?.()}<p>{W.head.key}</p></div>
    {/if}
  {/snippet}
  {#snippet notices(then)}
    {const problem = $derived(top?.problem)}
    {#if problem?.kind === "version"}
      <div class="card" data-problem="version" role="alert"><p>{W.card.version(visible(problem.found ?? W.card.noVersion), problem.checked)}</p>
        {#if toOwn}<div class="buttons"><button data-control="main" data-do="to-own" onclick={toOwn}>{W.card.toOwn(problem.checked)}</button></div>{/if}
      </div>
    {:else if problem?.kind === "strayed"}
      <div class="card" data-problem="strayed" role="alert"><p>{W.card.strayed}</p></div>
    {:else if problem?.kind === "managed"}
      <div class="card" data-problem="managed" role="alert"><p>{W.card.managed(problem.place)}</p></div>
    {:else if problem?.kind === "key"}
      <div class="card" data-problem="key" role="alert"><p>{W.card.key(top!.paid.service)}</p></div>
    {:else if problem?.kind === "return"}
      <div class="card" data-problem="return" role="alert">
        <p>{W.card.gone}</p>
        {#if problem.why}<p class="soft">{W.card.itsWords(visible(problem.why))}</p>{/if}
        <div class="buttons">
          <button data-control="main" data-do="fresh" title={W.card.freshHint} disabled={paid.busy} onclick={() => then(() => starts(paid, () => talk.start(true)))}>{paid.words.fresh}</button>
        </div>
      </div>
    {:else if problem}
      <div class="card" data-problem="other" role="alert"><p>{visible(problem.why)}</p></div>
    {:else if top?.server.stage === "ended" && !top.server.asked}
      <div class="card" data-problem="ended" role="alert">
        <p>{talk.written ? W.card.ended : W.card.endedFresh}</p>
        {#if top.server.lastWords}<p class="soft">{W.card.lastWords(visible(top.server.lastWords))}</p>{/if}
      </div>
    {:else if refused}
      <div class="card" data-problem="refused" role="alert"><p>{refused}</p></div>
    {/if}
    <!-- What goes on after the answer is seen, and one press ends it. -->
    {#if top && talk.rest}
      <div class="card" data-is="rest" role="status">
        <p>{W.works.goesOn(restOf(top.works))}</p>
        <div class="buttons">
          <button data-control="main" data-tone="danger" data-do="stop-rest" title={W.works.stopHint} onclick={() => then(talk.stop)}>{W.works.stop}</button>
        </div>
      </div>
    {/if}
  {/snippet}
  {#snippet beside(one)}{#if top}<Beside {one} {top} />{/if}{/snippet}
  {#snippet below()}{#if top}<CostLine {top} />{/if}{/snippet}
</Panel>
</div>

<style>
  .opencode {
    display: contents;
  }

  /* „продължава без това“ is not so for OpenCode. The right words are in Beside.svelte. */
  .opencode :global([data-request] > .buttons > span.soft) {
    display: none;
  }

  .opencode :global(.list p) {
    margin: 0;
  }
</style>
