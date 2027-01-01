<!-- What stands here is from before the closing, from before a terminal took it, or from the list of the earlier ones, or nothing was
  started yet: the line that says it, and the buttons that start the program. Nothing starts without one of them. Without its program
  the conversation is here to be read: „Продължи“ looks for the program again, and a new one, which would take its place, is not
  offered. -->
<script lang="ts">
  import { pieces } from "desk-words";
  import type { Paid, Top } from "./view";
  import { closedSince, W, whenOf } from "./words";

  /** `reads`: the window lets nothing start here now, and says itself why. `paid`: what the window hears
   * first, and what the buttons say where a start is paid. `whole`: the record of the program came from
   * the other computer too. */
  let { top, who, whole = false, reads = false, paid, start }: { top: Top; who: string; whole?: boolean; reads?: boolean; paid?: Paid; start: (fresh: boolean) => void } = $props();
  const from = $derived(top.earlier);
</script>

{#snippet sign(which: string)}<span class="sign" aria-hidden="true">{which}</span>{/snippet}

<div class="before" data-is="earlier" data-rests={top.rests ?? "no"} role="note">
  {#if top.missing && !reads}
    <p class="warn" data-is="missing" role="status">{@render sign("!")} {W.earlier.missing(who)}</p>
  {/if}
  {#if top.unread}<p class="warn" data-is="unread" role="alert">{@render sign("!")} {top.unread}</p>{/if}
  {#if from?.listed}
    <p data-is="from">
      {@render sign("↺")} <b>{W.earlier.listed}</b> {W.earlier.listedAt(whenOf(from.at))}
      {#if top.rests}{W.earlier.restsListed}{/if}
    </p>
  {:else if from}
    <p data-is="from">
      {@render sign("↺")}
      <b>{from.brought ? W.earlier.brought : closedSince(from.at) ? W.earlier.closed : W.earlier.before}</b> {W.earlier.keptAt(whenOf(from.at))}
      {#if top.rests}{W.earlier.rests}{/if}
      {#if from.brought && top.rests}{top.rests === "returns" ? (whole ? W.earlier.whole(who) : W.earlier.ownPart(who)) : W.earlier.startsNew}{/if}
      {#if from.cut}<span data-is="cut">{W.earlier.cut}</span>{/if}
    </p>
    {#if from.other}
      <p class="warn" data-is="other-account">
        {@render sign("!")} {#each pieces(2, (was, now) => W.earlier.otherAccount(who, was!, now!)) as one}{#if typeof one === "number"}<b>{[from.other.was, from.other.now][one]}</b>{:else}{one}{/if}{/each}
      </p>
    {/if}
  {:else if top.missing}
    <!-- That line says it all. -->
  {:else if top.rests === "returns"}
    <p>{W.earlier.notKept(who)}</p>
  {:else if top.rests}
    <p>{W.earlier.notStarted(who)}</p>
  {/if}
  {#if top.rests && !reads}
    <div class="buttons">
      <button data-control="main" data-do="go-on" disabled={paid?.busy} onclick={() => start(false)}>{top.rests === "returns" ? (paid?.words?.goOn ?? W.earlier.goOn) : (paid?.words?.begin ?? W.earlier.begin)}</button>
      {#if top.rests === "returns" && !top.missing}
        <button data-control="quiet" data-do="fresh-now" title={W.earlier.freshHint} disabled={paid?.busy} onclick={() => start(true)}>{paid?.words?.fresh ?? W.earlier.fresh}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .before {
    flex-shrink: 0;
    margin: 8px var(--f-talk-side, 12px) 0;
    padding: 4px 10px 6px;
    border: 1px dashed var(--s);
    border-radius: var(--f-talk-small-corner, 6px);
  }

  /* In a low panel they stand right above the line for writing, which would cover them. */
  .before .buttons {
    position: sticky;
    bottom: var(--writing);
    margin-bottom: -6px;
    padding-bottom: 6px;
    background: var(--card, light-dark(#ffffff, #20242a));
  }

  .sign {
    display: inline-block;
    min-width: 1em;
    font-weight: bold;
  }
</style>
