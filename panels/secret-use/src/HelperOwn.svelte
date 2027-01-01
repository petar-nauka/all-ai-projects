<!-- „Питай помощник“: the user gives a task to one of the models that he has ticked for this project. How
  long it is and the most that it costs stand above the button, and his press is the yes for this one task.
  The answer is shown here; into a session it goes only as a text that is not sent. -->
<script lang="ts">
  import { type Helpers, type Into, type OfProject, stopOwnTask } from "./helperBridge";
  import { cost, H, howWords, left, number, ownRefused, troubleOf } from "./helperWords";
  import { told } from "./now.svelte";
  import { nameOf, ownOf } from "./own.svelte";

  type Props = {
    project: OfProject & { name: string };
    page: Helpers;
    copy: (text: string) => Promise<unknown>;
    /** The session of this project that is open and runs. */
    into?: Into;
  };
  let { project, page, copy, into }: Props = $props();

  const id = $props.id();
  const own = $derived(ownOf(project.number));
  const ready = $derived(page.choice.models.length > 0 && page.keys.some((one) => one.number === page.choice.key) && page.day !== null);
  // With one ticked there is nothing to choose. One that is ticked no more is not kept.
  $effect(() => {
    const ticked = page.choice.models;
    if (!ticked.includes(own.model)) own.model = ticked.length === 1 ? ticked[0]! : "";
  });
  // Also after each change of the choices, and of what was spent.
  $effect(() => {
    void [own.task, own.model, page];
    if (!ready || own.works) return;
    const [now, of] = [own, project];
    const soon = setTimeout(() => void now.lookAt(of), 200);
    return () => clearTimeout(soon);
  });

  $effect(() => {
    if (!own.brought || !text) return;
    own.brought = false;
    text.focus();
  });

  const mine = (runs: { session: string }[]) => runs.some((run) => !run.session);
  const stands = $derived(!own.works ? "" : mine(told.now.helpers.waiting) ? H.ask.waits : H.ask.works);
  const answer = $derived(own.answer);

  let text = $state<HTMLTextAreaElement>();
  let said = $state("");
  const say = (what: Promise<unknown>, good: string, bad: (why: unknown) => string) => {
    said = "";
    void what.then(
      () => (said = good),
      (why) => (said = bad(why)),
    );
  };
  /** The button goes with the task, so the keyboard goes to what stays. */
  function stop() {
    text?.focus();
    void stopOwnTask(nameOf(project.number));
  }
</script>

<section class="sheet" data-own aria-labelledby="{id}-title">
  <h2 id="{id}-title">{H.ask.title}</h2>
  <p class="soft">{H.ask.about}</p>
  {#if !ready}<p class="strong" data-needs>{H.ask.needs}</p>{/if}
  <label class="wide">
    <span>{H.ask.task}</span>
    <textarea name="own-task" rows="5" spellcheck="false" readonly={own.works} bind:this={text} bind:value={own.task} oninput={own.changed}></textarea>
  </label>
  {#if ready}
    <label class="line">
      {H.ask.model}
      <select name="own-model" disabled={own.works} bind:value={own.model} onchange={own.changed}>
        {#if page.choice.models.length !== 1}<option value="">{H.ask.chooseModel}</option>{/if}
        {#each page.choice.models as name (name)}<option value={name}>{name}</option>{/each}
      </select>
    </label>
    {#if own.look}
      {#if own.look.unseen}<p data-own-unseen>{H.ask.unseen}</p>{/if}
      <p data-own-look>{H.task(number(own.look.signs))} {H.worst(cost(own.look.worst), left(own.look.left))}</p>
      {#if own.look.worst > own.look.left}<p class="bad" data-own-too-much>{H.ask.tooMuch}</p>{/if}
    {/if}
    <p class="soft">{H.ask.sends}</p>
    <div class="line">
      <button type="button" data-control="main" data-do="own-send" disabled={!own.maySend} onclick={() => void own.send(project)}>{H.ask.send}</button>
      {#if own.works}<button type="button" data-control="quiet" data-do="own-stop" onclick={stop}>{H.stop}</button>{/if}
      <span role="status" data-own-state>{stands}</span>
    </div>
  {/if}
  <p class="bad" role="status" data-own-why>{own.why === undefined ? "" : ownRefused(own.why)}</p>
  {#if answer}
    <h3>{H.ask.answer(answer.model)}</h3>
    <p class="soft" data-own-end>{howWords(answer.end.how)} {H.ask.costs(cost(answer.end.cost))} {H.ask.proposal}</p>
    {#if answer.unseen}<p data-own-answer-unseen>{H.ask.unseenAnswer}</p>{/if}
    {#if answer.text.trim()}
      <pre data-own-answer>{answer.text}</pre>
      <div class="line">
        {#if into}<button type="button" data-control="main" data-do="own-into" onclick={() => say(into.put(answer.text), "", troubleOf)}>{H.ask.into(into.name)}</button>{/if}
        <button type="button" data-control="quiet" data-do="own-copy" onclick={() => say(copy(answer.text), H.ask.copied, () => H.ask.notCopied)}>{H.copy}</button>
        <span role="status" data-own-said>{said}</span>
      </div>
      {#if !into}<p class="soft" data-own-no-session>{H.ask.noSession}</p>{/if}
      <p class="soft">{H.ask.notKept}</p>
    {:else}
      <p data-own-empty>{H.ask.empty}</p>
    {/if}
  {/if}
</section>

<style>
  .sheet {
    display: grid;
    justify-items: start;
    gap: 8px;
    min-width: 0;
    padding: 10px 12px;
    border: 1px solid var(--line, light-dark(#e5e5e5, #2b2b2b));
    border-radius: var(--f-secret-use-note, 6px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--card, light-dark(#ffffff, #1f1f1f));
  }

  h2,
  h3,
  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  h2 {
    font-size: 16px;
    font-weight: 600;
  }

  h3 {
    margin-top: 4px;
    font-size: 14px;
    font-weight: 600;
  }

  p:empty {
    display: none;
  }

  .soft {
    color: var(--soft, light-dark(#616161, #a6a6a6));
  }

  .strong {
    font-weight: 600;
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 10px;
    min-width: 0;
  }

  .wide {
    display: grid;
    gap: 5px;
    width: 100%;
    font-weight: 600;
  }

  textarea,
  select,
  pre {
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secret-use-word, 4px);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
  }

  textarea {
    box-sizing: border-box;
    width: 100%;
    max-height: 60vh;
    padding: 6px 8px;
    resize: vertical;
    font: 13px/1.5 Consolas, "Cascadia Mono", monospace;
    field-sizing: content;
    min-height: 7.5em;
  }

  select {
    max-width: 100%;
    padding: 5px 8px;
    font: inherit;
  }

  pre {
    box-sizing: border-box;
    width: 100%;
    max-height: 60vh;
    margin: 0;
    padding: 8px 10px;
    overflow: auto;
    font: 13px/1.5 Consolas, "Cascadia Mono", monospace;
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    user-select: text;
  }
</style>
