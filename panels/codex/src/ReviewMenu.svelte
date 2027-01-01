<!-- What Codex is to review, chosen from what Git names, and what that costs. Nothing begins
  before „Прегледай“ is pressed. -->
<script lang="ts">
  import { around } from "desk-words";
  import type { Repository, Wanted } from "./bridge";
  import type { CodexTalk } from "./talk.svelte";
  import { visible } from "desk-talk/visible";
  import { dateOf, W } from "./words";

  /** `account`: whose subscription counts it. `low`: there is little place for the menu. */
  let { talk, account, low, close }: { talk: CodexTalk; account: string; low: boolean; close: () => void } = $props();

  type What = Wanted["what"];
  /** From so many branches on there is a line to look for one. */
  const FEW = 8;
  let picked = $state<What | null>(null);
  let sha = $state("");
  let branch = $state("");
  let find = $state("");

  const got = $derived(talk.reviewable && talk.reviewable !== "asked" ? talk.reviewable : null);
  const place = $derived(got && "repository" in got ? got.repository : null);
  const here = $derived(place?.state === "here" ? place : null);
  const files = $derived(here ? here.changed + here.new : 0);
  /** A branch against which there is nothing to see. The new files are not in such a difference. */
  const same = (one: Repository["branches"][number]) => one.own === 0 && !here?.changed;
  const others = $derived(here?.branches.some((one) => !same(one)) ?? false);
  const found = $derived(here?.branches.filter((one) => one.name.toLowerCase().includes(find.trim().toLowerCase())) ?? []);
  const something = $derived(files > 0 || others || !!here?.commits.length);
  /** What is not committed is the first thought; the rest is chosen by the person. */
  const what = $derived(picked ?? (files ? "changes" : null));

  const wanted = $derived.by((): Wanted | null => {
    if (what === "changes") return { what };
    if (what === "commit" && sha) return { what, sha };
    return what === "branch" && branch ? { what, name: branch } : null;
  });
  const counts = $derived(around(W.countsFor));
  const paid = $derived(talk.top?.account?.kind === "apiKey");

  function start() {
    if (!wanted) return;
    talk.review(wanted);
    close();
  }
</script>

{#snippet choice(which: What, name: string)}
  <button data-control="quiet" data-what={which} aria-pressed={what === which} onclick={() => (picked = which)}>{name}</button>
{/snippet}

<h3>{W.reviewTitle}</h3>
{#if !got}
  <p class="soft" role="status">{W.askingGit}</p>
{:else if "why" in got}
  <p class="warn" data-is="no-review">{got.why}</p>
  <button data-control="quiet" data-do="ask-again" onclick={talk.askReviewable}>{W.tryAgain}</button>
{:else if place?.state === "none"}
  <p data-is="no-repository">{W.noRepository}</p>
{:else if place?.state === "noGit"}
  <p data-is="no-git">{W.noGit}</p>
{:else if place?.state === "unclear"}
  <p class="warn" data-is="unclear">{W.gitUnclear(visible(place.why))}</p>
  <button data-control="quiet" data-do="ask-again" onclick={talk.askReviewable}>{W.tryAgain}</button>
{:else if !something}
  <p data-is="no-changes">{W.nothingToReview}</p>
{:else if here}
  {#if here.top}
    {const said = $derived(around(W.repositoryAbove))}
    <p class="soft" data-is="above">{said.before}<code>{here.top}</code>{said.after}</p>
  {/if}
  {#if !files}<p data-is="nothing-changed">{W.allCommitted}</p>{/if}
  <div class="kinds" role="group" aria-label={W.whatToReview}>
    {#if files}{@render choice("changes", W.withoutCommit)}{/if}
    {#if here.commits.length}{@render choice("commit", W.oneCommit)}{/if}
    {#if here.branches.length}{@render choice("branch", W.againstBranch)}{/if}
  </div>
  {#if what === "changes"}
    <p data-is="about">{here.branch ? W.changesIn(visible(here.branch), here.changed, here.new) : W.changes(here.changed, here.new)}</p>
  {:else if what === "commit"}
    <p class="soft" data-is="about">{W.chooseCommit(here.commits.length)}</p>
    <div role="radiogroup" aria-label={W.commit}>
      {#each here.commits as one (one.sha)}
        <button class="one" data-row role="radio" data-commit={one.short} aria-checked={sha === one.sha} onclick={() => (sha = one.sha)}>
          {visible(one.title) || W.noTitle} <small>{one.short}, {dateOf(one.at)}</small>
        </button>
      {/each}
    </div>
  {:else if what === "branch"}
    <p class="soft" data-is="about">{W.chooseBranch}</p>
    {#if here.branches.length > FEW}
      <input type="text" bind:value={find} aria-label={W.findBranch} placeholder={W.findBranch} autocomplete="off" spellcheck="false" />
    {/if}
    <div role="radiogroup" aria-label={W.branch}>
      {#each found as one (one.name)}
        <button class="one" data-row role="radio" data-branch={one.name} aria-checked={branch === one.name} disabled={same(one)} onclick={() => (branch = one.name)}>
          {visible(one.name)}
          <small>{same(one) ? W.noDifference : one.own === null ? "" : one.own ? W.notInIt(one.own) : W.onlyUncommitted}</small>
        </button>
      {:else}
        <p>{W.noSuchBranch}</p>
      {/each}
    </div>
    {#if here.more}<p class="soft">{W.moreBranches}</p>{/if}
  {/if}
  <div class={["foot", { low }]}>
    <p data-is="cost">
      {talk.top?.conversation ? W.workOf(talk.top.conversation.model) : W.work}
      {#if paid}{W.paidApart}{:else}{counts.before}<b>{account}</b>{counts.after}{/if}
      {W.whileReviews}
    </p>
    {#if got.reads === false}
      <p class="warn" data-is="cannot-read">{W.cannotRead}</p>
    {:else if got.reads === null}
      <p class="soft" data-is="maybe-cannot-read">{W.maybeCannotRead}</p>
    {/if}
    <div class="buttons">
      <button data-control="main" data-do="review-yes" disabled={!wanted || !talk.ready} onclick={start}>{W.reviewNow}</button>
      <button data-control="quiet" data-do="review-no" onclick={close}>{W.notNow}</button>
    </div>
  </div>
{/if}

<style>
  .kinds {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space, 4px);
    margin: 4px 6px 6px;
  }

  input {
    box-sizing: border-box;
    width: calc(100% - 12px);
    margin: 0 6px 4px;
    padding: 4px 10px;
    border: 1px solid var(--field-line, var(--l));
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--field, none);
    color: var(--on-field, inherit);
    font: inherit;
  }

  /* What it costs and the press stay in sight under a long list. */
  .foot {
    position: sticky;
    bottom: -8px;
    margin: 6px -8px -8px;
    padding: 6px 8px 10px;
    border-top: 1px solid var(--l);
    background: var(--float, var(--card, light-dark(#ffffff, #20242a)));
  }

  .foot.low {
    position: static;
  }

  .foot .buttons {
    padding: 0 6px;
  }
</style>
