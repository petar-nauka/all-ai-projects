<!-- What of the answer goes back: the part that the user leaves, the changed files, and what the
  session says of each condition. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { type Detail, type Written, written } from "./bridge";
  import { dropResult, giveResult, keepResult, runOf, unkept, unsavedOf } from "./tasks.svelte";
  import { resultFromBefore, troubleWords, W } from "./words";

  type Props = { detail: Detail; marked: string | null; saving: () => () => void; cancel: () => void };
  /** `saving` is called at the press, and what it gives when the result is saved. */
  let { detail, marked, saving, cancel }: Props = $props();

  // What the user writes here is his: a change of the task meanwhile does not write over it.
  const begin = untrack(() => {
    const before = detail.task.outcome;
    const left = unsavedOf(detail);
    if (left) {
      // What he has marked now comes after what he wrote before: nothing of it goes.
      const more = marked !== null && !left.what.text.includes(marked);
      return { ...left.what, text: more ? [left.what.text, marked].filter(Boolean).join("\n\n") : left.what.text, at: left.at };
    }
    const proof = (n: number) => (before?.proofs ?? []).filter((one) => one.accept === n).map((one) => one.text);
    return {
      text: marked ?? before?.text ?? detail.answer?.text ?? "",
      files: (before?.files ?? [...new Set([...(detail.answer?.files ?? []), ...detail.wrote])]).join("\n"),
      proofs: detail.task.accept.map((_, n) => proof(n).join("\n")),
      at: null,
    };
  });
  let text = $state(begin.text);
  let files = $state(begin.files);
  let proofs = $state(begin.proofs);
  let busy = $state(false);

  // Only what he has put here is kept, not what was offered to him.
  let given = untrack(() => (marked === null ? JSON.stringify([begin.text, begin.files, begin.proofs]) : ""));
  $effect(() => {
    const what = { text, files, proofs: $state.snapshot(proofs) };
    const now = JSON.stringify([text, files, what.proofs]);
    if (now === given) return;
    given = now;
    untrack(() => keepResult(runOf(detail), what));
  });
  function done(then: () => void) {
    dropResult(detail.task.number);
    then();
  }

  let problem = $state("");

  /** The names in the list, one on a line. */
  const named = $derived(files.split("\n").map((one) => one.trim()).filter(Boolean));
  /** Only offered: what the session wrote and what somebody else did look the same. */
  let offered = $state.raw<Written>({ files: [], more: false });
  $effect(() => void untrack(() => written(detail.task.number)).then((found) => (offered = found), () => {}));
  // What was there from the beginning is not offered; what he has ticked stays, so that he can take it back.
  const isNew = (one: string) => !begin.files.split("\n").includes(one);
  const later = $derived(detail.later.filter(isNew));
  const others = $derived(offered.files.filter((one) => isNew(one) && !later.includes(one)));
  function tick(file: string, yes: boolean) {
    files = (yes ? [...named, file] : named.filter((one) => one !== file)).join("\n");
  }

  async function save() {
    busy = true;
    problem = "";
    const saved = saving();
    const outcome = {
      text,
      files: named,
      proofs: proofs.map((one, accept) => ({ accept, text: one.trim() })).filter((one) => one.text),
    };
    await giveResult(detail, outcome).then(() => done(saved), (why) => (problem = troubleWords(why)));
    busy = false;
  }
</script>

{#snippet ticks(all: string[])}
  {#each all as file (file)}
    <label class="tick"><input type="checkbox" checked={named.includes(file)} onchange={(e) => tick(file, e.currentTarget.checked)} /> {file}</label>
  {/each}
{/snippet}

<section class="give">
  {#if begin.at !== null}<p class="before" data-is="before">{resultFromBefore(begin.at)}</p>{/if}
  {#if unkept.has(detail.task.number)}<p role="alert" data-is="unkept">{unkept.get(detail.task.number)}</p>{/if}
  <label>{W.answer}<textarea data-field="text" rows="7" bind:value={text}></textarea></label>
  <p class="soft">{W.answerHint}</p>
  {#if detail.task.checks.some((one) => one.kind !== "Seen") && text !== detail.task.outcome?.text}<p data-is="checks-go">{W.checksGo}</p>{/if}
  <label>{W.changed}<textarea data-field="files" rows="3" bind:value={files}></textarea></label>
  {#if !detail.task.outcome && detail.wrote.length}<p class="soft" data-is="from-seen">{W.fromSeen}</p>{/if}
  {#if later.length}
    <fieldset data-is="written-later">
      <legend>{W.later}</legend>
      {@render ticks(later)}
    </fieldset>
  {/if}
  {#if others.length}
    <fieldset data-is="written">
      <legend>{W.written}</legend>
      {@render ticks(others)}
      {#if offered.more}<p class="soft">{W.writtenMore}</p>{/if}
    </fieldset>
  {/if}
  <p class="soft" data-is="only-allowed">{detail.task.own_copy ? W.copyNotSeen : detail.task.files.length ? W.onlyAllowed : W.notLooked}</p>
  {#each detail.task.accept as accept, n (n)}
    <label>{W.saidFor}: {accept}<textarea data-field="proof" rows="1" placeholder={W.saidHint} bind:value={proofs[n]}></textarea></label>
  {/each}
  <p class="actions">
    {#if problem}<span role="alert">{problem}</span>{/if}
    <button data-control="main" data-do="save" disabled={busy || !text.trim()} onclick={save}>{W.save}</button>
    <button data-control="quiet" data-do="cancel" disabled={busy} onclick={() => done(cancel)}>{W.cancel}</button>
  </p>
</section>

<style>
  fieldset {
    max-height: 12em;
    margin: 6px 0;
    padding: 4px 10px 6px;
    overflow-y: auto;
    border: 1px solid var(--l);
    border-radius: 6px;
  }

  legend {
    padding: 0 4px;
  }

  .tick {
    margin: 2px 0;
    overflow-wrap: anywhere;
  }
</style>
