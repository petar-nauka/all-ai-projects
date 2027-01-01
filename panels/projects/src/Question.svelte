<!-- A question over the page. Nothing happens before its main button; Escape is „Откажи“. While
  the window answers, the button cannot be pressed again; what went wrong is said here. -->
<script lang="ts">
  import { onDestroy, type Snippet } from "svelte";
  import { W, whyWords } from "./words";

  type Props = { title: string; action: string; ready: boolean; danger?: boolean; act: () => void | Promise<void>; close: () => void; children: Snippet };
  let { title, action, ready, danger = false, act, close, children }: Props = $props();
  let busy = $state(false);
  let problem = $state("");
  /** Left before the answer: then another question can be open in its place, and it is not closed. */
  let left = false;
  onDestroy(() => (left = true));

  async function press(e: SubmitEvent) {
    e.preventDefault();
    if (busy || !ready) return;
    busy = true;
    problem = "";
    try {
      await act();
      if (!left) close();
    } catch (why) {
      problem = whyWords(why);
    }
    busy = false;
  }
</script>

<dialog {@attach (dialog) => dialog.showModal()} aria-label={title} oncancel={(e) => (e.preventDefault(), close())}>
  <form onsubmit={press}>
    <h2>{title}</h2>
    {@render children()}
    {#if problem}<p role="alert">{problem}</p>{/if}
    <div>
      <!-- Only a danger has the keyboard on „Откажи“ first. -->
      <button data-control="main" data-tone={danger ? "danger" : undefined} data-do="act" disabled={busy || !ready}>{action}</button>
      <!-- svelte-ignore a11y_autofocus -->
      <button type="button" data-control="quiet" data-do="cancel" autofocus={danger} onclick={close}>{W.cancel}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(420px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    padding: 16px 20px;
    border: 1px solid var(--float-line, light-dark(#d0d0d0, #3c3c3c));
    border-radius: 10px;
    background: var(--float, light-dark(#ffffff, #1f1f1f));
    box-shadow: 0 8px 28px var(--shadow, rgb(0 0 0 / 30%));
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    font-size: 14px;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 25%);
  }

  h2 {
    margin: 0 0 10px;
    font-size: 1.1em;
    overflow-wrap: anywhere;
  }

  p {
    margin: 8px 0;
    color: var(--bad, light-dark(#b01011, #f88070));
  }

  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    margin-top: 14px;
  }
</style>
