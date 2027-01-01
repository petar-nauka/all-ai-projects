<!-- A question or a form over the page. Esc and „Откажи“ leave everything as it was. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { troubleWords, W } from "./words";

  type Props = {
    name: string;
    title: string;
    action: string;
    danger?: boolean;
    /** Whether what it needs is there. */
    ready?: boolean;
    /** The words for what went wrong. */
    say?: (why: unknown) => string;
    act: () => Promise<unknown>;
    /** Another way to the same end, beside the first button. */
    other?: { name: string; words: string; act: () => Promise<unknown> };
    close: () => void;
    children: Snippet;
  };
  let { name, title, action, danger = false, ready = true, say = troubleWords, act, other, close, children }: Props = $props();
  let busy = $state(false);
  let problem = $state("");

  async function press(e: SubmitEvent) {
    e.preventDefault();
    if (ready) await go(act);
  }
  async function go(act: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    problem = "";
    await act().then(close, (why) => (problem = say(why)));
    busy = false;
  }
</script>

<dialog {@attach (d) => d.showModal()} data-dialog={name} aria-label={title} oncancel={(e) => (e.preventDefault(), busy || close())}>
  <form onsubmit={press} oninput={() => (problem = "")} autocomplete="off">
    <h2>{title}</h2>
    {@render children()}
    <!-- They stay in sight however long the text above is. -->
    <div class="ways">
      {#if problem}<p role="alert" data-problem>{problem}</p>{/if}
      <button type="submit" data-control="main" data-tone={danger ? "danger" : undefined} data-do="act" disabled={busy || !ready}>{action}</button>
      {#if other}<button type="button" data-control="quiet" data-do={other.name} disabled={busy} onclick={() => void go(other.act)}>{other.words}</button>{/if}
      <button type="button" data-control="quiet" data-do="cancel" disabled={busy} onclick={close}>{W.cancel}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 32px));
    max-height: 90vh;
    padding: 16px 20px 0;
    border: 1px solid var(--float-line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: var(--f-secrets-box, 10px);
    corner-shape: var(--f-secrets-curve, round);
    background: var(--float, light-dark(#ffffff, #1f1f1f));
    box-shadow: var(--f-secrets-shadow, 0 8px 28px var(--shadow, rgb(0 0 0 / 30%)));
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  dialog::backdrop {
    background: var(--veil, rgb(0 0 0 / 25%));
  }

  h2 {
    margin: 0 0 8px;
    font-size: 1.15em;
    overflow-wrap: anywhere;
  }

  .ways {
    position: sticky;
    bottom: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px var(--control-space);
    margin: 14px -20px 0;
    padding: 8px 20px 16px;
    background: inherit;
  }

  form {
    background: inherit;
  }

  .ways p {
    flex-basis: 100%;
    margin: 0;
    color: var(--bad, light-dark(#b01011, #f88070));
    overflow-wrap: anywhere;
  }
</style>
