<!-- The password of „Тайни“, in the box of the question and after his „yes“. When the session goes while he
  types, the field stays and takes the keys until he closes it: the rest of the password would go into a
  terminal, and a session would read it. -->
<script lang="ts">
  import type { By } from "./bridge";
  import { L } from "./lockWords";

  type Props = { gone: boolean; hello: boolean; problem: string; give: (by: By) => Promise<void>; close: () => void };
  let { gone, hello, problem, give, close }: Props = $props();
  const own = $props.id();
  let password = $state("");
  let busy = $state(false);

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!password) return;
    const given = password;
    password = "";
    await send({ password: given });
  }
  async function send(by: By) {
    if (busy || gone) return;
    busy = true;
    await give(by);
    busy = false;
  }
</script>

<form onsubmit={submit} autocomplete="off" data-opening data-gone={gone || undefined}>
  {#if gone}
    <p class="gone" role="alert" data-says-gone>{L.gone}</p>
  {:else}
    <p id="{own}-type">{L.type}</p>
  {/if}
  {#if problem && !gone}<p class="problem" role="alert" data-problem>{problem}</p>{/if}
  <input type="password" data-field="password" aria-label={L.password} aria-describedby={gone ? undefined : `${own}-type`} spellcheck="false" autocomplete="off" bind:value={password} {@attach (field) => field.focus()} />
  <div class="ways">
    {#if gone}
      <button type="button" data-control="main" data-do="close" onclick={close}>{L.close}</button>
    {:else}
      <button type="submit" data-control="main" data-do="give" disabled={busy || !password}>{L.give}</button>
      {#if hello}<button type="button" data-control="quiet" data-do="hello" disabled={busy} onclick={() => void send("hello")}>{L.hello}</button>{/if}
      <button type="button" data-control="quiet" data-do="back" disabled={busy} onclick={close}>{L.back}</button>
    {/if}
  </div>
</form>

<style>
  form {
    display: grid;
    gap: 6px;
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .gone {
    font-weight: 600;
  }

  .problem {
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  input {
    width: 100%;
    padding: 4px 8px;
    border: 1px solid var(--field-line, light-dark(#cecece, #3c3c3c));
    border-radius: var(--f-secret-use-word, 4px);
    corner-shape: var(--f-secret-use-curve, round);
    background: var(--field, light-dark(#ffffff, #313131));
    color: var(--on-field, inherit);
    font: inherit;
  }

  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 6px var(--control-space);
  }
</style>
