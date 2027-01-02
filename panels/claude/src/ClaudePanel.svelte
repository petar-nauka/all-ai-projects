<!--
  A conversation with Claude Code, beside its terminal. `program` is a name from the list on the
  Rust side. `place` names this conversation: a panel that leaves the page and comes back with the
  same name finds it as it was, with the requests that wait. Only `closeConversation(place)`
  ends it.
  With `head={false}` the panel has no line of its own above the conversation: the window shows
  what stood there and has the same buttons, through `conversationAt(place)`.
  What was kept from before the closing is shown, and goes on only at „Продължи“; nothing of it is
  sent again. When nothing was kept, Claude Code starts at once, or with `waits` at „Пусни“;
  before its first start in a folder the person is asked. A conversation that the window has given
  to a terminal (`handOver`) starts nothing here until the window takes it back. With `keep={false}` nothing of it is written on the disk
  and nothing from before is shown. Both count when the place is first shown.
  The forms of the buttons are those of `project-desk/theme/controls.css`, which the window
  loads. `sign` is what the window draws on two of them, by its name; without it they keep
  their words.
  With `reads` nothing can start: the window says why. With `paid` each start is paid: its buttons say
  so, and the window hears of the press first. `stopped` is why nothing may be sent now to a program
  that works; what it has begun goes on.
  `endsToo` is asked at each question before the end of the process: what the window adds to it.
  `first` is what the window says before the first message, and `login` what it says when Claude Code has
  no login: a window that checks the account itself has other words for it than the panel.
  `warnsOf` is what the window says of a file that the line names with `@`, before it is sent.
