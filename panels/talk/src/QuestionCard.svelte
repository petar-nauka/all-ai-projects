<!-- A question of the program to the person, with its choices. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Ask, Question } from "./view";
  import { W } from "./words";

  let {
    question,
    who,
    kept,
    reply,
    more,
  }: { question: Question; who: string; kept: Record<string, string>; reply: (answers: Record<string, string>) => void; more?: Snippet } = $props();

  const OWN = "\u0000own";
  /** The chosen label for each part, or OWN for a text of one's own. */
  let chosen = $state<Record<string, string>>({});
  /** Not kept when the panel leaves the page. */
  let secrets = $state<Record<string, string>>({});

  const key = (part: Ask) => `${question.number}/${part.id}`;
  const free = (part: Ask) => !part.choices.length || chosen[part.id] === OWN;
  const answer = (part: Ask) =>
    (free(part) ? (part.secret ? secrets[part.id] : kept[key(part)]) : chosen[part.id]) ?? "";
  const whole = $derived(question.parts.every((part) => answer(part).trim()));

  function send(e: SubmitEvent) {
    e.preventDefault();
    if (whole) reply(Object.fromEntries(question.parts.map((part) => [part.id, answer(part)])));
  }
</script>

<form data-question={question.number} onsubmit={send} aria-label={W.asks.form(who)}>
  <h3>{W.asks.title(who)} <span class="waits">{W.waitsForYou}</span></h3>
  {#if !question.blocking}<p class="soft">{W.asks.notBlocking(who)}</p>{/if}
  {#each question.parts as part (part.id)}
    <fieldset>
      <legend>{part.header}</legend>
      <p>{part.text}</p>
      {#each part.choices as [label, description] (label)}
        <label><input type="radio" name={key(part)} value={label} bind:group={chosen[part.id]} /> <b>{label}</b> <span class="soft">{description}</span></label>
      {/each}
      {#if part.choices.length && part.other}
        <label><input type="radio" name={key(part)} value={OWN} bind:group={chosen[part.id]} /> <b>{W.asks.other}</b></label>
      {/if}
      {#if free(part)}
        {#if part.secret}
          <input type="password" autocomplete="off" aria-label={part.header} bind:value={secrets[part.id]} />
          <span class="soft">{W.asks.secret}</span>
        {:else}
          <input type="text" aria-label={part.header} bind:value={kept[key(part)]} />
        {/if}
      {/if}
    </fieldset>
  {/each}
  <div class="buttons">
    <button data-control="main" data-do="reply" disabled={!whole}>{W.asks.send}</button>
    {@render more?.()}
  </div>
</form>

<style>
  fieldset {
    margin: 0 0 8px;
    padding: 4px 10px 8px;
    border: 1px solid var(--f-talk-ask-part, var(--float-line, var(--line, light-dark(#d9dde3, #343a43))));
    border-radius: var(--f-talk-small-corner, 6px);
  }

  label {
    display: block;
  }

  input[type="text"],
  input[type="password"] {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--field-line, var(--line, light-dark(#d9dde3, #343a43)));
    border-radius: var(--f-talk-small-corner, 6px);
    background: var(--field, none);
    color: var(--on-field, inherit);
    font: inherit;
  }
</style>
