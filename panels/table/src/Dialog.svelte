<!-- A question over the panel. Esc and „Откажи“ leave everything as it was. -->
<script lang="ts">
  import { onDestroy, type Snippet } from "svelte";
  import { troubleWords, W } from "./words";

  type Props = {
    name: string;
    title: string;
    action: string;
    /** What the other button says. */
    leave?: string;
    ready?: boolean;
    act: () => Promise<unknown>;
    close: () => void;
    children: Snippet;
  };
  let { name, title, action, leave, ready = true, act, close, children }: Props = $props();
  let busy = $state(false);
  let problem = $state("");
  /** Left before the answer: then another one can be open in its place, and it is not closed. */
  let left = false;
  onDestroy(() => (left = true));

  async function press() {
    busy = true;
    problem = "";
    await act().then(() => left || close(), (why) => (problem = troubleWords(why)));
    busy = false;
  }
</script>

<dialog {@attach (d) => d.showModal()} data-dialog={name} aria-label={title} oncancel={(e) => (e.preventDefault(), close())}>
  <h2>{title}</h2>
  {@render children()}
  <!-- They stay in sight however long the text above is. -->
  <div class="ways">
    {#if problem}<p role="alert">{problem}</p>{/if}
    <button data-control="main" data-do="act" disabled={busy || !ready} onclick={press}>{action}</button>
    <button data-control="quiet" data-do="cancel" onclick={close}>{leave ?? W.cancel}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(720px, 92vw);
    max-height: 90vh;
    padding: 16px 20px;
    border: 1px solid var(--float-line, var(--l));
    border-radius: var(--f-table-box, 10px);
    corner-shape: var(--f-table-curve, round);
    color: var(--text, light-dark(#3b3b3b, #cccccc));
    background: var(--float, var(--c));
    box-shadow: var(--f-table-shadow, 0 4px 16px var(--shadow, transparent));
  }

  dialog::backdrop {
    background: var(--shadow, #0003);
  }

  h2 {
    margin: 0 0 8px;
    font-family: var(--f-table-title-family, inherit);
    font-size: 1.2em;
    font-weight: var(--f-table-title-weight, bold);
  }

  .ways {
    position: sticky;
    bottom: -16px;
    display: flex;
    flex-wrap: wrap;
    gap: var(--control-space);
    margin: 8px -20px -16px;
    padding: 8px 20px 16px;
    background: var(--float, var(--c));
  }

  .ways p {
    flex-basis: 100%;
    margin: 0;
  }
</style>
