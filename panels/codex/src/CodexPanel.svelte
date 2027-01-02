<!--
  A conversation with Codex. `program` is a name from the list on the Rust side. `place` names
  this conversation: a panel that leaves the page and comes back with the same name finds it as
  it was, with the requests that wait. Only `closeConversation(place)` ends it. `account` is the
  name that the window has for the account; without it the email that Codex gives is shown.
  With `head={false}` the panel has no line of its own above the conversation: the window shows
  what stood there and has the same buttons, through `conversationAt(place)`.
  `openFile` opens a file of the project at a line, for a finding of a review; without it a
  finding shows its place and cannot be pressed.
  `inTerminal` opens the session in a terminal instead, for a Codex that was not tried.
  With `reads` nothing can start: the window says why. With `waits` nothing starts by itself: what was kept from before the closing is shown, and
  Codex starts at „Продължи“ or „Пусни“. With `keep={false}` nothing of it is written on the
  disk and nothing from before is shown. Both count when the place is first shown.
  The forms of the buttons are those of `project-desk/theme/controls.css`, which the window
  loads. `sign` is what the window draws on three of them, by its name; without it they keep
  their words.
-->
<script lang="ts">
  import { around } from "desk-words";
  import { tick } from "svelte";
  import { talkKeys } from "./keys";
  import type { Signs } from "desk-talk/Sign.svelte";
  import { visible } from "desk-talk/visible";
  import { answeredBy, effortOf } from "desk-talk/words";
  import type { Folds } from "desk-talk/turns";
  import { conversationAt, nameOf } from "./above.svelte";
  import type { Own } from "./bridge";
  import AllCard from "./AllCard.svelte";
  import Choices from "./Choices.svelte";
  import Head from "./Head.svelte";
  import LimitsLine from "./LimitsLine.svelte";
  import Menus from "./Menus.svelte";
  import type { OpenFile } from "./open";
  import OwnEntry from "./OwnEntry.svelte";
  import PastList from "./PastList.svelte";
  import { CodexTalk } from "./talk.svelte";
  import TrustCard from "./TrustCard.svelte";
  import UntriedCard from "./UntriedCard.svelte";
  import { aboutWho, getsOf, gotOf, reviewedOf, rulesOf, W } from "./words";
  // The last: what the frame says for its cards and their words wins over a rule of the same weight
  // in the components above.
  import Panel from "desk-talk/Panel.svelte";

  type Given = { program: string; place: string; account?: string; head?: boolean; openFile?: OpenFile; waits?: boolean; reads?: boolean; keep?: boolean; sign?: Signs; endsToo?: () => Promise<string>; inTerminal?: () => void };
  let { program, place, account, head: line = true, openFile, waits = false, reads = false, keep = true, sign, endsToo, inTerminal }: Given = $props();
  const talk = $derived(new CodexTalk(place));
  const above = $derived(conversationAt(place));
  $effect.pre(() => above.shows(talk));
  $effect.pre(() => above.named(account));

  /** A review is never folded, and what it found stands where it is. */
  const folds: Folds<Own> = ({ kind }) => (kind === "review" ? "begins" : kind === "findings" || kind === "selfReview" ? "apart" : undefined);

  const top = $derived(talk.top);
  let panel = $state<{ focus: () => void }>();

  /** What Codex said before the closing is no word about now. */
  const rule = $derived(top?.conversation && !top.earlier && rulesOf(top.conversation));
  const p = $derived(top?.problem);
  /** „Опитай пак“ for „всичко е позволено“ asks once more, for this refusal alone. */
  let asksFor = $state.raw<typeof p>(null);
  const gone = $derived(top?.gone);
  const deaf = $derived.by(() => {
    const add = top?.reviews ? W.noMessagesNow : undefined;
    if (top?.compacts) return { line: W.afterCompact, add };
    if (top?.reviews) return { line: W.afterReview, add };
  });

  /** What had the keyboard before the list of the earlier conversations. */
  let had: Element | null = null;
  $effect.pre(() => {
    if (above.pastOpen) had = document.activeElement;
  });
  function pastOver(chosen: boolean) {
    above.pastOpen = false;
    // What is under the list takes no keyboard until the list is gone.
    void tick().then(() => {
      if (!chosen && had instanceof HTMLElement && had !== document.body) had.focus();
      // Also when that one is no longer there to take it.
      if (chosen || document.activeElement !== had) panel?.focus();
    });
  }
  function pressed(e: KeyboardEvent) {
    if (talkKeys.find(e) !== "codex.earlier" || !top || reads) return;
    e.preventDefault();
    e.stopPropagation();
    if (above.pastOpen) pastOver(false);
    else above.pastOpen = true;
  }
