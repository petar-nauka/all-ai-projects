<!-- A new password for the file: typed twice, or made up here. It stays on this page only until
  the file is saved. -->
<script lang="ts">
  import { copy, good, madeUp } from "./bridge";
  import { asTrouble, W } from "./words";

  type Props = { first: string; second: string };
  let { first = $bindable(), second = $bindable() }: Props = $props();
  let seen = $state(false);
  let problem = $state("");
  let news = $state("");
  let made = $state(false);

  const failed = (why: unknown) => (problem = asTrouble(why).words);
  const typed = () => ((problem = news = ""), (made = false));
  /** What Rust would refuse is said as soon as he leaves the field. */
  const look = () => first && good(first).catch(failed);
  async function make() {
    try {
      first = second = await madeUp();
      [seen, made, problem, news] = [true, true, "", ""];
    } catch (why) {
      failed(why);
    }
  }
  const take = () => copy(first).then(() => (news = W.copied), failed);
</script>

<div class="password" data-password>
  <div class="fields">
    <label>
      {W.password}
      <input type={seen ? "text" : "password"} data-field="password" autocomplete="new-password" spellcheck="false" bind:value={first} oninput={typed} onchange={look} />
    </label>
    <label>
      {W.passwordAgain}
      <input type={seen ? "text" : "password"} data-field="again" autocomplete="new-password" spellcheck="false" bind:value={second} oninput={typed} />
    </label>
  </div>
  <p class="note">{W.passwordHint}</p>
  <div class="row">
    <button type="button" data-control="quiet" data-do="make-up" onclick={make}>{W.makeUp}</button>
    {#if first}
      <button type="button" data-control="quiet" data-do="see" onclick={() => (seen = !seen)}>{seen ? W.hide : W.reveal}</button>
      <button type="button" data-control="quiet" data-do="copy" onclick={take}>{W.copy}</button>
    {/if}
  </div>
  {#if problem}<p class="bad" role="alert" data-weak>{problem}</p>{/if}
  {#if news}<p class="note" role="status" data-news>{news}</p>{/if}
  {#if made}<p role="status" data-made><strong>{W.madeUp}</strong></p>{/if}
  <p data-lost>{W.lost}</p>
</div>

<style>
  .password {
    margin: 6px 0 0 26px;
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 8px 12px;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  input {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-parcel-field-corner, 6px);
    corner-shape: var(--f-parcel-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: 14px/1.4 Consolas, "Cascadia Mono", monospace;
  }

  input:focus-visible {
    outline: 2px solid var(--focus, light-dark(#005fb8, #0078d4));
    outline-offset: 1px;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    margin: 4px 0;
  }

  p {
    margin: 4px 0;
  }

  .note {
    color: var(--soft, light-dark(#616161, #9d9d9d));
  }

  .bad {
    color: var(--bad, light-dark(#b01011, #f88070));
  }
</style>
