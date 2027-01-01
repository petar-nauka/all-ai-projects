<!-- A text of Project Harness for a session that the user chooses. It goes into the field of the session and
  nothing is sent. -->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import type { Session as Taker } from "../../../panels/files/src";
  import Recipients from "../../../panels/files/src/Recipients.svelte";
  import { H } from "./harnessWords";

  interface Props {
    text: string;
    sessions: Taker[];
    give: (to: Taker, text: string, waits: () => boolean) => Promise<void>;
    close: () => void;
  }
  let { text, sessions, give, close }: Props = $props();

  // The first is the one in front. One that comes later changes no choice.
  let chosen = $state(untrack(() => sessions[0]?.id));
  let giving = $state(false);
  let refused = $state("");
  let here = true;
  onDestroy(() => (here = false));
  const to = $derived(sessions.find((one) => one.id === chosen));

  function show(card: HTMLDialogElement) {
    card.showModal();
    card.querySelector<HTMLInputElement>("input:checked")?.focus();
  }

  async function hand() {
    if (!to || giving) return;
    giving = true;
    refused = "";
    const { name } = to;
    try {
      await give(to, text, () => here);
      if (here) close();
    } catch (e) {
      refused = H.box.refused(name, e instanceof Error ? e.message : String(e));
    }
    giving = false;
  }
</script>

<dialog {@attach (card) => untrack(() => show(card))} oncancel={close} aria-label={H.box.title} data-what="harness-message">
  <h2>{H.box.title}</h2>
  <Recipients recipients={sessions} bind:chosen off={giving} nobody={H.box.nobody} />
  <blockquote>{text}</blockquote>
  {#if to}<p class="soft">{H.box.waits}</p>{/if}
  {#if refused}<p class="bad" role="alert">{refused}</p>{/if}
  <div class="ways">
    <button data-control="main" data-do="harness-give" disabled={!to || giving} onclick={hand}>{giving ? H.box.giving : H.box.give}</button>
    <button data-control="quiet" data-do="cancel" onclick={close}>{giving ? H.close : H.cancel}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, 92vw);
    padding: 16px 20px;
    border: 1px solid var(--float-line);
    border-radius: 10px;
    color: var(--text);
    background: var(--float);
    box-shadow: 0 4px 16px var(--shadow);
  }
  dialog::backdrop {
    background: var(--shadow);
  }
  h2 {
    margin: 0 0 10px;
    font-size: 18px;
  }
  p,
  blockquote {
    margin: 0 0 10px;
    overflow-wrap: anywhere;
  }
  blockquote {
    max-height: 40vh;
    padding: 8px 12px;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--f-note-corner);
    background: var(--card);
  }
  .soft {
    font-size: 13px;
    color: var(--soft);
  }
  .bad {
    color: var(--bad);
  }
  .ways {
    display: flex;
    gap: var(--control-space);
  }
</style>