</script>

{#snippet ownEntry(entry: Own, link: (address: string) => void)}<OwnEntry {entry} {link} {openFile} />{/snippet}
<Panel
  bind:this={panel}
  {talk}
  who="Codex"
  {program}
  {waits}
  {reads}
  {keep}
  {sign}
  headed={line || above.details}
  covered={!!top && above.pastOpen}
  bind:asked={above.asked}
  {endsToo}
  whole="findings"
  {folds}
  quotes
  {deaf}
  gets={getsOf}
  onkeydown={pressed}
>
  {#snippet head()}
    {#if top}<Head {top} {above} waiting={talk.waiting.length} {line} askAgain={() => talk.trust(null)} />{/if}
  {/snippet}
  {#snippet cover(height)}
    {#if top}<PastList {top} {place} {sign} {height} own={ownEntry} close={pastOver} />{/if}
  {/snippet}
  {#snippet own(entry, link)}{@render ownEntry(entry, link)}{/snippet}
  {#snippet last()}
    {#if top?.reviews}<p class="soft" data-is="reviews" role="status">{W.reviews(visible(reviewedOf(top.reviews)))}</p>{/if}
    {#if top?.decides}<p class="soft" data-is="decides" role="status">{W.decides}</p>{/if}
  {/snippet}
  {#snippet over()}
    {#if top?.untried && top.version}<p class="soft untried" data-is="untried" role="status">{W.untried.line(top.version)}</p>{/if}
    {#if talk.who === "all"}
      <div class="all" data-is="all-allowed" role="status">
        <b>{W.all.line}</b>
        <button data-control="quiet" data-do="who-person" disabled={!!top?.askedApproves} title={top?.turn ? W.who.stops : undefined} onclick={() => talk.approves("person")}>{W.who.backTo}</button>
      </div>
    {/if}
  {/snippet}
  {#snippet notices(then)}
    {#if top?.asksTrust}
      <TrustCard {...top.asksTrust} answer={(yes) => then(() => talk.trust(yes))} />
    {:else if top?.waitsForAccount}
      <p class="wait" data-is="waits-for-account" role="status">{W.waitsForAccount}</p>
    {:else if p?.kind === "untried"}
      <UntriedCard found={p.found} answer={() => then(talk.letIn)} terminal={inTerminal} />
    {:else if p}
      <div class="card" data-problem={p.kind} role="alert">
        {#if p.kind === "version"}
          {const said = $derived(around((found) => (p.differs ? W.newerDiffers(found) : W.otherVersion(found, p.checked.join(", ")))))}
          <p>{said.before}<b>{p.found ?? W.versionUnknown}</b>{said.after}</p>
          {#if inTerminal}<button data-control="main" data-do="in-terminal" onclick={inTerminal}>{W.untried.terminal}</button>{/if}
        {:else if p.kind === "login"}
          <p>{W.noLogin}</p>
        {:else if p.kind === "reviewer"}
          <p>{W.otherReviewer}</p>
        {:else if p.kind === "notTaken" && asksFor === p}
          <AllCard yes={() => then(() => talk.approves("all", true))} no={() => then(() => (asksFor = null))} />
        {:else if p.kind === "notTaken"}
          <p>{W.notTaken.said(W.who.names[p.wanted])}</p>
          {#if p.why}<p class="soft">{W.itsWords(visible(p.why))}</p>{/if}
          {#if p.got}<p class="soft">{W.notTaken.got(gotOf(p.got))}</p>{/if}
          <div class="buttons">
            {#if p.wanted !== "person"}
              <button data-control="main" data-do="who-person" onclick={() => then(() => talk.approves("person"))}>{W.notTaken.goOn}</button>
            {/if}
            <button data-control="quiet" data-do="who-again" onclick={() => then(() => (p.wanted === "all" ? (asksFor = p) : talk.approves(p.wanted)))}>{W.tryAgain}</button>
          </div>
        {:else if p.kind === "return"}
          {#if top?.earlier}
            <p>{W.cannotGoOn}</p>
            <p class="soft">{W.itsWords(p.why)}</p>
          {:else}
            <p>{W.notReturned(p.why)}</p>
          {/if}
          <button data-control="main" data-do="fresh" onclick={() => talk.start(true)}>{W.startNew}</button>
        {:else}
          <p>{p.why}</p>
        {/if}
      </div>
    {:else if top?.server.stage === "ended" && !top.server.asked}
      <div class="card" data-problem="ended" role="alert">
        <p>{W.endedItself}</p>
        {#if top.server.lastWords}<p class="soft">{W.lastWords(top.server.lastWords)}</p>{/if}
      </div>
    {/if}
    {#if top?.hold && !top.waitsForAccount}
      <div class="card" data-hold={top.hold} role="alert">
        {#if top.hold === "accountChecked"}
          <p>{W.loginChanged}</p>
        {:else if top.hold === "accountChanged" && top.account?.kind === "nobody"}
          <p>{W.nobodyNow}</p>
          <button data-control="main" data-do="seen" onclick={() => then(talk.accountSeen)}>{W.checkAgain}</button>
        {:else if top.hold === "accountChanged"}
          {const said = $derived(around(W.accountChanged))}
          <p>{said.before}<b data-is="account-now">{top.account ? nameOf(top.account) : W.account.unknown}</b>{said.after}</p>
          <button data-control="main" data-do="seen" onclick={() => then(talk.accountSeen)}>{W.goOnWithIt}</button>
        {:else if top.hold === "accountUnknown"}
          <p>{W.accountNotSaid}</p>
          <button data-control="main" data-do="seen" onclick={() => then(talk.accountSeen)}>{W.checkAgain}</button>
        {:else}
          <p>{W.notYours}</p>
          <button data-control="main" data-do="who-person" onclick={() => then(() => talk.approves("person"))}>{W.who.backTo}</button>
        {/if}
      </div>
    {/if}
  {/snippet}
  {#snippet menus(menu)}<Menus {menu} {talk} account={above.account?.words ?? ""} />{/snippet}
  {#snippet choices(menu)}<Choices {menu} {talk} {sign} />{/snippet}
  {#snippet rules(menu)}
    {#if rule}
      {const who = $derived(talk.who === "all" ? "all" : rule.who)}
      <span class="rules" data-is="rules" data-who={who} title={W.rules(rule.asked)}>
        <button data-control="quiet" data-do="who" disabled={!!top?.askedApproves || !!p || top?.server.stage !== "alive"} aria-haspopup="true" aria-expanded={menu.is === "who" || menu.is === "all"} title="{W.who.title}. {aboutWho(who, top)}" onclick={() => menu.open("who")}>
          {W.approves} <span><b class={{ warn: who !== "person" }}>{W.who.names[who]}</b>{#if top?.askedApproves}{" "}{W.who.next(W.who.names[top.askedApproves])}{:else if top?.afterTurn}{" "}<span data-is="after-turn">{W.who.later}</span>{/if} ▾</span>
        </button>
        <span class="whole">· {W.files} <b class={{ warn: rule.wide }}>{rule.files}</b></span>
      </span>
    {/if}
  {/snippet}
  {#snippet warns()}
    {#if gone}
      {const said = $derived(around((now) => (gone.effort ? W.effortGone(effortOf(gone.effort), gone.model, now) : W.modelGone(gone.model, now))))}
      <p class="warn" data-is="gone" role="status">{said.before}<b>{answeredBy(gone.now)}</b>{said.after}</p>
    {/if}
  {/snippet}
  {#snippet below(menu)}{#if top}<LimitsLine {menu} {top} />{/if}{/snippet}
</Panel>

<style>
  /* The place is for the request: with this button the account would not be read whole. Ctrl+H still works. */
  @container head (max-width: 560px) {
    :global(.panel[data-tight="true"] [data-do="past"]) {
      display: none;
    }
  }

  .all {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
    padding: 5px var(--f-talk-side, 12px);
    color: var(--bad);
    border-bottom: 1px solid var(--bad);
  }

  .untried {
    margin: 0;
    padding: 3px var(--f-talk-side, 12px);
  }

  :global(.dock > [data-is="waits-for-account"]) {
    margin: 0 var(--f-talk-side, 12px) 8px;
  }
</style>