-->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Signs } from "desk-talk/Sign.svelte";
  import { visible } from "desk-talk/visible";
  import { around } from "desk-words";
  import { conversationAt } from "./above.svelte";
  import Choices from "./Choices.svelte";
  import Commands from "./Commands.svelte";
  import Head from "./Head.svelte";
  import LimitLine from "./LimitLine.svelte";
  import Menus from "./Menus.svelte";
  import OwnEntry from "./OwnEntry.svelte";
  import { type Paid, starts } from "desk-talk/view";
  import Refusal from "./Refusal.svelte";
  import { ClaudeTalk } from "./talk.svelte";
  import TrustCard from "./TrustCard.svelte";
  import { folds, W } from "./words";
  import WhoCard from "./WhoCard.svelte";
  // The last: what the frame says for its cards and their words wins over a rule of the same weight
  // in the components above.
  import Panel from "desk-talk/Panel.svelte";

  type Given = { program: string; place: string; head?: boolean; waits?: boolean; reads?: boolean; paid?: Paid; stopped?: string; keep?: boolean; sign?: Signs; endsToo?: () => Promise<string>; first?: Snippet; login?: Snippet; warnsOf?: (path: string) => string | null };
  let { program, place, head: line = true, waits = false, reads = false, paid, stopped, keep = true, sign, endsToo, first, login, warnsOf }: Given = $props();
  const talk = $derived(new ClaudeTalk(place));
  const above = $derived(conversationAt(place));
  $effect.pre(() => above.shows(talk));
  $effect.pre(() => void (talk.stopped = !!stopped));

  const top = $derived(talk.top);
  const WHO = "Claude Code";
  const gone = $derived(top?.problem?.kind === "gone");
  const deaf = $derived.by(() => {
    if (talk.handed) return { line: W.deaf.handed };
    if (stopped) return { line: stopped, add: stopped };
    if (gone) return { line: W.deaf.gone };
  });
  /** The names of the mode in which Claude Code asks about everything. */
  const ASKS = new Set(["default", "manual"]);
  /** It does less than either choice, so nothing is stopped for it. */
  const plans = $derived(talk.alive && top?.conversation?.mode === "plan");
  /** One change at a time, and never in the middle of a turn: there only „ти“ can be chosen, for its end. */
  const canChoose = $derived(!!top && !reads && !top.asksTrust && ((!top.turn && !top.waiting) || top.who === "claude") && !top.askedWho && !top.problem && top.server.stage !== "starting");
  const approves = $derived(around(W.who.button));
  let commands = $state<{ key: (e: KeyboardEvent) => boolean }>();
  /** Before the line for writing: the list of the commands takes its keys from it. */
  function keys(e: KeyboardEvent) {
    if (!commands?.key(e)) return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="claude" style:--claude-said={JSON.stringify(W.claudeSaid)} onkeydowncapture={keys}>
<Panel {talk} who={WHO} {program} {waits} {reads} {paid} {keep} {sign} headed={line || above.details} bind:asked={above.asked} {endsToo} {folds} quotes {deaf} service={top?.service} {warnsOf}>
  {#snippet head()}
    {#if top}<Head {top} {above} {line} />{/if}
  {/snippet}
  {#snippet own(entry, link)}<OwnEntry {entry} {link} />{/snippet}
  {#snippet last()}{#if first && top && !talk.written}<div class="soft" data-is="first">{@render first()}</div>{/if}{/snippet}
  {#snippet notices(then)}
    {#if talk.handed}
      <div class="card" data-is="in-terminal" role="note">
        <p><b>{W.card.inTerminal}</b> {W.card.inTerminalWhy}</p>
      </div>
    {:else if top?.asksTrust}
      <TrustCard folder={top.asksTrust} has={top.folderHas} who={top.who} answer={(yes) => then(() => talk.trust(yes))} />
    {:else if top?.problem?.kind === "mode"}
      <WhoCard {paid} is="mode" {top} approves={(who) => then(() => starts(paid, () => talk.approves(who)))}>
        {#if top.who === "claude" && ASKS.has(top.problem.mode)}
          {W.card.noLongerItself}
        {:else}
          {const said = $derived(around(top.who === "person" ? W.card.otherModeFree : W.card.otherMode))}
          {said.before}<b>{visible(top.problem.mode) || W.card.noName}</b>{said.after}
        {/if}
      </WhoCard>
    {:else if top?.problem?.kind === "notByItself"}
      <WhoCard {paid} is="notByItself" {top} approves={(who) => then(() => starts(paid, () => talk.approves(who)))}>
        {W.card.notItself(visible(top.problem.words))}
      </WhoCard>
    {:else if top?.late}
      <WhoCard {paid} is="late" {top} approves={(who) => then(() => starts(paid, () => talk.approves(who)))}>
        {top.background ? W.card.lateBackground : W.card.late}
      </WhoCard>
    {:else if top?.problem?.kind === "gone"}
      <div class="card" data-problem="gone" role="alert">
        <p>{W.card.gone}{#if talk.written}{" "}{W.card.goneWritten}{/if}</p>
        <div class="buttons">
          <button data-control="main" data-do="fresh" title={W.card.freshHint} disabled={paid?.busy} onclick={() => then(() => starts(paid, () => talk.start(true)))}>{paid?.words?.fresh ?? W.head.fresh}</button>
        </div>
      </div>
    {:else if top?.problem?.kind === "account"}
      <div class="card" data-problem="account" role="alert">
        <p>{top.service ? W.card.service(top.service) : paid?.words ? W.card.paid : W.card.account}</p>
      </div>
    {:else if top?.problem}
      <div class="card" data-problem="start" role="alert"><p>{top.problem.why}</p></div>
    {:else if top?.server.stage === "ended" && !top.server.asked}
      <div class="card" data-problem="ended" role="alert">
        <p>{talk.said ? W.card.endedGoOn : W.card.endedFresh}</p>
        {#if top.server.lastWords}<p class="soft">{W.card.lastWords(visible(top.server.lastWords))}</p>{/if}
      </div>
    {:else if top?.last === "failed" && top.why === "authentication_failed" && !top.turn}
      <div class="card" data-problem="login" role="alert">
        {#if login}{@render login()}{:else}<p>{W.card.noLogin}</p>{/if}
      </div>
    {/if}
  {/snippet}
  {#snippet beside(one, then)}<Refusal {one} {talk} {then} />{/snippet}
  {#snippet menus(menu)}<Menus {menu} {talk} />{/snippet}
  {#snippet choices(menu)}<Choices {menu} {talk} />{/snippet}
  {#snippet warns()}
    {#if talk.draft.files.length}
      <p class="soft" data-is="reads">{W.reads}</p>
    {/if}
    <Commands bind:this={commands} {talk} />
  {/snippet}
  {#snippet below()}{#if top}<LimitLine {top} />{/if}{/snippet}
  {#snippet rules(menu)}
    {#if top && !talk.handed}
      <span class="rules who" data-is="rules" data-who={top.who}>
        <button data-control="quiet" data-do="who" disabled={!canChoose} aria-haspopup="true" aria-expanded={menu.is === "who"} title="{W.who.title}. {W.approves[top.who].about} {top.afterTurn ? W.who.waits : top.turn ? (top.who === "claude" ? W.who.inTurn : W.who.afterTurn) : ""}" onclick={() => menu.open("who")}>
          <span class="cut">{approves.before}<b class={{ warn: top.who === "claude" }}>{W.approves[top.who].name}</b>{approves.after}{#if top.askedWho && top.askedWho !== top.who}{" "}{W.who.next(W.approves[top.askedWho].name)}{:else if top.afterTurn}{" "}<span data-is="after-turn">{W.who.later(W.approves.person.name)}</span>{/if}{#if plans}<span data-is="plans">{W.who.plans}</span>{/if} ▾</span>
        </button>
      </span>
    {/if}
  {/snippet}
</Panel>
</div>

<style>
  .claude {
    display: contents;
  }

  /* The common words about a named file are of a program that gets only its path. The right ones for
   * this one are in `warns`. */
  .claude :global([data-is="files"] > p.soft) {
    display: none;
  }

  /* A little lighter than the common one: with that the name of a file in the line is at 4.39 to 1 in the
   * dark theme of the first look. */
  .claude :global(.marks mark) {
    background: color-mix(in srgb, var(--accent, light-dark(#0b6b55, #83dcbd)) 24%, transparent);
  }

  /* As wide as its words: the common line of the rules takes the place that is left. */
  .claude :global(.rules.who) {
    flex: 0 1 auto;
    margin-left: 0;
  }

  .who button {
    max-width: 100%;
  }

  .cut {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .claude p[data-is="reads"] {
    margin: 0;
  }

  /* For a program that reads the screen: who speaks. On the screen the place and the colour say it. */
  .claude :global(.list .person)::before,
  .claude :global(.list .answer)::before {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .claude :global(.list .person) {
    position: relative;
  }

  .claude :global(.list .person)::before {
    content: attr(data-heard);
  }

  .claude :global(.list .answer)::before {
    content: var(--claude-said);
  }
</style>
